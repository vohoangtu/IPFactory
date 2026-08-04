# WorldOS P1 — Heterogeneity & Live Fields Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Làm hệ sinh ra thế giới **đa dạng** thay vì hội tụ về đồng nhất — bằng cách cho
mỗi zone tham số riêng, bơm số hạng nguồn cho hai engine trường đang chết dần về 0, và
làm mềm hai ngưỡng cứng đang tạo hành vi nhị phân.

**Architecture:** Khuếch tán là ánh xạ co về hằng số; chỉ có ba thứ chống lại nó và cả ba
đều yếu. Plan này tấn công cả ba: (1) tham số genome biến thiên theo vùng, dẫn tất định từ
`world_seed`, (2) `PotentialFieldEngine` và `EmotionFieldEngine` nhận số hạng nguồn từ
trạng thái zone thay vì chỉ phân rã, (3) ngưỡng cứng `score > 0.6` và `Π ≥ 0.85` chuyển
sang kích hoạt trơn.

**Tech Stack:** Rust (workspace `engine/`), PHP 8.3 + Laravel 13, Next.js 16 + TypeScript.

**Phụ thuộc:** **Bắt buộc hoàn thành P0 và P3 trước.** P0 cung cấp `rng` để dẫn tham số
theo vùng; P3 đã xử lý đợt breaking change ở FE nên P1 chỉ cần thêm field (additive).

## Global Constraints

Kế thừa toàn bộ "Global Constraints" của `2026-08-04-worldos-math-roadmap.md`. Nhắc lại:

- **KHÔNG** chạy `cargo`/`composer`/`npm` trên host. Dùng `DC exec <service> ...`
- Cấm `rand::random` / `thread_rng` trong kernel (CI chặn — xem P0 Task 8)
- Mỗi task đổi động lực học phải re-baseline `EXPECTED_HASH` trong
  `engine/worldos-core/tests/golden_master.rs` ngay trong commit đó, kèm lý do

**Bối cảnh vấn đề** (từ `WORLDOS_MATHEMATICAL_MODEL.md` §10.2 và §11):

- Toán tử khuếch tán `𝒟 = I − βΨL_rw` là **ánh xạ co về không gian con hằng số**. Nếu chỉ
  có 𝒟, mọi zone hội tụ về một giá trị chung.
- Ba nguồn duy trì không đồng nhất đều yếu: cascade chỉ kích khi `Π ≥ 0.85`; bùng nổ trí
  tuệ có ngưỡng cứng 0.6; trôi văn hoá (sau P0 đã là nhiễu thật nhưng biên độ chỉ ±0.008).
- Phát hiện #6: `PotentialFieldEngine` không có số hạng nguồn → 5 trường áp lực về 0 sau
  ~230 tick (`0.97^230 ≈ 0.0009`). Mã có ghi chú `// Internal Deltas could be added here`.
- Phát hiện #7: `EmotionFieldEngine` decay 0.01/tick, không nguồn → về 0 sau ~100 tick.
- Phát hiện #12: hazard có **cả** ngưỡng cứng lẫn sigmoid nên `P_eff ∈ [0.5, 1]` — sigmoid
  không làm mềm ngưỡng, chỉ điều biến nửa trên.

---

## File Structure

**Tạo mới:**
- `engine/worldos-core/src/zone_params.rs` — dẫn tham số genome theo từng vùng

**Sửa (Rust):**
- `engine/worldos-core/src/lib.rs` — khai báo `pub mod zone_params;`
- `engine/worldos-core/src/systems/local_update.rs` — dùng `k₁` theo vùng
- `engine/worldos-core/src/systems/diffusion.rs` — dùng `β` theo vùng
- `engine/worldos-core/src/potential_fields.rs` — thêm số hạng nguồn
- `engine/worldos-core/src/systems/layer_behavior.rs` — bơm xung cảm xúc từ trạng thái zone
- `engine/worldos-core/src/universe_meta.rs:73-90` — làm mềm ngưỡng bùng nổ trí tuệ
- `engine/worldos-core/src/cascade.rs` — bỏ ngưỡng cứng, để sigmoid làm việc
- `engine/worldos-core/src/constants.rs` — hằng mới
- `engine/worldos-core/tests/golden_master.rs` — re-baseline

**Sửa (Frontend):**
- `frontend/src/shared/types/api.ts` — `WavefunctionData.wavefunction.pressures` đã có kiểu, thêm ghi chú
- `frontend/src/features/wavefunction/components/WavefunctionLens.tsx` — hiển thị 5 áp lực

---

## Task 1: Tham số genome theo từng vùng

**Files:**
- Create: `engine/worldos-core/src/zone_params.rs`
- Modify: `engine/worldos-core/src/lib.rs`
- Modify: `engine/worldos-core/src/systems/local_update.rs`, `engine/worldos-core/src/systems/diffusion.rs`
- Modify: `engine/worldos-core/tests/golden_master.rs`

**Interfaces:**
- Consumes: `crate::rng::{rng_unit, STREAM_ZONE_PARAM}`, `crate::types::KernelGenome`
- Produces:
  - `pub struct ZoneParams { pub diffusion_rate: f64, pub entropy_coefficient: f64 }`
  - `pub fn ZoneParams::derive(genome: &KernelGenome, world_seed: u64, zone_id: u32) -> ZoneParams`

Genome hiện là **một** vector cho cả vũ trụ, nên mọi zone có cùng động lực học vi mô. Task
này cho mỗi zone một biến thể riêng, dẫn tất định từ `(world_seed, zone_id)` — không thêm
state, không cần lưu, tái tạo được bất cứ lúc nào.

- [ ] **Step 1: Viết test thất bại**

Tạo `engine/worldos-core/src/zone_params.rs` với chỉ phần test:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::KernelGenome;

    #[test]
    fn test_params_are_deterministic() {
        let g = KernelGenome::default();
        let a = ZoneParams::derive(&g, 42, 7);
        let b = ZoneParams::derive(&g, 42, 7);
        assert_eq!(a.diffusion_rate, b.diffusion_rate);
        assert_eq!(a.entropy_coefficient, b.entropy_coefficient);
    }

    /// Điểm mấu chốt: hai zone khác nhau phải có tham số khác nhau.
    #[test]
    fn test_zones_get_distinct_params() {
        let g = KernelGenome::default();
        let vals: Vec<f64> = (0..8u32)
            .map(|z| ZoneParams::derive(&g, 42, z).diffusion_rate)
            .collect();
        for i in 0..vals.len() {
            for j in (i + 1)..vals.len() {
                assert!(
                    (vals[i] - vals[j]).abs() > 1e-6,
                    "zone {} và {} có cùng diffusion_rate {}", i, j, vals[i]
                );
            }
        }
    }

    /// Biến thiên phải quanh giá trị genome, trong dải [0.5x, 1.5x].
    #[test]
    fn test_params_stay_within_multiplier_band() {
        let g = KernelGenome::default();
        for z in 0..500u32 {
            let p = ZoneParams::derive(&g, 42, z);
            assert!(
                p.diffusion_rate >= g.diffusion_rate * 0.5
                    && p.diffusion_rate <= g.diffusion_rate * 1.5,
                "zone {}: diffusion_rate {} ngoài dải", z, p.diffusion_rate
            );
            assert!(
                p.entropy_coefficient >= g.entropy_coefficient * 0.5
                    && p.entropy_coefficient <= g.entropy_coefficient * 1.5,
                "zone {}: entropy_coefficient {} ngoài dải", z, p.entropy_coefficient
            );
        }
    }

    /// Trung bình trên nhiều zone phải hội tụ về giá trị genome — biến thiên
    /// làm đa dạng, không làm lệch hệ thống.
    #[test]
    fn test_mean_across_zones_matches_genome() {
        let g = KernelGenome::default();
        let n = 2000u32;
        let mean: f64 = (0..n)
            .map(|z| ZoneParams::derive(&g, 1, z).diffusion_rate)
            .sum::<f64>() / n as f64;
        assert!(
            (mean - g.diffusion_rate).abs() < g.diffusion_rate * 0.05,
            "trung bình {} lệch khỏi genome {}", mean, g.diffusion_rate
        );
    }

    /// Seed khác → phân bố tham số khác.
    #[test]
    fn test_different_seeds_give_different_layouts() {
        let g = KernelGenome::default();
        assert_ne!(
            ZoneParams::derive(&g, 1, 0).diffusion_rate,
            ZoneParams::derive(&g, 2, 0).diffusion_rate,
        );
    }
}
```

Thêm `pub mod zone_params;` vào `engine/worldos-core/src/lib.rs`.

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core zone_params 2>&1 | tail -20
```

Expected: FAIL biên dịch — `cannot find type ZoneParams in this scope`

- [ ] **Step 3: Viết implementation tối thiểu**

Chèn vào đầu `engine/worldos-core/src/zone_params.rs`:

```rust
//! Tham số genome biến thiên theo từng vùng.
//!
//! `KernelGenome` là một vector duy nhất cho cả vũ trụ, nên mọi zone có cùng động lực
//! học vi mô. Kết hợp với khuếch tán (vốn là ánh xạ co về hằng số), hệ hội tụ về đồng
//! nhất và mọi zone kể cùng một câu chuyện.
//!
//! Module này cho mỗi zone một biến thể riêng, dẫn tất định từ `(world_seed, zone_id)`.
//! Không thêm trạng thái nào phải lưu — tái tạo được bất cứ lúc nào.

use crate::rng::{rng_unit, STREAM_ZONE_PARAM};
use crate::types::KernelGenome;

/// Biên độ biến thiên: tham số của zone nằm trong `[0.5x, 1.5x]` giá trị genome.
const PARAM_SPREAD: f64 = 0.5;

#[derive(Debug, Clone, Copy)]
pub struct ZoneParams {
    pub diffusion_rate: f64,
    pub entropy_coefficient: f64,
}

impl ZoneParams {
    pub fn derive(genome: &KernelGenome, world_seed: u64, zone_id: u32) -> Self {
        // tick = 0: tham số cố định suốt vòng đời vũ trụ, không trôi theo thời gian.
        let z = zone_id as u64;
        let m_diff = 1.0 + (rng_unit(world_seed, 0, z, STREAM_ZONE_PARAM) * 2.0 - 1.0) * PARAM_SPREAD;
        let m_ent = 1.0
            + (rng_unit(world_seed, 0, z.wrapping_add(1 << 32), STREAM_ZONE_PARAM) * 2.0 - 1.0)
                * PARAM_SPREAD;

        Self {
            diffusion_rate: genome.diffusion_rate * m_diff,
            entropy_coefficient: genome.entropy_coefficient * m_ent,
        }
    }
}
```

**Dùng trong `local_update.rs`** — thay dòng tính `k1` (khoảng dòng 12):

```rust
    // k1 dẫn theo từng vùng — xem zone_params.rs
    let genome = world.genome.clone().unwrap_or_default();
```

rồi **bên trong** vòng lặp zone, ngay đầu thân vòng:

```rust
        let zp = crate::zone_params::ZoneParams::derive(&genome, world_seed, z.id);
        let k1 = zp.entropy_coefficient * constants::K1_ENTROPY_PER_STRUCTURED;
```

và xoá dòng `let k1 = genome.entropy_coefficient * constants::K1_ENTROPY_PER_STRUCTURED;`
ở ngoài vòng lặp.

**Dùng trong `diffusion.rs`** — thay `let beta = genome.diffusion_rate;` (dòng 10) bằng:

```rust
    let world_seed = world.seed_u64(state.universe_id);
```

và trong vòng `for i in 0..n_len_total`, thay `let beta_zone = beta * phase_factor;` bằng:

```rust
        let zp = crate::zone_params::ZoneParams::derive(&genome, world_seed, zone.id);
        let beta_zone = zp.diffusion_rate * phase_factor;
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core zone_params 2>&1 | tail -15
DC exec engine cargo test -p worldos-core 2>&1 | tail -20
```

Expected: 5 test PASS. Golden master FAIL → cập nhật `EXPECTED_HASH`, chạy lại tới xanh.

**Quan trọng:** kiểm tra `βψ` vẫn nằm trong dải ổn định. Với `β = 0.05 × 1.5 = 0.075`
và `ψ_max = 2.5` thì `βψ_max = 0.1875 < 1` — lược đồ Euler hiện vẫn ổn định. Nếu sau này
ai đó nâng `diffusion_rate` mặc định, phải kiểm tra lại bất đẳng thức này.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/zone_params.rs engine/worldos-core/src/lib.rs engine/worldos-core/src/systems/local_update.rs engine/worldos-core/src/systems/diffusion.rs engine/worldos-core/tests/golden_master.rs
git commit -m "feat(engine): derive per-zone genome parameters from the world seed

KernelGenome was a single vector for the whole universe, so every zone had
identical micro-dynamics. Combined with diffusion (a contraction toward the
constant subspace) the system homogenised and every zone told the same story.

Each zone now gets diffusion_rate and entropy_coefficient in [0.5x, 1.5x] of
the genome value, derived deterministically from (world_seed, zone_id).
Mean across zones still matches the genome. Max beta*psi is 0.1875, well
inside the Euler stability bound.

Golden master rebaselined."
```

---

## Task 2: Số hạng nguồn cho trường thế

**Files:**
- Modify: `engine/worldos-core/src/potential_fields.rs:22-36`
- Modify: `engine/worldos-core/src/constants.rs`
- Modify: `engine/worldos-core/tests/golden_master.rs`

**Interfaces:**
- Consumes: `ZoneState` (`material_stress`, `trauma`, `wealth_proxy`, `cultural`, `population_proxy`, `knowledge_frontier`)
- Produces: hằng mới `PRESSURE_SOURCE_GAIN: Fix = 0.06`

`P_i(t+1) = 0.97 P_i + 0.1(P̄_N − P_i)` không có nguồn. Khuếch tán bảo toàn tổng, `γ < 1`,
nên `Σ P_i → 0` với tốc độ `0.97ᵗ`. Sau ~230 tick cả năm trường về 0 vĩnh viễn. Chỗ ghi
`// Internal Deltas could be added here` chính là phần chưa cài.

- [ ] **Step 1: Viết test thất bại**

Thêm vào cuối `engine/worldos-core/src/potential_fields.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{UniverseState, ZoneState, ZoneStateSerial};

    fn stressed_universe() -> UniverseState {
        let mut s = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.material_stress = 0.8;
        z.trauma = 0.6;
        z.wealth_proxy = 0.9;
        z.population_proxy = 0.7;
        z.knowledge_frontier = 0.8;
        z.cultural.violence_tolerance = 0.7;
        z.cultural.myth_belief = 0.8;
        z.cultural.innovation_openness = 0.9;
        s.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });
        s
    }

    /// HỒI QUY phát hiện #6: áp lực không được teo về 0.
    #[test]
    fn test_pressures_reach_a_nonzero_steady_state() {
        let engine = PotentialFieldEngine::new();
        let mut s = stressed_universe();
        for _ in 0..500 {
            engine.update(&mut s);
        }
        let p = &s.zones[0].state.pressures;
        assert!(p.war > 0.01, "war teo về {}", p.war);
        assert!(p.economic > 0.01, "economic teo về {}", p.economic);
        assert!(p.religious > 0.01, "religious teo về {}", p.religious);
        assert!(p.migration > 0.01, "migration teo về {}", p.migration);
        assert!(p.innovation > 0.01, "innovation teo về {}", p.innovation);
    }

    /// Zone bình yên phải có áp lực thấp — nguồn phải phụ thuộc trạng thái.
    #[test]
    fn test_calm_zone_has_low_pressure() {
        let engine = PotentialFieldEngine::new();
        let mut s = UniverseState::new(1);
        s.zones.push(ZoneStateSerial {
            id: 0,
            state: ZoneState::new(100.0), // mọi thứ bằng 0
            neighbors: vec![],
        });
        for _ in 0..500 {
            engine.update(&mut s);
        }
        assert!(
            s.zones[0].state.pressures.war < 0.05,
            "zone bình yên vẫn có war = {}", s.zones[0].state.pressures.war
        );
    }

    /// Áp lực vẫn bị chặn trong [0, 1].
    #[test]
    fn test_pressures_stay_bounded() {
        let engine = PotentialFieldEngine::new();
        let mut s = stressed_universe();
        // đẩy mọi đầu vào lên cực đại
        {
            let z = &mut s.zones[0].state;
            z.material_stress = 1.0;
            z.trauma = 1.0;
            z.wealth_proxy = 1.0;
            z.population_proxy = 1.0;
            z.knowledge_frontier = 1.0;
            z.cultural.violence_tolerance = 1.0;
            z.cultural.myth_belief = 1.0;
            z.cultural.innovation_openness = 1.0;
        }
        for _ in 0..1000 {
            engine.update(&mut s);
        }
        let p = &s.zones[0].state.pressures;
        for (name, v) in [
            ("war", p.war), ("economic", p.economic), ("religious", p.religious),
            ("migration", p.migration), ("innovation", p.innovation),
        ] {
            assert!((0.0..=1.0).contains(&v), "{} = {} ngoài [0,1]", name, v);
        }
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core potential_fields 2>&1 | tail -20
```

Expected: `test_pressures_reach_a_nonzero_steady_state` FAIL — mọi trường bằng ~0.

- [ ] **Step 3: Viết implementation tối thiểu**

Thêm vào `engine/worldos-core/src/constants.rs`:

```rust
/// Hệ số nguồn cho trường thế (P1). Cân với decay 0.97: trạng thái ổn định
/// P* = gain*signal/(1-0.97) = 2*signal khi gain = 0.06, nên signal ∈ [0,0.5]
/// cho P* ∈ [0,1].
pub const PRESSURE_SOURCE_GAIN: Fix = 0.06;
```

Trong `engine/worldos-core/src/potential_fields.rs`, thay khối "1. Decay and Internal
Delta" (dòng 22-36) bằng:

```rust
        // 1. Decay + số hạng nguồn dẫn từ trạng thái zone.
        // Không có nguồn thì Σ P_i → 0 theo 0.97^t (≈ 0.0009 sau 230 tick) và mọi
        // trường áp lực chết vĩnh viễn — xem WORLDOS_MATHEMATICAL_MODEL.md §4.3.
        for i in 0..num_zones {
            let z = &universe.zones[i];
            let s = &z.state;
            let current = &s.pressures;
            let g = crate::constants::PRESSURE_SOURCE_GAIN;

            // Mỗi tín hiệu ∈ [0, 0.5] để trạng thái ổn định P* = 2*signal ∈ [0, 1].
            let sig_war = (s.material_stress * 0.3 + s.trauma * 0.2) * 0.5;
            let sig_econ = ((1.0 - s.wealth_proxy) * 0.3 + s.material_stress * 0.2) * 0.5;
            let sig_relig = (s.cultural.myth_belief * 0.35 + s.trauma * 0.15) * 0.5;
            let sig_migr = (s.population_proxy * 0.3 + s.material_stress * 0.2) * 0.5;
            let sig_innov =
                (s.cultural.innovation_openness * 0.3 + s.knowledge_frontier * 0.2) * 0.5;

            next_pressures[i].war = current.war * self.decay + g * sig_war;
            next_pressures[i].economic = current.economic * self.decay + g * sig_econ;
            next_pressures[i].religious = current.religious * self.decay + g * sig_relig;
            next_pressures[i].migration = current.migration * self.decay + g * sig_migr;
            next_pressures[i].innovation = current.innovation * self.decay + g * sig_innov;
        }
```

(Vế `violence_tolerance` cố ý không dùng cho `war` để tránh trùng lặp với `material_stress`;
nếu muốn thêm, phải giảm hệ số của hai vế kia để tổng tín hiệu vẫn ≤ 0.5.)

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core potential_fields 2>&1 | tail -15
DC exec engine cargo test -p worldos-core 2>&1 | tail -20
```

Expected: 3 test PASS. Golden master FAIL → cập nhật `EXPECTED_HASH`, chạy lại tới xanh.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/potential_fields.rs engine/worldos-core/src/constants.rs engine/worldos-core/tests/golden_master.rs
git commit -m "feat(engine): give potential fields a source term

PotentialFieldEngine was pure decay plus conservative diffusion, so the sum
of all five pressures decayed as 0.97^t and every field was numerically zero
after ~230 ticks. The code marked the gap with 'Internal Deltas could be
added here'.

Each pressure now accumulates a signal derived from zone state, scaled so the
steady state 2*signal lands inside [0, 1].

Golden master rebaselined."
```

---

## Task 3: Số hạng nguồn cho trường cảm xúc

**Files:**
- Modify: `engine/worldos-core/src/systems/layer_behavior.rs`
- Modify: `engine/worldos-core/tests/golden_master.rs`

**Interfaces:**
- Consumes: `EmotionFieldEngine::add_impulse` (đã có), `ZoneState`
- Produces: không có API mới

`EmotionFieldEngine::update` chỉ trừ `decay_rate` mỗi tick, và không chỗ nào gọi
`add_impulse`. Trường cảm xúc về 0 sau ~100 tick với `decay = 0.01`.

- [ ] **Step 1: Viết test thất bại**

Thêm vào cuối `engine/worldos-core/src/systems/layer_behavior.rs`:

```rust
#[cfg(test)]
mod tests {
    use crate::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

    fn fearful_universe() -> UniverseState {
        let mut s = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.material_stress = 0.9;
        z.trauma = 0.8;
        z.entropy = 0.7;
        z.cultural.collective_trust = 0.2;
        s.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });
        s
    }

    /// HỒI QUY phát hiện #7: trường cảm xúc không được teo về 0.
    #[test]
    fn test_emotion_field_does_not_decay_to_zero() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut s = fearful_universe();
        for _ in 0..300 {
            super::run(&mut s, &world);
        }
        let f = &s.behavior_context.emotion_fields[0];
        assert!(f.fear > 0.01, "fear teo về {}", f.fear);
    }

    /// Zone yên bình phải có sợ hãi thấp — nguồn phải phụ thuộc trạng thái.
    #[test]
    fn test_calm_zone_has_low_fear() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut s = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.cultural.collective_trust = 0.9;
        s.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });
        for _ in 0..300 {
            super::run(&mut s, &world);
        }
        assert!(
            s.behavior_context.emotion_fields[0].fear < 0.2,
            "zone yên bình có fear = {}", s.behavior_context.emotion_fields[0].fear
        );
    }

    /// Cảm xúc bị chặn trong [0, 1].
    #[test]
    fn test_emotion_fields_stay_bounded() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut s = fearful_universe();
        for _ in 0..1000 {
            super::run(&mut s, &world);
        }
        let f = &s.behavior_context.emotion_fields[0];
        for (name, v) in [("fear", f.fear), ("anger", f.anger), ("hope", f.hope), ("trust", f.trust)] {
            assert!((0.0..=1.0).contains(&v), "{} = {} ngoài [0,1]", name, v);
        }
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core layer_behavior 2>&1 | tail -20
```

Expected: `test_emotion_field_does_not_decay_to_zero` FAIL — `fear` bằng 0.

- [ ] **Step 3: Viết implementation tối thiểu**

Trong `engine/worldos-core/src/systems/layer_behavior.rs`, ngay sau lời gọi
`emotion_engine.update(...)`, thêm khối bơm xung:

```rust
    // Bơm xung cảm xúc từ trạng thái zone. Không có nguồn thì trường chỉ có decay
    // và về 0 sau ~100 tick — xem WORLDOS_MATHEMATICAL_MODEL.md §4.3.
    // Biên độ xung cân với decay_rate 0.01 để trạng thái ổn định nằm trong [0, 1].
    for (idx, z) in state.zones.iter().enumerate() {
        let s = &z.state;
        let impulse = crate::types::EmotionField {
            fear: ((s.material_stress * 0.5 + s.trauma * 0.3 + s.entropy * 0.2) * 0.012) as f32,
            anger: ((s.inequality * 0.5 + s.cultural.violence_tolerance * 0.5) * 0.012) as f32,
            hope: ((s.knowledge_frontier * 0.5 + (1.0 - s.entropy) * 0.5) * 0.012) as f32,
            trust: ((s.cultural.collective_trust * 0.7
                + s.cultural.institutional_respect * 0.3)
                * 0.012) as f32,
        };
        emotion_engine.add_impulse(&mut state.behavior_context, idx, impulse);
    }
```

**Lưu ý mượn/trả (borrow):** vòng lặp đọc `state.zones` trong khi ghi
`state.behavior_context` — Rust không cho mượn `state` hai kiểu cùng lúc qua field. Tách
bằng destructuring trước vòng lặp:

```rust
    let UniverseState { zones, behavior_context, .. } = state;
    for (idx, z) in zones.iter().enumerate() {
        // … dựng impulse như trên …
        emotion_engine.add_impulse(behavior_context, idx, impulse);
    }
```

Nếu cách destructuring gây xung đột với các lời gọi phía sau trong hàm, đặt khối này vào
một scope `{ }` riêng để mượn kết thúc sớm.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core layer_behavior 2>&1 | tail -15
DC exec engine cargo test -p worldos-core 2>&1 | tail -20
```

Expected: 3 test PASS; golden master FAIL → cập nhật, chạy lại tới xanh.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/systems/layer_behavior.rs engine/worldos-core/tests/golden_master.rs
git commit -m "feat(engine): drive emotion fields from zone state

EmotionFieldEngine only ever subtracted decay_rate and add_impulse was never
called, so all four fields hit zero after ~100 ticks and the meso/crowd layer
had nothing to react to. Each zone now emits an impulse derived from its
stress, trauma, inequality and trust.

Golden master rebaselined."
```

---

## Task 4: Làm mềm hai ngưỡng cứng

**Files:**
- Modify: `engine/worldos-core/src/universe_meta.rs:73-90` (bùng nổ trí tuệ)
- Modify: `engine/worldos-core/src/cascade.rs` (bỏ ngưỡng cứng ở hazard)
- Modify: `engine/worldos-core/tests/golden_master.rs`

**Interfaces:**
- Consumes: `constants::{COLLAPSE_THRESHOLD, HAZARD_SIGMOID_STEEPNESS}`
- Produces: không có API mới

Hai vấn đề:
- Bùng nổ trí tuệ dùng `if score > 0.6 { boost = score * 0.02 }` — vực thẳm: dưới 0.6
  không có gì, trên 0.6 hồi tiếp dương mạnh. Chuyển sang kích hoạt trơn.
- Hazard dùng **cả** `Π ≥ 0.85` **lẫn** sigmoid nên `P_eff ∈ [0.5, 1]` (phát hiện #12).
  Bỏ ngưỡng cứng để sigmoid làm đúng việc của nó.

- [ ] **Step 1: Viết test thất bại**

Thêm vào `#[cfg(test)] mod tests` cuối `engine/worldos-core/src/universe_meta.rs`:

```rust
    /// Kích hoạt phải trơn: score ngay dưới 0.6 vẫn phải có boost nhỏ,
    /// không phải nhảy vực từ 0.
    #[test]
    fn test_intelligence_explosion_activates_smoothly() {
        use crate::types::{ZoneState, ZoneStateSerial};

        let build = |frontier: f64| {
            let mut s = UniverseState::new(1);
            let mut z = ZoneState::new(100.0);
            z.knowledge_frontier = frontier;
            z.tech_ceiling = 1.0;
            z.free_energy = 50.0;
            z.cultural.innovation_openness = 0.8;
            z.entropy = 0.1;
            z.embodied_knowledge = 0.3;
            s.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });
            s
        };

        // score = 0.4*f + 0.3*min(1, 0.5) + 0.3*0.8 - 0.3*0.1 = 0.4f + 0.36
        // f = 0.55 -> score = 0.58 (dưới ngưỡng cũ 0.6)
        let mut below = build(0.55);
        let before = below.zones[0].state.embodied_knowledge;
        below.apply_intelligence_explosion();
        let delta_below = below.zones[0].state.embodied_knowledge - before;

        assert!(
            delta_below > 0.0,
            "score dưới 0.6 không nhận boost nào — vẫn là ngưỡng vực thẳm"
        );

        // Trên ngưỡng phải mạnh hơn hẳn.
        let mut above = build(0.95);
        let before2 = above.zones[0].state.embodied_knowledge;
        above.apply_intelligence_explosion();
        let delta_above = above.zones[0].state.embodied_knowledge - before2;

        assert!(
            delta_above > delta_below * 2.0,
            "boost không tăng đủ nhanh theo score: {} vs {}", delta_above, delta_below
        );
    }
```

Thêm vào `#[cfg(test)] mod tests` cuối `engine/worldos-core/src/cascade.rs`:

```rust
    /// HỒI QUY phát hiện #12: áp lực dưới ngưỡng vẫn phải có xác suất chuyển pha
    /// khác 0 (nhỏ), thay vì bị chặn cứng về 0.
    #[test]
    fn test_pressure_below_threshold_can_still_transition() {
        let world = seeded_world(31337);
        let mut fired = false;

        for trial in 0..400u64 {
            let mut state = UniverseState::with_one_zone(1, 100.0);
            state.tick = trial;
            {
                let z = &mut state.zones[0].state;
                // Π ≈ 0.2*0.7 + 0.3*0.7 + 0.2*0.7 + 0.3*0.7 = 0.7 — dưới 0.85
                z.inequality = 0.7;
                z.entropy = 0.7;
                z.trauma = 0.7;
                z.material_stress = 0.7;
            }
            let p = state.pressure_at_zone(0, None);
            assert!(p < constants::COLLAPSE_THRESHOLD, "kịch bản test sai: Π = {}", p);

            tick_with_cascade(&mut state, &world, 20, None);
            if state.zones[0].state.cascade_phase != CascadePhase::Normal {
                fired = true;
                break;
            }
        }

        assert!(
            fired,
            "áp lực 0.7 không bao giờ chuyển pha trong 400 lần thử — ngưỡng cứng vẫn còn"
        );
    }
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core test_intelligence_explosion_activates_smoothly 2>&1 | tail -20
DC exec engine cargo test -p worldos-core test_pressure_below_threshold 2>&1 | tail -20
```

Expected: cả hai FAIL — "vẫn là ngưỡng vực thẳm" và "ngưỡng cứng vẫn còn".

- [ ] **Step 3: Viết implementation tối thiểu**

**a.** `engine/worldos-core/src/universe_meta.rs` — thay thân `apply_intelligence_explosion`:

```rust
    /// Level-8: Intelligence Explosion — high knowledge/energy/openness boosts growth.
    ///
    /// Kích hoạt trơn thay cho ngưỡng cứng `score > 0.6`. Ngưỡng cứng tạo hành vi
    /// nhị phân: hoặc không bao giờ chạm, hoặc chạm rồi bị hút hẳn về H→0, Θ→1.
    /// Sigmoid cho dải trung gian, tức là dải câu chuyện.
    pub fn apply_intelligence_explosion(&mut self) {
        const ACTIVATION_MIDPOINT: f64 = 0.6;
        const ACTIVATION_STEEPNESS: f64 = 12.0;

        for z in &mut self.zones {
            let score = z.state.knowledge_frontier * 0.4
                + (z.state.free_energy / (z.state.base_mass + 1e-6)).min(1.0) * 0.3
                + z.state.cultural.innovation_openness * 0.3
                - z.state.entropy * 0.3;

            let activation =
                1.0 / (1.0 + (-ACTIVATION_STEEPNESS * (score - ACTIVATION_MIDPOINT)).exp());
            let boost = score.max(0.0) * 0.02 * activation;
            if boost <= 0.0 {
                continue;
            }

            z.state.embodied_knowledge = (z.state.embodied_knowledge + boost).min(1.0);
            z.state.knowledge_frontier =
                (z.state.knowledge_frontier + boost).min(z.state.tech_ceiling);
            z.state.tech_ceiling = (z.state.tech_ceiling + boost * 0.5).min(1.0);
            z.state.free_energy += boost * z.state.base_mass * 0.1;

            // Feedback Loop: High intelligence organizes the system, reducing local entropy
            z.state.entropy = (z.state.entropy - boost * 0.5).max(0.0);
        }
    }
```

**b.** `engine/worldos-core/src/cascade.rs` — bỏ điều kiện ngưỡng cứng. Thay:

```rust
        if p >= constants::COLLAPSE_THRESHOLD && roll < p_transition {
```

bằng:

```rust
        // Chỉ dùng sigmoid: điều kiện `p >= COLLAPSE_THRESHOLD` cộng thêm khiến
        // P_eff ∈ [0.5, 1] — sigmoid không làm mềm ngưỡng mà chỉ điều biến nửa trên.
        // Xem WORLDOS_MATHEMATICAL_MODEL.md §6.2.
        if roll < p_transition {
```

và đổi nhánh `else if` phục hồi cho khớp:

```rust
        } else if p < constants::COLLAPSE_THRESHOLD {
```

giữ nguyên — nhánh này vẫn đúng: chỉ phục hồi khi áp lực thật sự thấp.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core 2>&1 | tail -25
```

Expected: 2 test mới PASS. **Chú ý:** `test_cascade_phase_famine_riots_collapse` (test cũ)
có thể cần nhiều tick hơn hoặc ít hơn — kiểm tra nó vẫn xanh. Nếu đỏ vì cascade giờ xảy
ra **nhanh hơn**, đó là hành vi mong đợi; điều chỉnh số vòng lặp trong test cũ và ghi rõ
lý do trong commit.

Golden master FAIL → cập nhật `EXPECTED_HASH`, chạy lại tới xanh.

**Kiểm tra tần suất sụp đổ không bùng nổ:**

```bash
DC exec engine cargo test -p worldos-core test_exhaustive_multi_tick_boundedness 2>&1 | tail -10
```

Expected: PASS — bất biến bị chặn vẫn giữ.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/universe_meta.rs engine/worldos-core/src/cascade.rs engine/worldos-core/tests/golden_master.rs
git commit -m "fix(engine): soften the two cliff thresholds

Intelligence explosion gated on score > 0.6, so the only positive feedback
loop in the kernel was all-or-nothing. Now scaled by a sigmoid around the
same midpoint, giving a gradient of outcomes instead of a binary.

The hazard model applied BOTH a hard cut at COLLAPSE_THRESHOLD and a sigmoid,
so effective transition probability was [0.5, 1] and the sigmoid never
softened anything. Dropped the hard cut.

Golden master rebaselined."
```

---

## Task 5: Hiển thị áp lực ở frontend

**Files:**
- Modify: `frontend/src/features/wavefunction/components/WavefunctionLens.tsx`
- Test: `frontend/src/features/wavefunction/__tests__/pressurePanel.test.tsx`

**Interfaces:**
- Consumes: `WavefunctionData.wavefunction.pressures: Record<string, number>` (kiểu đã có
  sẵn trong `shared/types/api.ts:188` — không cần đổi contract)
- Produces: không có type mới

Trước P1 mọi giá trị `pressures` đều bằng 0 nên hiển thị chúng là vô nghĩa. Sau Task 2
chúng có giá trị thật.

- [ ] **Step 1: Viết test thất bại**

Tạo `frontend/src/features/wavefunction/__tests__/pressurePanel.test.tsx`:

```tsx
import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { PressurePanel } from '@/features/wavefunction';

describe('PressurePanel', () => {
  it('hiển thị cả năm trường áp lực', () => {
    render(
      <PressurePanel
        pressures={{
          war: 0.42,
          economic: 0.31,
          religious: 0.18,
          migration: 0.55,
          innovation: 0.27,
        }}
      />,
    );

    expect(screen.getByText(/war/i)).toBeInTheDocument();
    expect(screen.getByText(/economic/i)).toBeInTheDocument();
    expect(screen.getByText(/religious/i)).toBeInTheDocument();
    expect(screen.getByText(/migration/i)).toBeInTheDocument();
    expect(screen.getByText(/innovation/i)).toBeInTheDocument();
  });

  it('hiển thị giá trị dạng phần trăm', () => {
    render(<PressurePanel pressures={{ war: 0.42 }} />);
    expect(screen.getByText('42%')).toBeInTheDocument();
  });

  it('báo trạng thái tĩnh lặng khi mọi áp lực bằng 0', () => {
    render(
      <PressurePanel
        pressures={{ war: 0, economic: 0, religious: 0, migration: 0, innovation: 0 }}
      />,
    );
    expect(screen.getByText(/không có áp lực/i)).toBeInTheDocument();
  });

  it('không vỡ khi thiếu dữ liệu', () => {
    render(<PressurePanel pressures={{}} />);
    expect(screen.getByText(/không có áp lực/i)).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec frontend npm run test -- src/features/wavefunction/__tests__/pressurePanel.test.tsx 2>&1 | tail -20
```

Expected: FAIL — `PressurePanel` không được export từ `@/features/wavefunction`

- [ ] **Step 3: Viết implementation tối thiểu**

Tạo `frontend/src/features/wavefunction/components/PressurePanel.tsx`:

```tsx
'use client';

const PRESSURE_LABELS: Record<string, string> = {
  war: 'War',
  economic: 'Economic',
  religious: 'Religious',
  migration: 'Migration',
  innovation: 'Innovation',
};

interface PressurePanelProps {
  pressures: Record<string, number>;
}

/**
 * Năm trường áp lực từ PotentialFieldEngine.
 * Trước P1 chúng luôn bằng 0 (engine chỉ có decay, không có nguồn) nên không
 * được hiển thị. Xem docs/superpowers/plans/2026-08-04-worldos-math-p1-heterogeneity.md
 */
export function PressurePanel({ pressures }: PressurePanelProps) {
  const entries = Object.entries(PRESSURE_LABELS)
    .map(([key, label]) => ({ key, label, value: pressures[key] ?? 0 }))
    .filter((e) => e.value > 0);

  if (entries.length === 0) {
    return (
      <p className="text-xs text-neutral-500">Không có áp lực nào đang hoạt động.</p>
    );
  }

  return (
    <ul className="flex flex-col gap-2">
      {entries.map(({ key, label, value }) => (
        <li key={key} className="flex items-center gap-3">
          <span className="w-24 shrink-0 text-xs text-neutral-400">{label}</span>
          <span
            className="h-1.5 flex-1 overflow-hidden rounded-full bg-neutral-800"
            role="presentation"
          >
            <span
              className="block h-full rounded-full bg-amber-500"
              style={{ width: `${Math.min(100, Math.round(value * 100))}%` }}
            />
          </span>
          <span className="w-10 shrink-0 text-right text-xs tabular-nums text-neutral-300">
            {Math.round(value * 100)}%
          </span>
        </li>
      ))}
    </ul>
  );
}
```

Export qua public API — thêm vào `frontend/src/features/wavefunction/index.ts`:

```typescript
export { PressurePanel } from './components/PressurePanel';
```

Dùng trong `frontend/src/features/wavefunction/components/WavefunctionLens.tsx` — thêm
import nội bộ và chèn vào JSX ở khu vực hiển thị trường:

```tsx
import { PressurePanel } from './PressurePanel';
```

```tsx
        <section>
          <h3 className="mb-2 text-sm font-medium text-neutral-200">Áp lực vùng</h3>
          <PressurePanel pressures={data.wavefunction.pressures ?? {}} />
        </section>
```

(Đổi `data` thành tên biến dữ liệu thật của component — mở file để xác nhận.)

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec frontend npm run test -- src/features/wavefunction/__tests__/pressurePanel.test.tsx 2>&1 | tail -15
DC exec frontend npm run check 2>&1 | tail -15
DC exec frontend npm run test 2>&1 | tail -20
```

Expected: 4 test PASS; `npm run check` sạch (đặc biệt ESLint `no-restricted-imports` —
`WavefunctionLens` import bằng đường dẫn tương đối nội bộ feature là hợp lệ).

- [ ] **Step 5: Commit**

```bash
git add frontend/src/features/wavefunction/
git commit -m "feat(frontend): surface the five zone pressure fields

They were always zero before P1 gave PotentialFieldEngine a source term, so
showing them was pointless. Now they carry signal."
```

---

## Nghiệm thu P1

```bash
DC exec engine cargo test 2>&1 | tail -20
DC exec engine cargo test -p worldos-core --test golden_master 2>&1 | tail -5
DC exec backend php artisan test 2>&1 | tail -20
DC exec frontend npm run check 2>&1 | tail -10
DC exec frontend npm run test 2>&1 | tail -20
```

**Điều kiện đạt (theo roadmap §3):**

- [ ] Phương sai không gian của `entropy` giữa các zone tại tick 2000 > 0.05 trên ≥8/10 seed
- [ ] Cả 5 trường `pressures` khác 0 tại tick 500
- [ ] Toàn bộ test Rust / PHP / TS xanh; golden master ổn định
- [ ] `.dev_status.md` đã cập nhật

**Kiểm chứng điều kiện đa dạng** — viết một test tích hợp và chạy nó:

Tạo `engine/worldos-core/tests/heterogeneity.rs`:

```rust
//! Nghiệm thu P1: hệ phải giữ được tính không đồng nhất giữa các zone.

use worldos_core::cascade::tick_with_cascade;
use worldos_core::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

fn variance(xs: &[f64]) -> f64 {
    let n = xs.len() as f64;
    let mean = xs.iter().sum::<f64>() / n;
    xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n
}

#[test]
fn test_zone_entropy_stays_heterogeneous_across_seeds() {
    let mut passed = 0;

    for seed in 1..=10u64 {
        let world = WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(seed)),
            ..Default::default()
        };

        let mut state = UniverseState::new(1);
        for i in 0..8u32 {
            let mut z = ZoneState::new(100.0);
            z.structured_mass = 40.0;
            z.population_proxy = 0.4;
            z.update_material_stress();
            state.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
        }
        for i in 0..8usize {
            state.zones[i].neighbors = vec![((i + 7) % 8) as u32, ((i + 1) % 8) as u32];
        }

        for _ in 0..2000 {
            let idx = state.build_macro_index();
            tick_with_cascade(&mut state, &world, 4, Some(&idx));
        }

        let entropies: Vec<f64> = state.zones.iter().map(|z| z.state.entropy).collect();
        let v = variance(&entropies);
        println!("seed {}: variance = {:.5}", seed, v);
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
```

```bash
DC exec engine cargo test -p worldos-core --test heterogeneity -- --nocapture 2>&1 | tail -20
```

Nếu chưa đạt 8/10, tăng `PARAM_SPREAD` trong `zone_params.rs` (0.5 → 0.7) hoặc tăng
`CULTURAL_DRIFT_MAGNITUDE`, rồi chạy lại. **Không** giảm `diffusion_rate` để đạt chỉ tiêu —
điều đó chỉ che vấn đề bằng cách tắt khuếch tán.
