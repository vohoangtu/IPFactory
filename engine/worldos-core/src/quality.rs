//! Bộ đo chất lượng quỹ đạo mô phỏng.
//!
//! WorldOS là mô hình hiện tượng luận: không hiệu chuẩn theo hiện thực được, nhưng hoàn
//! toàn hiệu chuẩn theo **phân bố câu chuyện mong muốn** được. Module này định lượng
//! "câu chuyện tốt" để vòng search ở `bin/calibrate.rs` có thứ để tối ưu.

use std::collections::BTreeMap;

use crate::cascade::{tick_with_cascade, SimEvent};
use crate::types::{CivilizationPhase, UniverseState, WorldConfig};

/// Số tick cuối dùng để phát hiện hội tụ về đồng nhất.
const UNIFORMITY_WINDOW: u64 = 500;
/// Ngưỡng phương sai dưới đó coi như đã hội tụ.
const UNIFORMITY_EPSILON: f64 = 0.001;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrajectoryQuality {
    /// Phương sai KHÔNG GIAN trung bình (entropy, knowledge_frontier, civ power, myth_belief).
    pub zone_diversity: f64,
    /// Phương sai THEO THỜI GIAN của entropy trong từng zone, trung bình trên các zone.
    ///
    /// Không có chỉ số này thì một thế giới đóng băng — mỗi zone ngồi im ở một cân bằng
    /// khác nhau — đạt điểm đa dạng cao mà không có gì xảy ra. Xem spec §4 R1.
    pub temporal_variance: f64,
    /// Số sự kiện cascade + black swan trên 1000 tick.
    pub event_density: f64,
    /// Entropy Shannon chuẩn hoá của phân bố CivilizationPhase, ∈ [0, 1].
    pub phase_entropy: f64,
    /// Quỹ đạo đã hội tụ về trạng thái đồng nhất chưa.
    pub collapsed_to_uniform: bool,
    pub final_tick: u64,
}

pub fn variance(xs: &[f64]) -> f64 {
    if xs.len() < 2 {
        return 0.0;
    }
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n
}

/// Phương sai không gian trung bình trên bốn trường.
///
/// `myth_belief` có mặt vì đó là trường duy nhất P1 CHỨNG MINH được có biến thiên không
/// gian thật (0.013–0.026 giữa các zone sau khi vòng scar-myth thành chu kỳ).
fn spatial_diversity(state: &UniverseState) -> f64 {
    let e: Vec<f64> = state.zones.iter().map(|z| z.state.entropy).collect();
    let k: Vec<f64> = state.zones.iter().map(|z| z.state.knowledge_frontier).collect();
    let p: Vec<f64> = state.zones.iter().map(|z| z.state.civ_fields.power).collect();
    let m: Vec<f64> = state.zones.iter().map(|z| z.state.cultural.myth_belief).collect();
    (variance(&e) + variance(&k) + variance(&p) + variance(&m)) / 4.0
}

fn phase_shannon_entropy(state: &UniverseState) -> f64 {
    if state.zones.is_empty() {
        return 0.0;
    }
    // BTreeMap, not HashMap: iteration order must be fixed by the key (CivilizationPhase's
    // declared Ord), not by per-process hasher state. Two `measure()` calls with identical
    // seeds otherwise fold `counts.values().sum()` over different orderings and can disagree
    // in a low-order bit, which breaks the determinism this whole module promises.
    let mut counts: BTreeMap<CivilizationPhase, usize> = BTreeMap::new();
    for z in &state.zones {
        *counts.entry(z.state.phase).or_insert(0) += 1;
    }
    let n = state.zones.len() as f64;
    let h: f64 = counts
        .values()
        .map(|&c| {
            let p = c as f64 / n;
            -p * p.ln()
        })
        .sum();
    // Chuẩn hoá theo ln(6) — số pha tối đa.
    (h / 6f64.ln()).clamp(0.0, 1.0)
}

fn is_cascade_or_shock(e: &SimEvent) -> bool {
    matches!(
        e,
        SimEvent::Famine
            | SimEvent::Riots
            | SimEvent::Collapse
            | SimEvent::Crisis
            | SimEvent::MetaCycle
            | SimEvent::BlackSwanMeteor
            | SimEvent::BlackSwanPlague
            | SimEvent::BlackSwanProphet
    )
}

/// Chạy `ticks` tick và trả về bộ chỉ số chất lượng.
pub fn measure(state: &mut UniverseState, world: &WorldConfig, ticks: u64) -> TrajectoryQuality {
    let zone_count = state.zones.len();
    let mut event_count = 0u64;
    let mut diversity_sum = 0.0;
    let mut tail_diversity: Vec<f64> = Vec::new();
    let mut per_zone_series: Vec<Vec<f64>> = vec![Vec::new(); zone_count];

    for t in 0..ticks {
        let idx = state.build_macro_index();
        let events = tick_with_cascade(state, world, 8, Some(&idx));
        event_count += events.iter().filter(|e| is_cascade_or_shock(e)).count() as u64;

        let d = spatial_diversity(state);
        diversity_sum += d;
        if ticks >= UNIFORMITY_WINDOW && t >= ticks - UNIFORMITY_WINDOW {
            tail_diversity.push(d);
        }
        for (i, z) in state.zones.iter().enumerate() {
            if i < zone_count {
                per_zone_series[i].push(z.state.entropy);
            }
        }
    }

    let mean_tail = if tail_diversity.is_empty() {
        f64::INFINITY
    } else {
        tail_diversity.iter().sum::<f64>() / tail_diversity.len() as f64
    };

    let temporal_variance = if zone_count == 0 {
        0.0
    } else {
        per_zone_series.iter().map(|s| variance(s)).sum::<f64>() / zone_count as f64
    };

    TrajectoryQuality {
        zone_diversity: if ticks > 0 { diversity_sum / ticks as f64 } else { 0.0 },
        temporal_variance,
        event_density: if ticks > 0 {
            event_count as f64 * 1000.0 / ticks as f64
        } else {
            0.0
        },
        phase_entropy: phase_shannon_entropy(state),
        collapsed_to_uniform: mean_tail < UNIFORMITY_EPSILON,
        final_tick: ticks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{WorldConfig, ZoneState, ZoneStateSerial};

    fn ring(n: u32, seed: u64) -> (UniverseState, WorldConfig) {
        let world = WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(seed)),
            ..Default::default()
        };
        let mut s = UniverseState::new(1);
        for i in 0..n {
            let mut z = ZoneState::new(100.0);
            z.structured_mass = 40.0;
            z.population_proxy = 0.4;
            z.update_material_stress();
            s.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
        }
        let m = n as usize;
        for i in 0..m {
            s.zones[i].neighbors = vec![((i + m - 1) % m) as u32, ((i + 1) % m) as u32];
        }
        (s, world)
    }

    #[test]
    fn test_measure_is_deterministic() {
        let (mut a, w) = ring(5, 42);
        let (mut b, _) = ring(5, 42);
        let qa = measure(&mut a, &w, 300);
        let qb = measure(&mut b, &w, 300);
        assert_eq!(qa.zone_diversity, qb.zone_diversity);
        assert_eq!(qa.temporal_variance, qb.temporal_variance);
        assert_eq!(qa.event_density, qb.event_density);
        // phase_entropy sums over a CivilizationPhase-keyed map; a HashMap here would let
        // hasher-seeded iteration order flip a low-order bit between runs. BTreeMap fixes it.
        assert_eq!(qa.phase_entropy, qb.phase_entropy);
    }

    #[test]
    fn test_all_metrics_are_finite_and_bounded() {
        let (mut s, w) = ring(6, 7);
        let q = measure(&mut s, &w, 500);
        assert!(q.zone_diversity.is_finite() && q.zone_diversity >= 0.0);
        assert!(q.temporal_variance.is_finite() && q.temporal_variance >= 0.0);
        assert!(q.event_density.is_finite() && q.event_density >= 0.0);
        assert!((0.0..=1.0).contains(&q.phase_entropy), "phase_entropy = {}", q.phase_entropy);
        assert_eq!(q.final_tick, 500);
    }

    /// Vũ trụ một zone không có đa dạng KHÔNG GIAN — nhưng vẫn có thể có đa dạng thời gian.
    #[test]
    fn test_single_zone_has_zero_spatial_diversity() {
        let (mut s, w) = ring(1, 3);
        let q = measure(&mut s, &w, 200);
        assert_eq!(q.zone_diversity, 0.0);
    }

    /// Chạy đúng 1 tick nên mỗi chuỗi entropy theo zone chỉ có 1 phần tử — `variance` trả
    /// về 0 qua nhánh bảo vệ `len() < 2`, bất kể công thức bên trong đúng hay sai. Test này
    /// CHỈ bắt lỗi lấy mẫu kép (vd. ghi entropy cả trước lẫn sau vòng lặp `measure`, tạo
    /// chuỗi dài 2 phần tử "giả"); nó KHÔNG kiểm chứng tuyên bố R1 (một quỹ đạo đóng băng
    /// qua NHIỀU tick vẫn phải cho temporal_variance ~0) — đó là việc của
    /// `test_evolving_trajectory_has_positive_temporal_variance` bên dưới, đo trên trục
    /// đối lập: quỹ đạo THẬT SỰ tiến triển thì variance phải rõ ràng dương.
    #[test]
    fn test_single_tick_measurement_reports_zero_temporal_variance() {
        let (mut s, w) = ring(4, 9);
        let q = measure(&mut s, &w, 1);
        assert!(
            q.temporal_variance < 1e-12,
            "một tick duy nhất không thể có biến động thời gian: {}",
            q.temporal_variance
        );
    }

    /// R1, vế còn lại: một quỹ đạo THẬT SỰ tiến triển phải cho temporal_variance dương rõ
    /// rệt — không có test này, `temporal_variance` bị hardcode về `0.0` vẫn xanh trên cả
    /// năm test khác trong file này (xác nhận bằng bite-check: xem báo cáo fix-round).
    ///
    /// Sàn chọn từ ĐO ĐẠC, không đoán: quét temporal_variance qua seed {1,2,5,9,17,42} ×
    /// kích thước ring {4,5,8} tại 2000 tick, cùng fixture `ring()` với các test khác ở
    /// đây. Yếu nhất đo được: seed=9, n=5 → 1.83e-4 — cùng bậc với guard ring-world tương
    /// đương ở `heterogeneity.rs` (`test_zones_are_not_frozen_at_their_equilibrium`), nơi
    /// seed yếu nhất đo 1.57e-4 trên cùng sàn 1e-5. Chọn sàn 1e-5 để nhất quán với guard đó
    /// và vẫn chừa biên ~18 lần so với trường hợp yếu nhất đo được ở đây.
    #[test]
    fn test_evolving_trajectory_has_positive_temporal_variance() {
        const TEMPORAL_FLOOR: f64 = 1e-5;
        let (mut s, w) = ring(5, 9);
        let q = measure(&mut s, &w, 2000);
        assert!(
            q.temporal_variance > TEMPORAL_FLOOR,
            "quỹ đạo 2000 tick phải có biến động entropy thời gian thật sự, đo được {:.3e}",
            q.temporal_variance
        );
    }

    /// Entropy Shannon = 0 khi mọi zone cùng một pha.
    #[test]
    fn test_phase_entropy_is_zero_when_all_zones_share_a_phase() {
        let (mut s, w) = ring(5, 11);
        // Chỉ 20 tick — chưa zone nào vượt ngưỡng structured_mass > 50 để rời Tribal.
        let q = measure(&mut s, &w, 20);
        assert_eq!(q.phase_entropy, 0.0, "mọi zone đang ở Tribal nên entropy phải là 0");
    }
}
