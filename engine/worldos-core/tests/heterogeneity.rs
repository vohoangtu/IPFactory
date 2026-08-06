//! Nghiệm thu P1: hệ phải giữ được tính không đồng nhất giữa các zone.

use worldos_core::cascade::tick_with_cascade;
use worldos_core::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

fn variance(xs: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n
}

/// Bộ seed dùng CHUNG cho tiêu chí không gian và cho guard chống đóng băng.
///
/// Hai test phải chạy trên cùng bộ seed, nếu không guard mất tác dụng: một genome có
/// thể giữ thế giới của một seed sống động trong khi chính seed vượt được tiêu chí
/// không gian lại đóng băng, và không có test nào đỏ.
const SEEDS: std::ops::RangeInclusive<u64> = 1..=10;

const ZONE_COUNT: usize = 8;

fn ring_world(seed: u64) -> WorldConfig {
    WorldConfig {
        world_id: 1,
        world_seed: Some(serde_json::json!(seed)),
        ..Default::default()
    }
}

/// Vòng `ZONE_COUNT` đỉnh, mỗi zone hai láng giềng — fixture dùng chung cho cả hai test.
fn ring_state() -> UniverseState {
    let mut state = UniverseState::new(1);
    for i in 0..ZONE_COUNT as u32 {
        let mut z = ZoneState::new(100.0);
        z.structured_mass = 40.0;
        z.population_proxy = 0.4;
        z.update_material_stress();
        state.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
    }
    for i in 0..ZONE_COUNT {
        state.zones[i].neighbors = vec![
            ((i + ZONE_COUNT - 1) % ZONE_COUNT) as u32,
            ((i + 1) % ZONE_COUNT) as u32,
        ];
    }
    state
}

/// Nguyên nhân CŨ đã hết: P2 Task 5 cho entropy một sink vô điều kiện
/// (`entropy_balance.rs`) và xoá sàn cứng, nên entropy KHÔNG còn ghim 1.0 nữa —
/// ở mặc định mới nó ngồi trong dải 0.02–0.37 và variance khác 0 thật sự (trước là
/// đúng bằng 0 trên cả 10 seed). Nhưng ngưỡng 0.05 vẫn chưa với tới, vì lý do MỚI
/// và khác hẳn — xem `#[ignore]` dưới đây.
#[ignore = "Chưa đạt, nhưng KHÔNG còn vì bão hoà. Sau khi cài sink: 1/10 seed (cần 8), \
            variance trung bình 0.0074 thay vì đúng 0. Đã QUÉT 56 ô (λ_base ∈ \
            [0.004, 0.021] × κ ∈ [0, 10]) trên chính probe này, 10 seed mỗi ô: KHÔNG ô \
            nào đạt quá 1/10, variance trung bình cao nhất là 0.0115 tại (0.021, 3.0) — \
            thấp hơn ngưỡng 0.05 khoảng 4 lần. Nghĩa là tiêu chí này KHÔNG với tới được \
            bằng cách chỉnh riêng hai tham số sink; nó không phải chuyện dò hệ số. \
            Cơ chế đo được: variance > 0.05 đòi độ lệch chuẩn > 0.224 giữa 8 zone, mà \
            H* = drift/λ với λ_base tản [0.5x, 1.5x] chỉ cho dải H* rộng ~0.04 ở mặc \
            định. Seed duy nhất vượt ngưỡng (seed 1: var=0.058) vượt được là vì các zone \
            rơi vào cascade_phase KHÁC NHAU (Normal/Famine/Collapse/Riots) — tức nguồn \
            đa dạng thật là phân nhánh pha, không phải độ tản của λ_base. Việc mở rộng \
            này thuộc Task 8 (search 10 chiều: param_spread, diffusion_rate và các \
            ngưỡng pha cùng vào), không phải Task 5."]
#[test]
fn test_zone_entropy_stays_heterogeneous_across_seeds() {
    let mut passed = 0;

    for seed in SEEDS {
        let world = ring_world(seed);
        let mut state = ring_state();

        for _ in 0..2000 {
            let idx = state.build_macro_index();
            tick_with_cascade(&mut state, &world, 4, Some(&idx));
        }

        let entropies: Vec<f64> = state.zones.iter().map(|z| z.state.entropy).collect();
        let v = variance(&entropies);
        let gmin = entropies.iter().cloned().fold(f64::MAX, f64::min);
        let gmax = entropies.iter().cloned().fold(f64::MIN, f64::max);
        let sci = state.sci;
        let ge = state.global_entropy;
        let phases: Vec<String> = state.zones.iter().map(|z| format!("{:?}", z.state.cascade_phase)).collect();
        println!("seed {}: var={:.6} min={:.4} max={:.4} sci={:.3} global_entropy={:.3} phases={:?}",
                 seed, v, gmin, gmax, sci, ge, phases);
        if v > 0.05 {
            passed += 1;
        }
    }

    assert!(
        passed >= 8,
        "chỉ {}/10 seed giữ được đa dạng (cần >= 8) — khuếch tán vẫn thắng",
        passed
    );
}

/// R1: tiêu chí đa dạng KHÔNG GIAN có thể bị lách bằng một thế giới đóng băng —
/// mỗi zone ngồi im ở một H* khác nhau thì variance vẫn > 0.05 mà không có gì xảy ra.
/// Test này đo trục THỜI GIAN: entropy trong từng zone phải còn biến động.
///
/// Lỗ hổng đó KHÔNG phải giả thuyết. Đo được: ép `z.state.entropy = 0.1 + 0.1·i` ở cuối
/// `tick_with_cascade` làm `test_zone_entropy_stays_heterogeneous_across_seeds` xanh
/// **10/10 seed** (var = 0.0525 mỗi seed) — tốt hơn cả động lực học thật — trong khi test
/// này đỏ ở var thời gian 1.67e-28.
///
/// Chạy trên `SEEDS`, ĐÚNG bộ seed của tiêu chí không gian, và khẳng định sàn cho TỪNG
/// seed chứ không lấy trung bình. Bản đầu chỉ chạy seed 7 cứng, nên guard không dính gì
/// tới thứ nó bảo vệ: một genome tương lai có thể giữ thế giới seed 7 sống động trong khi
/// seed vượt được tiêu chí không gian lại đóng băng, và lỗ hổng mở lại mà không test nào
/// đỏ. Mười seed × 2000 tick đo được 0,40s cả test — không cần cắt bớt bộ seed.
///
/// Biên đo được so với sàn `1e-5`: seed yếu nhất (seed 2) cho var thời gian trung bình
/// 1,57e-4, tức gấp ~16 lần sàn; seed 1 — seed duy nhất vượt tiêu chí không gian, và là
/// seed có các zone ở cascade_phase khác nhau — cho 4,19e-2, gấp ~4000 lần.
///
/// Test này để RIÊNG chứ không gộp vào tiêu chí không gian, vì tiêu chí đó đang
/// `#[ignore]` và sẽ kéo luôn guard ra khỏi suite.
///
/// **Phạm vi — đọc trước khi tin một lần xanh:** đây là guard SỐNG ĐỘNG CỦA KERNEL, không
/// phải guard cho `entropy_balance`. Bite-check B của Task 5 đã đo: xoá sạch động lực học
/// entropy trong `local_update.rs` thì test này VẪN XANH (var thời gian 6.6e-4, còn cao
/// hơn lúc có sink), vì ít nhất sáu hệ khác ghi entropy mỗi tick — khuếch tán cascade, va
/// chạm lượng tử, black swan, global update, áp lực vật liệu, `enforce_invariant`. Xanh ở
/// đây KHÔNG nói gì về việc sink có hoạt động hay không; thứ nói điều đó là
/// `local_update::tests::test_entropy_does_not_saturate_without_rulers`.
#[test]
fn test_zones_are_not_frozen_at_their_equilibrium() {
    const TEMPORAL_FLOOR: f64 = 1e-5;

    for seed in SEEDS {
        let world = ring_world(seed);
        let mut state = ring_state();

        // Bỏ qua 500 tick đầu để hệ về gần cân bằng, rồi mới đo biến động.
        for _ in 0..500 {
            let idx = state.build_macro_index();
            tick_with_cascade(&mut state, &world, 4, Some(&idx));
        }

        let mut series: Vec<Vec<f64>> = vec![Vec::new(); ZONE_COUNT];
        for _ in 0..1500 {
            let idx = state.build_macro_index();
            tick_with_cascade(&mut state, &world, 4, Some(&idx));
            for (i, z) in state.zones.iter().enumerate() {
                series[i].push(z.state.entropy);
            }
        }

        let temporal: Vec<f64> = series.iter().map(|s| variance(s)).collect();
        let mean_temporal = temporal.iter().sum::<f64>() / temporal.len() as f64;
        let worst = temporal.iter().cloned().fold(f64::MAX, f64::min);
        println!(
            "seed {}: var thời gian trung bình={:.3e} thấp nhất={:.3e} mỗi zone={:?}",
            seed, mean_temporal, worst, temporal
        );

        assert!(
            mean_temporal > TEMPORAL_FLOOR,
            "seed {}: entropy đóng băng ở cân bằng (var thời gian trung bình = {:.3e}) — \
             thế giới đạt tiêu chí không gian mà không còn gì xảy ra",
            seed,
            mean_temporal
        );
    }
}
