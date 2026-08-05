# WorldOS P2 — Genome Calibration Loop Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Chuyển `KernelGenome` từ chỉnh tay bằng cảm giác sang **hiệu chuẩn có mục tiêu** —
định nghĩa hàm chất lượng quỹ đạo `J(genome)`, chạy vòng search tìm genome tối ưu, và cho
người dùng so sánh hai genome cạnh nhau trên UI.

**Architecture:** Kiến trúc đã có sẵn mọi móc nối — `KernelGenome` là vector tham số,
`world_seed` cho tái lập (sau P0), `explore_futures()` cho đánh giá song song,
`run_trajectory_analysis()` cho đo quỹ đạo, và 50–100ms/tick đủ rẻ để chạy hàng nghìn lần.
Thiếu đúng một thứ: **hàm mục tiêu**. Plan này bổ sung nó rồi đóng vòng lặp.

**Tech Stack:** Rust (workspace `engine/`), PHP 8.3 + Laravel 13, Next.js 16 + TypeScript.

**Phụ thuộc:** **Bắt buộc hoàn thành P0 và P1 trước.** P0 cho tái lập (không có nó thì `J`
đo nhiễu RNG chứ không đo động lực học); P1 cho không gian tham số có ý nghĩa (chạy search
khi hệ vẫn đồng nhất hoá thì mọi genome đều cho cùng một kết quả tệ).

## Global Constraints

Kế thừa toàn bộ "Global Constraints" của `2026-08-04-worldos-math-roadmap.md`. Nhắc lại:

- **KHÔNG** chạy `cargo`/`composer`/`npm` trên host. Dùng `DC exec <service> ...`
- Cấm `rand::random` / `thread_rng` trong kernel (CI chặn — P0 Task 8). Vòng search
  **được phép** dùng RNG có seed rõ ràng, nhưng phải nằm trong `engine/worldos-core/src/bin/`
  hoặc `tests/`, không nằm trong đường chạy mô phỏng
- Plan này **không** đổi động lực học nên `EXPECTED_HASH` của golden master **không được đổi**.
  Nếu nó đổi, nghĩa là có gì đó ngoài dự kiến — dừng lại và tìm nguyên nhân

**Bối cảnh** (từ `WORLDOS_MATHEMATICAL_MODEL.md` §12): mã nguồn có **893 hằng số thập phân
viết thẳng**, chỉ **23** được đặt tên trong `constants.rs`. Ghi chú trong
`constants.rs` nói thẳng mục tiêu là *"tune for healthy band (variance oscillates)"* — tức
đang chỉnh bằng cảm giác, và không có cách nào biết một thay đổi là tốt hay xấu.

---

## File Structure

**Tạo mới:**
- `engine/worldos-core/src/quality.rs` — bộ đo chất lượng quỹ đạo + hàm mục tiêu `J`
- `engine/worldos-core/src/bin/calibrate.rs` — vòng search chạy được từ CLI
- `backend/app/Modules/Simulation/Actions/CompareGenomesAction.php`
- `frontend/src/features/simulation/components/GenomeCompare.tsx`

**Sửa:**
- `engine/worldos-core/src/lib.rs` — `pub mod quality;`
- `engine/worldos-core/Cargo.toml` — khai báo `[[bin]] name = "calibrate"`
- `backend/app/Modules/Simulation/routes/api.php` — endpoint so sánh genome
- `frontend/src/shared/types/api.ts` — `GenomeComparison`
- `frontend/src/features/simulation/index.ts` — export `GenomeCompare`

---

## Task 1: Bộ đo chất lượng quỹ đạo

**Files:**
- Create: `engine/worldos-core/src/quality.rs`
- Modify: `engine/worldos-core/src/lib.rs`

**Interfaces:**
- Consumes: `UniverseState`, `crate::cascade::{SimEvent, tick_with_cascade}`
- Produces:
  - `pub struct TrajectoryQuality { pub zone_diversity: f64, pub event_density: f64, pub phase_entropy: f64, pub collapsed_to_uniform: bool, pub final_tick: u64 }`
  - `pub fn measure(state: &mut UniverseState, world: &WorldConfig, ticks: u64) -> TrajectoryQuality`

Bốn chỉ số, mỗi cái đo một chế độ hỏng khác nhau:

| Chỉ số | Đo gì | Chế độ hỏng phát hiện được |
|---|---|---|
| `zone_diversity` | Phương sai không gian trung bình của `entropy`, `knowledge_frontier`, `civ_fields.power` | Đồng nhất hoá — mọi zone kể cùng một chuyện |
| `event_density` | Số sự kiện cascade/black-swan trên 1000 tick | Thế giới chết lặng, hoặc sụp đổ liên miên |
| `phase_entropy` | Entropy Shannon trên phân bố `CivilizationPhase` | Mọi zone kẹt ở Tribal, hoặc nhảy hết lên Information |
| `collapsed_to_uniform` | Phương sai < 0.001 trong 500 tick cuối | Hội tụ điểm bất động — hết chuyện để kể |

- [ ] **Step 1: Viết test thất bại**

Tạo `engine/worldos-core/src/quality.rs` với chỉ phần test:

```rust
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
        for i in 0..n as usize {
            s.zones[i].neighbors =
                vec![((i + n as usize - 1) % n as usize) as u32, ((i + 1) % n as usize) as u32];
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
        assert_eq!(qa.event_density, qb.event_density);
    }

    #[test]
    fn test_all_metrics_are_finite_and_bounded() {
        let (mut s, w) = ring(6, 7);
        let q = measure(&mut s, &w, 500);
        assert!(q.zone_diversity.is_finite() && q.zone_diversity >= 0.0);
        assert!(q.event_density.is_finite() && q.event_density >= 0.0);
        assert!((0.0..=1.0).contains(&q.phase_entropy), "phase_entropy = {}", q.phase_entropy);
        assert_eq!(q.final_tick, 500);
    }

    /// Vũ trụ một zone không có đa dạng không gian.
    #[test]
    fn test_single_zone_has_zero_diversity() {
        let (mut s, w) = ring(1, 3);
        let q = measure(&mut s, &w, 200);
        assert_eq!(q.zone_diversity, 0.0);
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
```

Thêm `pub mod quality;` vào `engine/worldos-core/src/lib.rs`.

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core quality 2>&1 | tail -20
```

Expected: FAIL biên dịch — `cannot find function measure in this scope`

- [ ] **Step 3: Viết implementation tối thiểu**

Chèn vào đầu `engine/worldos-core/src/quality.rs`:

```rust
//! Bộ đo chất lượng quỹ đạo mô phỏng.
//!
//! WorldOS là mô hình hiện tượng luận: không thể hiệu chuẩn theo hiện thực, nhưng hoàn
//! toàn có thể hiệu chuẩn theo **phân bố câu chuyện mong muốn**. Module này định lượng
//! "câu chuyện tốt" để vòng search ở `bin/calibrate.rs` có thứ để tối ưu.

use std::collections::HashMap;

use crate::cascade::{tick_with_cascade, SimEvent};
use crate::types::{CivilizationPhase, UniverseState, WorldConfig};

/// Số tick cuối dùng để phát hiện hội tụ về đồng nhất.
const UNIFORMITY_WINDOW: u64 = 500;
/// Ngưỡng phương sai dưới đó coi như đã hội tụ.
const UNIFORMITY_EPSILON: f64 = 0.001;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrajectoryQuality {
    /// Phương sai không gian trung bình (entropy, knowledge_frontier, civ power).
    pub zone_diversity: f64,
    /// Số sự kiện cascade + black swan trên 1000 tick.
    pub event_density: f64,
    /// Entropy Shannon chuẩn hoá của phân bố CivilizationPhase, ∈ [0, 1].
    pub phase_entropy: f64,
    /// Quỹ đạo đã hội tụ về trạng thái đồng nhất chưa.
    pub collapsed_to_uniform: bool,
    pub final_tick: u64,
}

fn variance(xs: &[f64]) -> f64 {
    if xs.len() < 2 {
        return 0.0;
    }
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n
}

fn spatial_diversity(state: &UniverseState) -> f64 {
    let e: Vec<f64> = state.zones.iter().map(|z| z.state.entropy).collect();
    let k: Vec<f64> = state.zones.iter().map(|z| z.state.knowledge_frontier).collect();
    let p: Vec<f64> = state.zones.iter().map(|z| z.state.civ_fields.power).collect();
    (variance(&e) + variance(&k) + variance(&p)) / 3.0
}

fn phase_shannon_entropy(state: &UniverseState) -> f64 {
    if state.zones.is_empty() {
        return 0.0;
    }
    let mut counts: HashMap<CivilizationPhase, usize> = HashMap::new();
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
    let max_h = 6f64.ln();
    (h / max_h).clamp(0.0, 1.0)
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
    let mut event_count = 0u64;
    let mut diversity_sum = 0.0;
    let mut tail_diversity: Vec<f64> = Vec::new();

    for t in 0..ticks {
        let idx = state.build_macro_index();
        let events = tick_with_cascade(state, world, 8, Some(&idx));
        event_count += events.iter().filter(|e| is_cascade_or_shock(e)).count() as u64;

        let d = spatial_diversity(state);
        diversity_sum += d;
        if ticks >= UNIFORMITY_WINDOW && t >= ticks - UNIFORMITY_WINDOW {
            tail_diversity.push(d);
        }
    }

    let mean_tail = if tail_diversity.is_empty() {
        f64::INFINITY
    } else {
        tail_diversity.iter().sum::<f64>() / tail_diversity.len() as f64
    };

    TrajectoryQuality {
        zone_diversity: if ticks > 0 { diversity_sum / ticks as f64 } else { 0.0 },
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
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core quality 2>&1 | tail -15
DC exec engine cargo test -p worldos-core --test golden_master 2>&1 | tail -5
```

Expected: 4 test PASS; golden master **không đổi** (plan này không sửa động lực học).

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/quality.rs engine/worldos-core/src/lib.rs
git commit -m "feat(engine): add trajectory quality metrics

Four metrics, each catching a distinct failure mode: spatial diversity
(homogenisation), event density (dead or collapsing world), phase entropy
(stuck at one civilization stage) and a uniformity-collapse flag."
```

---

## Task 2: Hàm mục tiêu `J`

**Files:**
- Modify: `engine/worldos-core/src/quality.rs` (thêm vào cuối, trước `#[cfg(test)]`)

**Interfaces:**
- Consumes: `TrajectoryQuality`
- Produces:
  - `pub struct ObjectiveWeights { pub diversity: f64, pub event_density: f64, pub phase_entropy: f64, pub uniformity_penalty: f64, pub target_event_density: f64 }`
  - `pub fn ObjectiveWeights::default() -> Self`
  - `pub fn objective(q: &TrajectoryQuality, w: &ObjectiveWeights) -> f64`

Mật độ sự kiện bị phạt **hai đầu**: thế giới chết lặng và thế giới sụp đổ liên miên đều tệ.
Mục tiêu mặc định 20 sự kiện/1000 tick (~1 sự kiện mỗi 50 tick).

- [ ] **Step 1: Viết test thất bại**

Thêm vào `#[cfg(test)] mod tests` trong `engine/worldos-core/src/quality.rs`:

```rust
    fn q(diversity: f64, events: f64, phase: f64, collapsed: bool) -> TrajectoryQuality {
        TrajectoryQuality {
            zone_diversity: diversity,
            event_density: events,
            phase_entropy: phase,
            collapsed_to_uniform: collapsed,
            final_tick: 2000,
        }
    }

    #[test]
    fn test_more_diversity_scores_higher() {
        let w = ObjectiveWeights::default();
        assert!(objective(&q(0.10, 20.0, 0.5, false), &w) > objective(&q(0.01, 20.0, 0.5, false), &w));
    }

    /// Mật độ sự kiện bị phạt hai đầu: quá ít và quá nhiều đều tệ hơn mục tiêu.
    #[test]
    fn test_event_density_is_penalised_on_both_sides() {
        let w = ObjectiveWeights::default();
        let at_target = objective(&q(0.05, w.target_event_density, 0.5, false), &w);
        let too_few = objective(&q(0.05, 0.0, 0.5, false), &w);
        let too_many = objective(&q(0.05, 300.0, 0.5, false), &w);
        assert!(at_target > too_few, "quá ít sự kiện phải bị phạt");
        assert!(at_target > too_many, "quá nhiều sự kiện phải bị phạt");
    }

    #[test]
    fn test_uniform_collapse_is_heavily_penalised() {
        let w = ObjectiveWeights::default();
        let ok = objective(&q(0.05, 20.0, 0.5, false), &w);
        let collapsed = objective(&q(0.05, 20.0, 0.5, true), &w);
        assert!(collapsed < ok - 0.5, "hội tụ đồng nhất chưa bị phạt đủ nặng");
    }

    #[test]
    fn test_objective_is_finite_for_extreme_inputs() {
        let w = ObjectiveWeights::default();
        for v in [objective(&q(0.0, 0.0, 0.0, true), &w), objective(&q(1e6, 1e6, 1.0, false), &w)] {
            assert!(v.is_finite(), "J = {} không hữu hạn", v);
        }
    }
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core quality::tests::test_more_diversity 2>&1 | tail -20
```

Expected: FAIL biên dịch — `cannot find type ObjectiveWeights in this scope`

- [ ] **Step 3: Viết implementation tối thiểu**

Thêm vào `engine/worldos-core/src/quality.rs`, ngay trước `#[cfg(test)]`:

```rust
/// Trọng số của hàm mục tiêu. Đây là chỗ mã hoá "câu chuyện thế nào là hay" —
/// chỉnh ở đây, không chỉnh hằng số động lực học.
#[derive(Debug, Clone, Copy)]
pub struct ObjectiveWeights {
    pub diversity: f64,
    pub event_density: f64,
    pub phase_entropy: f64,
    pub uniformity_penalty: f64,
    /// Số sự kiện mong muốn trên 1000 tick (~1 sự kiện mỗi 50 tick).
    pub target_event_density: f64,
}

impl Default for ObjectiveWeights {
    fn default() -> Self {
        Self {
            diversity: 4.0,
            event_density: 1.0,
            phase_entropy: 1.5,
            uniformity_penalty: 2.0,
            target_event_density: 20.0,
        }
    }
}

/// Điểm chất lượng của một quỹ đạo. Cao hơn là tốt hơn.
pub fn objective(q: &TrajectoryQuality, w: &ObjectiveWeights) -> f64 {
    // Đa dạng: bão hoà bằng tanh để một zone bùng nổ không thắng cả hàm mục tiêu.
    let diversity_term = w.diversity * (q.zone_diversity * 10.0).tanh();

    // Mật độ sự kiện: phạt hai đầu, dùng sai số tương đối trên thang log
    // để 0 sự kiện và 300 sự kiện đều bị phạt mà không phân kỳ.
    let ratio = (q.event_density + 1.0) / (w.target_event_density + 1.0);
    let density_term = w.event_density * (-ratio.ln().abs());

    let phase_term = w.phase_entropy * q.phase_entropy;

    let penalty = if q.collapsed_to_uniform { w.uniformity_penalty } else { 0.0 };

    diversity_term + density_term + phase_term - penalty
}
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core quality 2>&1 | tail -15
```

Expected: 8 test PASS (4 từ Task 1 + 4 mới).

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/quality.rs
git commit -m "feat(engine): add the genome objective function

Encodes what a good simulated history looks like: diverse zones, an event
cadence near one per 50 ticks penalised on both sides, a spread of
civilization phases, and a hard penalty for converging to uniformity."
```

---

## Task 3: Vòng search

**Files:**
- Create: `engine/worldos-core/src/bin/calibrate.rs`
- Modify: `engine/worldos-core/Cargo.toml`

**Interfaces:**
- Consumes: `worldos_core::quality::{measure, objective, ObjectiveWeights}`, `KernelGenome`
- Produces: nhị phân `calibrate`, in JSON kết quả ra stdout

Random search trước — đơn giản, song song hoàn hảo, và với 5 tham số thì nó đã đủ tốt.
CMA-ES chỉ đáng thêm khi số chiều genome vượt ~15.

- [ ] **Step 1: Viết test thất bại**

Thêm vào `engine/worldos-core/src/bin/calibrate.rs` (phần test đi cùng binary):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_genome_is_deterministic() {
        let a = sample_genome(1234, 7);
        let b = sample_genome(1234, 7);
        assert_eq!(a.diffusion_rate, b.diffusion_rate);
        assert_eq!(a.entropy_coefficient, b.entropy_coefficient);
    }

    #[test]
    fn test_sample_genome_respects_search_bounds() {
        for trial in 0..500u64 {
            let g = sample_genome(99, trial);
            assert!((0.005..=0.25).contains(&g.diffusion_rate), "diffusion {}", g.diffusion_rate);
            assert!((0.2..=3.0).contains(&g.entropy_coefficient), "entropy {}", g.entropy_coefficient);
            assert!((0.0..=0.30).contains(&g.mutation_rate), "mutation {}", g.mutation_rate);
            assert!((0.0..=3.0).contains(&g.attractor_gravity), "gravity {}", g.attractor_gravity);
            assert!((0.0..=3.0).contains(&g.complexity_bonus), "complexity {}", g.complexity_bonus);
        }
    }

    /// Bất biến ổn định số: mọi genome được lấy mẫu phải giữ beta*psi_max < 1,
    /// nếu không lược đồ Euler cho khuếch tán mất ổn định.
    #[test]
    fn test_sampled_genomes_keep_diffusion_scheme_stable() {
        const PSI_MAX: f64 = 2.5;
        const ZONE_SPREAD_MAX: f64 = 1.5; // từ P1 zone_params.rs
        for trial in 0..500u64 {
            let g = sample_genome(5, trial);
            let beta_psi = g.diffusion_rate * ZONE_SPREAD_MAX * PSI_MAX;
            assert!(beta_psi < 1.0, "trial {}: beta*psi = {} >= 1", trial, beta_psi);
        }
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core --bin calibrate 2>&1 | tail -20
```

Expected: FAIL — chưa khai báo `[[bin]]`, hoặc `cannot find function sample_genome`

- [ ] **Step 3: Viết implementation tối thiểu**

**a.** Thêm vào `engine/worldos-core/Cargo.toml`:

```toml
[[bin]]
name = "calibrate"
path = "src/bin/calibrate.rs"
```

**b.** Chèn vào đầu `engine/worldos-core/src/bin/calibrate.rs`:

```rust
//! Vòng hiệu chuẩn genome.
//!
//! Chạy:
//!   cargo run --release -p worldos-core --bin calibrate -- --trials 200 --ticks 2000 --seeds 3
//!
//! In JSON ra stdout: danh sách genome đã thử kèm điểm J, sắp xếp giảm dần.
//!
//! Random search chứ không phải CMA-ES: genome chỉ có 5 chiều, và random search
//! song song hoàn hảo, không có siêu tham số phải chỉnh. Chỉ nên đổi khi số chiều
//! genome vượt ~15.

use worldos_core::quality::{measure, objective, ObjectiveWeights, TrajectoryQuality};
use worldos_core::rng::rng_unit;
use worldos_core::types::{
    KernelGenome, UniverseState, WorldConfig, ZoneState, ZoneStateSerial,
};

/// Stream riêng cho việc lấy mẫu genome — không đụng stream nào của mô phỏng.
const STREAM_SEARCH: u64 = 1_000;

/// Cận trên/dưới của không gian tìm kiếm.
///
/// `diffusion_rate` cận trên 0.25 xuất phát từ bất biến ổn định của lược đồ Euler
/// cho khuếch tán: `beta * spread_max * psi_max < 1`, với `spread_max = 1.5`
/// (P1 zone_params.rs) và `psi_max = 2.5` (CascadePhase::Collapse).
/// 0.25 × 1.5 × 2.5 = 0.9375 < 1. Nới cận này mà không nới bất đẳng thức sẽ làm
/// khuếch tán mất ổn định và trạng thái phân kỳ trước khi bị clamp.
const BOUNDS: [(f64, f64); 5] = [
    (0.005, 0.25), // diffusion_rate
    (0.2, 3.0),    // entropy_coefficient
    (0.0, 0.30),   // mutation_rate
    (0.0, 3.0),    // attractor_gravity
    (0.0, 3.0),    // complexity_bonus
];

fn lerp(u: f64, lo: f64, hi: f64) -> f64 {
    lo + u * (hi - lo)
}

/// Lấy mẫu một genome tất định từ `(search_seed, trial)`.
pub fn sample_genome(search_seed: u64, trial: u64) -> KernelGenome {
    let u = |k: u64| rng_unit(search_seed, trial, k, STREAM_SEARCH);
    KernelGenome {
        diffusion_rate: lerp(u(0), BOUNDS[0].0, BOUNDS[0].1),
        entropy_coefficient: lerp(u(1), BOUNDS[1].0, BOUNDS[1].1),
        mutation_rate: lerp(u(2), BOUNDS[2].0, BOUNDS[2].1),
        attractor_gravity: lerp(u(3), BOUNDS[3].0, BOUNDS[3].1),
        complexity_bonus: lerp(u(4), BOUNDS[4].0, BOUNDS[4].1),
    }
}

fn build_universe(zone_count: u32) -> UniverseState {
    let mut s = UniverseState::new(1);
    for i in 0..zone_count {
        let mut z = ZoneState::new(100.0);
        z.structured_mass = 40.0;
        z.population_proxy = 0.4;
        z.update_material_stress();
        s.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
    }
    let n = zone_count as usize;
    for i in 0..n {
        s.zones[i].neighbors = vec![((i + n - 1) % n) as u32, ((i + 1) % n) as u32];
    }
    s
}

/// Điểm trung bình của một genome trên nhiều seed thế giới — tránh chọn genome
/// chỉ tình cờ tốt với một seed.
fn score_genome(genome: &KernelGenome, world_seeds: &[u64], ticks: u64) -> (f64, TrajectoryQuality) {
    let w = ObjectiveWeights::default();
    let mut total = 0.0;
    let mut last = TrajectoryQuality {
        zone_diversity: 0.0,
        event_density: 0.0,
        phase_entropy: 0.0,
        collapsed_to_uniform: false,
        final_tick: 0,
    };

    for &ws in world_seeds {
        let world = WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(ws)),
            genome: Some(genome.clone()),
            ..Default::default()
        };
        let mut state = build_universe(8);
        let q = measure(&mut state, &world, ticks);
        total += objective(&q, &w);
        last = q;
    }

    (total / world_seeds.len() as f64, last)
}

fn arg_value(name: &str, default: u64) -> u64 {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

fn main() {
    let trials = arg_value("--trials", 200);
    let ticks = arg_value("--ticks", 2000);
    let seed_count = arg_value("--seeds", 3);
    let search_seed = arg_value("--search-seed", 20260804);

    let world_seeds: Vec<u64> = (1..=seed_count).collect();

    let mut results: Vec<(f64, KernelGenome, TrajectoryQuality)> = (0..trials)
        .map(|t| {
            let g = sample_genome(search_seed, t);
            let (score, q) = score_genome(&g, &world_seeds, ticks);
            eprintln!("trial {}/{}: J = {:.4}", t + 1, trials, score);
            (score, g, q)
        })
        .collect();

    results.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let json: Vec<serde_json::Value> = results
        .iter()
        .take(20)
        .map(|(score, g, q)| {
            serde_json::json!({
                "score": score,
                "genome": {
                    "diffusion_rate": g.diffusion_rate,
                    "entropy_coefficient": g.entropy_coefficient,
                    "mutation_rate": g.mutation_rate,
                    "attractor_gravity": g.attractor_gravity,
                    "complexity_bonus": g.complexity_bonus,
                },
                "quality": {
                    "zone_diversity": q.zone_diversity,
                    "event_density": q.event_density,
                    "phase_entropy": q.phase_entropy,
                    "collapsed_to_uniform": q.collapsed_to_uniform,
                },
            })
        })
        .collect();

    println!("{}", serde_json::to_string_pretty(&json).unwrap());
}
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core --bin calibrate 2>&1 | tail -15
```

Expected: 3 test PASS.

Chạy thử một vòng nhỏ để xác nhận nhị phân hoạt động:

```bash
DC exec engine cargo run --release -p worldos-core --bin calibrate -- --trials 5 --ticks 200 --seeds 1 2>/dev/null | head -30
```

Expected: JSON hợp lệ với 5 phần tử, sắp xếp giảm dần theo `score`.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/bin/calibrate.rs engine/worldos-core/Cargo.toml
git commit -m "feat(engine): add a genome calibration search loop

Random search over the 5-dimensional KernelGenome, scoring each candidate by
the mean objective across several world seeds so a genome cannot win by
being lucky on one. Search bounds keep beta*psi below the Euler stability
limit for the diffusion scheme."
```

---

## Task 4: Chạy hiệu chuẩn và chốt genome mặc định

**Files:**
- Modify: `engine/worldos-core/src/types.rs` (`impl Default for KernelGenome`)
- Create: `docs/superpowers/specs/2026-08-04-genome-calibration-results.md`

**Interfaces:**
- Consumes: nhị phân `calibrate` từ Task 3
- Produces: `KernelGenome::default()` với giá trị đã hiệu chuẩn

- [ ] **Step 1: Ghi lại baseline**

```bash
DC exec engine cargo run --release -p worldos-core --bin calibrate -- \
  --trials 1 --ticks 2000 --seeds 5 --search-seed 0 2>/dev/null > /tmp/baseline.json
```

Sau đó chấm điểm **genome mặc định hiện tại** bằng cách thêm tạm một trial cố định. Cách
đơn giản nhất: chạy với `--trials 200` rồi so điểm cao nhất với điểm của genome mặc định,
lấy từ một lần chạy riêng — ghi cả hai vào file kết quả ở Step 3.

- [ ] **Step 2: Chạy search đầy đủ**

```bash
DC exec engine cargo run --release -p worldos-core --bin calibrate -- \
  --trials 200 --ticks 2000 --seeds 3 2>/dev/null > /tmp/calibration.json
head -40 /tmp/calibration.json
```

Thời gian ước tính: 200 trial × 3 seed × 2000 tick. Với ~0.05ms/tick trong build release,
khoảng 20–40 phút. Chạy nền nếu cần.

- [ ] **Step 3: Ghi kết quả và cập nhật mặc định**

Tạo `docs/superpowers/specs/2026-08-04-genome-calibration-results.md` với:
- Lệnh đã chạy (đầy đủ tham số)
- 5 genome tốt nhất kèm điểm `J` và bộ `quality`
- Điểm của genome mặc định cũ để so sánh
- Genome được chọn và lý do

Cập nhật `impl Default for KernelGenome` trong `engine/worldos-core/src/types.rs` bằng
genome thắng cuộc:

```rust
impl Default for KernelGenome {
    /// Hiệu chuẩn bằng `bin/calibrate` ngày 2026-08-04.
    /// Xem docs/superpowers/specs/2026-08-04-genome-calibration-results.md
    fn default() -> Self {
        Self {
            diffusion_rate: /* giá trị từ /tmp/calibration.json */,
            entropy_coefficient: /* … */,
            mutation_rate: /* … */,
            attractor_gravity: /* … */,
            complexity_bonus: /* … */,
        }
    }
}
```

- [ ] **Step 4: Xác nhận cải thiện và re-baseline**

```bash
DC exec engine cargo test -p worldos-core 2>&1 | tail -20
DC exec engine cargo test -p worldos-core --test heterogeneity -- --nocapture 2>&1 | tail -15
```

Expected: toàn bộ test PASS; test đa dạng của P1 vẫn đạt ≥8/10 seed (nên đạt **cao hơn**
sau hiệu chuẩn).

Golden master sẽ FAIL vì genome mặc định đổi → cập nhật `EXPECTED_HASH`, ghi rõ lý do.

**Điều kiện đạt (roadmap §3):** điểm `J` của genome mới cao hơn baseline **≥20%**. Nếu
chưa đạt, tăng `--trials` lên 500 và chạy lại; nếu vẫn không, cận tìm kiếm trong `BOUNDS`
có thể quá hẹp — nới rồi kiểm tra lại bất biến `beta*psi < 1`.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/types.rs engine/worldos-core/tests/golden_master.rs docs/superpowers/specs/2026-08-04-genome-calibration-results.md
git commit -m "feat(engine): adopt calibrated default genome

Replaces hand-tuned KernelGenome defaults with the best of 200 random-search
trials scored across 3 world seeds over 2000 ticks. Objective and results are
recorded in docs/superpowers/specs/2026-08-04-genome-calibration-results.md.

Golden master rebaselined: default genome changed."
```

---

## Task 5: API và UI so sánh genome

**Files:**
- Create: `backend/app/Modules/Simulation/Actions/CompareGenomesAction.php`
- Modify: `backend/app/Modules/Simulation/routes/api.php`
- Create: `frontend/src/features/simulation/components/GenomeCompare.tsx`
- Modify: `frontend/src/shared/types/api.ts`, `frontend/src/features/simulation/index.ts`
- Test: `backend/tests/Feature/Simulation/CompareGenomesTest.php`, `frontend/src/features/simulation/__tests__/genomeCompare.test.tsx`

**Interfaces:**
- Consumes: `SimulationEngineClientInterface::advance`
- Produces:
  - `POST /api/worldos/genomes/compare` → `{ data: GenomeComparison }`
  - TS: `interface GenomeComparison { runs: { label: string; genome: Record<string, number>; quality: { zone_diversity: number; event_density: number; phase_entropy: number; collapsed_to_uniform: boolean } }[] }`

- [ ] **Step 1: Viết test thất bại**

Tạo `backend/tests/Feature/Simulation/CompareGenomesTest.php`:

```php
<?php

declare(strict_types=1);

namespace Tests\Feature\Simulation;

use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

final class CompareGenomesTest extends TestCase
{
    use RefreshDatabase;

    public function test_compare_endpoint_returns_one_run_per_genome(): void
    {
        $response = $this->postJson('/api/worldos/genomes/compare', [
            'ticks' => 50,
            'genomes' => [
                ['label' => 'A', 'diffusion_rate' => 0.05, 'entropy_coefficient' => 1.0],
                ['label' => 'B', 'diffusion_rate' => 0.15, 'entropy_coefficient' => 1.0],
            ],
        ]);

        $response->assertOk();
        $response->assertJsonCount(2, 'data.runs');
        $response->assertJsonStructure([
            'data' => ['runs' => [['label', 'genome', 'quality' => [
                'zone_diversity', 'event_density', 'phase_entropy', 'collapsed_to_uniform',
            ]]]],
        ]);
    }

    public function test_compare_endpoint_rejects_more_than_four_genomes(): void
    {
        $response = $this->postJson('/api/worldos/genomes/compare', [
            'ticks' => 50,
            'genomes' => array_fill(0, 5, ['label' => 'X', 'diffusion_rate' => 0.05]),
        ]);

        $response->assertStatus(422);
    }
}
```

Tạo `frontend/src/features/simulation/__tests__/genomeCompare.test.tsx`:

```tsx
import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { GenomeCompare } from '@/features/simulation';

const comparison = {
  runs: [
    {
      label: 'Baseline',
      genome: { diffusion_rate: 0.05, entropy_coefficient: 1.0 },
      quality: {
        zone_diversity: 0.02,
        event_density: 8,
        phase_entropy: 0.3,
        collapsed_to_uniform: true,
      },
    },
    {
      label: 'Calibrated',
      genome: { diffusion_rate: 0.11, entropy_coefficient: 1.4 },
      quality: {
        zone_diversity: 0.09,
        event_density: 19,
        phase_entropy: 0.7,
        collapsed_to_uniform: false,
      },
    },
  ],
};

describe('GenomeCompare', () => {
  it('hiển thị nhãn của từng lần chạy', () => {
    render(<GenomeCompare comparison={comparison} />);
    expect(screen.getByText('Baseline')).toBeInTheDocument();
    expect(screen.getByText('Calibrated')).toBeInTheDocument();
  });

  it('cảnh báo lần chạy bị hội tụ đồng nhất', () => {
    render(<GenomeCompare comparison={comparison} />);
    expect(screen.getByText(/hội tụ đồng nhất/i)).toBeInTheDocument();
  });

  it('không vỡ khi danh sách rỗng', () => {
    render(<GenomeCompare comparison={{ runs: [] }} />);
    expect(screen.getByText(/chưa có/i)).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec backend php artisan test --filter=CompareGenomesTest 2>&1 | tail -20
DC exec frontend npm run test -- src/features/simulation/__tests__/genomeCompare.test.tsx 2>&1 | tail -20
```

Expected: PHP 404 (route chưa có); TS `Cannot find export GenomeCompare`.

- [ ] **Step 3: Viết implementation tối thiểu**

**a.** `backend/app/Modules/Simulation/Actions/CompareGenomesAction.php`:

```php
<?php

declare(strict_types=1);

namespace App\Modules\Simulation\Actions;

use App\Contracts\ActionInterface;
use App\Contracts\SimulationEngineClientInterface;

/**
 * Chạy cùng một kịch bản với nhiều genome và trả về chỉ số chất lượng để so sánh.
 * Xem docs/superpowers/plans/2026-08-04-worldos-math-p2-genome-calibration.md
 */
final class CompareGenomesAction implements ActionInterface
{
    private const MAX_GENOMES = 4;

    public function __construct(
        private readonly SimulationEngineClientInterface $engine,
    ) {}

    /**
     * @param  array{ticks: int, genomes: array<int, array<string, mixed>>}  $input
     * @return array{runs: array<int, array<string, mixed>>}
     */
    public function execute(array $input): array
    {
        $genomes = array_slice($input['genomes'], 0, self::MAX_GENOMES);
        $ticks = max(1, min(5000, (int) ($input['ticks'] ?? 500)));

        $runs = [];
        foreach ($genomes as $i => $g) {
            $label = (string) ($g['label'] ?? 'Genome '.($i + 1));
            unset($g['label']);

            $response = $this->engine->advance(
                universeId: 0,
                ticks: $ticks,
                stateInput: [],
                worldConfig: [
                    'world_id' => 0,
                    'world_seed' => 20260804,
                    'genome' => $g,
                ],
            );

            $metrics = $response['snapshot']['metrics'] ?? [];

            $runs[] = [
                'label' => $label,
                'genome' => $g,
                'quality' => [
                    'zone_diversity' => (float) ($metrics['zone_diversity'] ?? 0.0),
                    'event_density' => (float) ($metrics['event_density'] ?? 0.0),
                    'phase_entropy' => (float) ($metrics['phase_entropy'] ?? 0.0),
                    'collapsed_to_uniform' => (bool) ($metrics['collapsed_to_uniform'] ?? false),
                ],
            ];
        }

        return ['runs' => $runs];
    }
}
```

**Lưu ý:** engine phải xuất bốn chỉ số này trong `metrics_json`. Nếu chưa, thêm chúng vào
`UniverseState::calculate_metrics` trong `engine/worldos-core/src/universe.rs` bằng cách
gọi `crate::quality` — kiểm tra trước khi viết controller.

**b.** `backend/app/Modules/Simulation/routes/api.php` — thêm route với validation:

```php
Route::post('/worldos/genomes/compare', function (\Illuminate\Http\Request $request, \App\Modules\Simulation\Actions\CompareGenomesAction $action) {
    $validated = $request->validate([
        'ticks' => ['nullable', 'integer', 'min:1', 'max:5000'],
        'genomes' => ['required', 'array', 'min:1', 'max:4'],
        'genomes.*.label' => ['nullable', 'string', 'max:64'],
        // Cận trên khớp BOUNDS trong bin/calibrate.rs — giữ beta*1.5*2.5 < 1.
        'genomes.*.diffusion_rate' => ['nullable', 'numeric', 'min:0', 'max:0.25'],
        'genomes.*.entropy_coefficient' => ['nullable', 'numeric', 'min:0', 'max:3'],
        'genomes.*.mutation_rate' => ['nullable', 'numeric', 'min:0', 'max:0.3'],
        'genomes.*.attractor_gravity' => ['nullable', 'numeric', 'min:0', 'max:3'],
        'genomes.*.complexity_bonus' => ['nullable', 'numeric', 'min:0', 'max:3'],
    ]);

    return response()->json(['data' => $action->execute($validated)]);
})->middleware('auth:sanctum');
```

**c.** `frontend/src/shared/types/api.ts` — thêm:

```typescript
export interface GenomeComparisonRun {
  label: string;
  genome: Record<string, number>;
  quality: {
    zone_diversity: number;
    event_density: number;
    phase_entropy: number;
    collapsed_to_uniform: boolean;
  };
}

export interface GenomeComparison {
  runs: GenomeComparisonRun[];
}
```

**d.** `frontend/src/features/simulation/components/GenomeCompare.tsx`:

```tsx
'use client';

import type { GenomeComparison } from '@/shared/types/api';

interface GenomeCompareProps {
  comparison: GenomeComparison;
}

export function GenomeCompare({ comparison }: GenomeCompareProps) {
  if (comparison.runs.length === 0) {
    return <p className="text-xs text-neutral-500">Chưa có lần chạy nào để so sánh.</p>;
  }

  return (
    <div className="overflow-x-auto">
      <table className="w-full text-sm">
        <thead>
          <tr className="text-left text-xs text-neutral-400">
            <th className="py-2 pr-4">Genome</th>
            <th className="py-2 pr-4">Đa dạng vùng</th>
            <th className="py-2 pr-4">Sự kiện / 1000 tick</th>
            <th className="py-2 pr-4">Entropy pha</th>
            <th className="py-2">Ghi chú</th>
          </tr>
        </thead>
        <tbody>
          {comparison.runs.map((run) => (
            <tr key={run.label} className="border-t border-neutral-800">
              <td className="py-2 pr-4 font-medium text-neutral-200">{run.label}</td>
              <td className="py-2 pr-4 tabular-nums">{run.quality.zone_diversity.toFixed(4)}</td>
              <td className="py-2 pr-4 tabular-nums">{run.quality.event_density.toFixed(1)}</td>
              <td className="py-2 pr-4 tabular-nums">{run.quality.phase_entropy.toFixed(3)}</td>
              <td className="py-2 text-xs">
                {run.quality.collapsed_to_uniform ? (
                  <span className="text-amber-500">Hội tụ đồng nhất</span>
                ) : (
                  <span className="text-neutral-500">—</span>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
```

**e.** `frontend/src/features/simulation/index.ts` — thêm:

```typescript
export { GenomeCompare } from './components/GenomeCompare';
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec backend php artisan test --filter=CompareGenomesTest 2>&1 | tail -15
DC exec backend vendor/bin/pint --test 2>&1 | tail -5
DC exec frontend npm run test -- src/features/simulation/__tests__/genomeCompare.test.tsx 2>&1 | tail -15
DC exec frontend npm run check 2>&1 | tail -10
```

Expected: 2 test PHP + 3 test TS PASS; pint và `npm run check` sạch.

- [ ] **Step 5: Commit**

```bash
git add backend/app/Modules/Simulation backend/tests/Feature/Simulation/CompareGenomesTest.php frontend/src/features/simulation frontend/src/shared/types/api.ts
git commit -m "feat: add genome comparison endpoint and UI

POST /api/worldos/genomes/compare runs the same scenario under up to four
genomes and returns the trajectory quality metrics side by side, so genome
changes can be judged instead of guessed at."
```

---

## Nghiệm thu P2

```bash
DC exec engine cargo test 2>&1 | tail -20
DC exec engine cargo test -p worldos-core --test heterogeneity -- --nocapture 2>&1 | tail -15
DC exec backend php artisan test 2>&1 | tail -20
DC exec frontend npm run check 2>&1 | tail -10
```

**Điều kiện đạt (roadmap §3):**

- [ ] Search 200 genome cho ra genome có `J` cao hơn baseline **≥20%**, ghi trong
      `docs/superpowers/specs/2026-08-04-genome-calibration-results.md`
- [ ] UI so sánh được ≥2 genome cạnh nhau
- [ ] Toàn bộ test xanh; golden master đã re-baseline **một lần duy nhất** (ở Task 4)
- [ ] `.dev_status.md` đã cập nhật
