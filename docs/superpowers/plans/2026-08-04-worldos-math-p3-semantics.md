# WorldOS P3 — Semantic Coherence & API Ripple Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Làm cho các đại lượng xuất ra API mang đúng một nghĩa xác định — `civ_fields`
trở thành đại lượng phái sinh thuần, attractor dùng hình học đồ thị thật, lây lan niềm tin
được nối lại ở độ phức tạp chạy được, và mọi mã chết bị xoá — rồi đồng bộ thay đổi đó
xuống Laravel DTO và frontend trong cùng PR.

**Architecture:** Kernel Rust là nguồn chân lý. Ba thay đổi ngữ nghĩa (Φ, attractor, belief)
làm giá trị số xuất ra khác trước, nên proto giữ nguyên nhưng **ý nghĩa** đổi → bắt buộc
cập nhật FE cùng lúc (quyết định: breaking in place). Snapshot cũ được đánh dấu bằng
`schema_version` để FE cảnh báo khi biểu đồ bắc qua ranh giới.

**Tech Stack:** Rust (workspace `engine/`), PHP 8.3 + Laravel 13, Next.js 16 + React 19 +
TypeScript, PostgreSQL 18.

**Phụ thuộc:** **Bắt buộc hoàn thành P0 trước.** Không có golden master tái lập thì không
phân biệt được thay đổi do plan này với nhiễu RNG.

## Global Constraints

Kế thừa toàn bộ "Global Constraints" của `2026-08-04-worldos-math-roadmap.md`. Nhắc lại
những điều dễ vi phạm nhất trong plan này:

- **KHÔNG** chạy `cargo`/`composer`/`npm` trên host. Dùng `DC exec <service> ...`
  (`DC` = `docker compose -f deployment/docker-compose.prod.yml`)
- Import feature ở FE chỉ qua public API `@/features/<name>`, không chạm internals.
  ESLint `no-restricted-imports` sẽ chặn nếu vi phạm
- Rust/PHP/TS lint và test phải xanh trước mỗi commit
- **Mỗi task đổi động lực học phải re-baseline `EXPECTED_HASH` trong
  `engine/worldos-core/tests/golden_master.rs` ngay trong commit đó**, kèm dòng giải thích

**Bối cảnh vấn đề** (từ `WORLDOS_MATHEMATICAL_MODEL.md` §11):

| # | Sai lệch | Hệ quả |
|---|---|---|
| 9 | Attractor dùng `\|zone_id_i − zone_id_a\|`, khuếch tán dùng đồ thị | Hai hình học mâu thuẫn trong một mô hình |
| 10 | `Φ` vừa tính lại từ đầu mỗi tick vừa bị nhân 0.4 | Số xuất API thấp hơn công thức ~60%, không mang nghĩa xác định |
| 8 | Lây lan niềm tin bị vô hiệu (`actor_count = 1`) | Cosine similarity + peer averaging là mã chết, lại còn `O(A²)` |
| 11 | `META_CYCLE_SCI_THRESHOLD = 0.2` khai báo nhưng dùng 0.3 | Hằng chết, ngưỡng thực khác tài liệu |
| 13 | `calculate_utility` không dùng để chọn hành động | Hai hệ quyết định song song |
| — | Laravel `FieldDiffusionEngine` khuếch tán `civ_fields` **lần thứ hai** sau Rust | Khuếch tán chồng, hệ số hiệu dụng không xác định |

---

## File Structure

**Tạo mới:**
- `engine/worldos-core/src/graph_distance.rs` — BFS khoảng cách trên đồ thị zone, có cache
- `backend/database/migrations/2026_08_04_120000_add_schema_version_to_universe_snapshots.php`
- `frontend/src/shared/lib/schemaVersion.ts` — hằng + helper cảnh báo ranh giới

**Sửa (Rust):**
- `engine/worldos-core/src/lib.rs` — khai báo `pub mod graph_distance;`
- `engine/worldos-core/src/systems/diffusion.rs:186-194` — xoá decay `Φ`
- `engine/worldos-core/src/universe_social.rs:104-117` — attractor dùng BFS
- `engine/worldos-core/src/universe_meta.rs:148` — dùng hằng `META_CYCLE_SCI_THRESHOLD`
- `engine/worldos-core/src/agent.rs:72-85` — xoá `calculate_utility`
- `engine/worldos-grpc/src/engine.rs:364-380` — nối lại lây lan niềm tin
- `engine/worldos-grpc/src/belief.rs:110-165` — chuyển contagion sang `O(|E|)`
- `engine/worldos-core/tests/golden_master.rs` — re-baseline

**Sửa (Laravel):**
- `backend/app/Modules/Simulation/Core/Runtime/Stages/MetaCosmicStage.php:66` — bỏ khuếch tán chồng
- `backend/app/Modules/Simulation/Core/Supervisor/SnapshotManager.php:41-70` — ghi `schema_version`
- `backend/app/Modules/Simulation/Models/UniverseSnapshot.php` — thêm vào `$fillable`

**Sửa (Frontend):**
- `frontend/src/shared/types/api.ts` — `Snapshot`, `SnapshotDetail`, `BranchComparisonSide`
- `frontend/src/features/wavefunction/components/{WavefunctionGauges,EntropyChart}.tsx`
- `frontend/src/features/civilization/components/CivilizationLens.tsx`
- `frontend/src/features/chronicle/components/MetricsSparkline.tsx`

---

## Task 1: `civ_fields` trở thành đại lượng phái sinh

**Files:**
- Modify: `engine/worldos-core/src/systems/diffusion.rs:186-194`
- Modify: `engine/worldos-core/tests/golden_master.rs` (re-baseline)

**Interfaces:**
- Consumes: `constants::FIELD_PRESERVATION_RATE` (sẽ không còn dùng cho `Φ`)
- Produces: không có API mới; `Φ` xuất ra khớp đúng công thức §3.4 của tài liệu toán học

Hiện `ℒ` tính lại `Φ` từ đầu mỗi tick, rồi `𝒟` nhân nó với 0.4 trước khi cộng khuếch tán.
Kết quả: giá trị đi vào `refresh_aggregates` và ra API luôn thấp hơn ~60% so với công
thức. Quyết định (roadmap §): `Φ` là **đại lượng phái sinh** → bỏ decay.

- [ ] **Step 1: Viết test thất bại**

Thêm vào `#[cfg(test)] mod tests` cuối `engine/worldos-core/src/systems/diffusion.rs`:

```rust
#[cfg(test)]
mod tests {
    use crate::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

    /// Một zone cô lập (không láng giềng) không có số hạng khuếch tán,
    /// nên Φ sau tick phải khớp ĐÚNG công thức sinh trong local_update.
    #[test]
    fn test_isolated_zone_civ_fields_match_genesis_formula() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut state = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.structured_mass = 40.0;
        z.entropy = 0.25;
        z.embodied_knowledge = 0.3;
        z.knowledge_frontier = 0.2;
        z.update_material_stress();
        state.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });

        state.tick(&world, None);

        let s = &state.zones[0].state;
        let x = s.structured_mass / (s.base_mass + 1e-6);
        let expected_survival = (x * 0.4 + (1.0 - s.entropy) * 0.6).clamp(0.0, 1.0);

        assert!(
            (s.civ_fields.survival - expected_survival).abs() < 1e-9,
            "survival = {} nhưng công thức cho {} — vẫn còn decay 0.4",
            s.civ_fields.survival, expected_survival
        );
    }

    /// Φ không được teo dần khi trạng thái vật chất đứng yên.
    #[test]
    fn test_civ_fields_do_not_decay_over_ticks() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut state = UniverseState::new(1);
        let mut z = ZoneState::new(100.0);
        z.structured_mass = 40.0;
        z.entropy = 0.25;
        z.update_material_stress();
        state.zones.push(ZoneStateSerial { id: 0, state: z, neighbors: vec![] });

        state.tick(&world, None);
        let after_first = state.zones[0].state.civ_fields.survival;
        for _ in 0..10 {
            state.tick(&world, None);
        }
        let after_ten = state.zones[0].state.civ_fields.survival;

        assert!(
            (after_ten - after_first).abs() < 0.05,
            "survival trôi từ {} xuống {} — vẫn đang bị nhân hệ số bảo tồn",
            after_first, after_ten
        );
    }

    /// Khuếch tán vẫn phải hoạt động: zone Φ thấp cạnh zone Φ cao phải được kéo lên.
    #[test]
    fn test_civ_field_diffusion_still_works() {
        let world = WorldConfig { world_id: 1, ..Default::default() };
        let mut state = UniverseState::new(1);

        let mut hi = ZoneState::new(100.0);
        hi.structured_mass = 90.0;
        hi.entropy = 0.05;
        hi.update_material_stress();

        let mut lo = ZoneState::new(100.0);
        lo.structured_mass = 5.0;
        lo.entropy = 0.8;
        lo.update_material_stress();

        state.zones.push(ZoneStateSerial { id: 0, state: hi, neighbors: vec![1] });
        state.zones.push(ZoneStateSerial { id: 1, state: lo, neighbors: vec![0] });

        state.tick(&world, None);

        assert!(
            state.zones[0].state.civ_fields.survival > state.zones[1].state.civ_fields.survival,
            "zone giàu phải vẫn cao hơn zone nghèo sau khuếch tán"
        );
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core diffusion::tests 2>&1 | tail -25
```

Expected: `test_isolated_zone_civ_fields_match_genesis_formula` FAIL — giá trị thực bằng
khoảng 40% giá trị công thức. `test_civ_fields_do_not_decay_over_ticks` có thể PASS
(vì `ℒ` tính lại mỗi tick nên nó ổn định ở mức 0.4×) — giữ nó làm lưới chắn.

- [ ] **Step 3: Viết implementation tối thiểu**

Trong `engine/worldos-core/src/systems/diffusion.rs`, xoá **toàn bộ** khối 8 dòng decay
(dòng 186-194, bắt đầu bằng `// Apply decay`):

```rust
        // Apply decay
        z.state.civ_fields.survival *= constants::FIELD_PRESERVATION_RATE;
        z.state.civ_fields.reproduction *= constants::FIELD_PRESERVATION_RATE;
        z.state.civ_fields.wealth *= constants::FIELD_PRESERVATION_RATE;
        z.state.civ_fields.power *= constants::FIELD_PRESERVATION_RATE;
        z.state.civ_fields.knowledge *= constants::FIELD_PRESERVATION_RATE;
        z.state.civ_fields.meaning *= constants::FIELD_PRESERVATION_RATE;
        z.state.civ_fields.status *= constants::FIELD_PRESERVATION_RATE;
        z.state.civ_fields.belonging *= constants::FIELD_PRESERVATION_RATE;
```

thay bằng một dòng chú thích:

```rust
        // Không decay Φ: nó là đại lượng phái sinh, được ℒ tính lại từ đầu mỗi tick
        // (xem systems/local_update.rs "Civilization Field Genesis"). Nhân hệ số bảo tồn
        // ở đây từng làm giá trị xuất ra API thấp hơn công thức ~60%.
```

Trong `engine/worldos-core/src/constants.rs`, cập nhật doc-comment của
`FIELD_PRESERVATION_RATE` để phản ánh việc nó không còn áp cho `Φ`:

```rust
/// Rate at which fields are preserved between ticks if not reinforced (§Level-9).
/// KHÔNG áp cho civ_fields — Φ là đại lượng phái sinh, tính lại mỗi tick.
pub const FIELD_PRESERVATION_RATE: Fix = 0.4;
```

Nếu sau khi xoá, `constants` không còn được dùng trong `diffusion.rs` thì giữ nguyên
import (các hằng flow vẫn dùng) — kiểm tra bằng cảnh báo của compiler.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core diffusion:: 2>&1 | tail -20
DC exec engine cargo test -p worldos-core 2>&1 | tail -20
```

Expected: 3 test mới PASS. `golden_master::test_golden_master_hash_is_pinned` **FAIL** —
đúng như mong đợi, vì động lực học vừa đổi.

Lấy hash mới từ thông báo lỗi và cập nhật `EXPECTED_HASH` trong
`engine/worldos-core/tests/golden_master.rs`, rồi chạy lại:

```bash
DC exec engine cargo test -p worldos-core --test golden_master 2>&1 | tail -10
```

Expected: `ok. 3 passed`

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/systems/diffusion.rs engine/worldos-core/src/constants.rs engine/worldos-core/tests/golden_master.rs
git commit -m "fix(engine): make civ_fields a pure derived quantity

Removes the FIELD_PRESERVATION_RATE decay applied to Φ in the diffusion
phase. Φ is recomputed from scratch every tick by local_update, so the
extra 0.4 multiplier made every value exported to the API ~60% lower than
the documented formula with no defined meaning.

Golden master rebaselined: civ_fields values are now ~2.5x higher, which
propagates into global_fields and the SCI-adjacent aggregates."
```

---

## Task 2: Attractor dùng khoảng cách đồ thị

**Files:**
- Create: `engine/worldos-core/src/graph_distance.rs`
- Modify: `engine/worldos-core/src/lib.rs`
- Modify: `engine/worldos-core/src/universe_social.rs:104-117`
- Modify: `engine/worldos-core/tests/golden_master.rs` (re-baseline)

**Interfaces:**
- Consumes: `UniverseState.zones` (`Vec<ZoneStateSerial>` với `neighbors: Vec<u32>`)
- Produces:
  - `pub struct ZoneDistanceMap { … }`
  - `pub fn ZoneDistanceMap::build(zones: &[ZoneStateSerial]) -> ZoneDistanceMap`
  - `pub fn ZoneDistanceMap::hops(&self, from_zone_id: u32, to_zone_id: u32) -> Option<u32>`
    — `None` nghĩa là không tới được

Hiện `apply_attractor_fields` tính `distance = |zone.id − attractor.zone_id| + 1`. Đó là
khoảng cách trên trục đánh số ID, không liên quan tới đồ thị láng giềng dùng cho khuếch
tán. Task này thay bằng BFS thật.

- [ ] **Step 1: Viết test thất bại**

Tạo `engine/worldos-core/src/graph_distance.rs` với **chỉ** phần test:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ZoneState, ZoneStateSerial};

    fn line_of(n: u32) -> Vec<ZoneStateSerial> {
        (0..n)
            .map(|i| {
                let mut neighbors = Vec::new();
                if i > 0 { neighbors.push(i - 1); }
                if i + 1 < n { neighbors.push(i + 1); }
                ZoneStateSerial { id: i, state: ZoneState::new(100.0), neighbors }
            })
            .collect()
    }

    #[test]
    fn test_hops_along_a_line() {
        let map = ZoneDistanceMap::build(&line_of(5));
        assert_eq!(map.hops(0, 0), Some(0));
        assert_eq!(map.hops(0, 1), Some(1));
        assert_eq!(map.hops(0, 4), Some(4));
        assert_eq!(map.hops(4, 0), Some(4), "khoảng cách phải đối xứng");
    }

    /// Điểm mấu chốt: ID xa nhau nhưng kề nhau trên đồ thị thì khoảng cách phải là 1.
    /// Công thức cũ |id_i − id_j| sẽ cho 99.
    #[test]
    fn test_far_ids_that_are_graph_neighbours_are_one_hop() {
        let zones = vec![
            ZoneStateSerial { id: 0, state: ZoneState::new(100.0), neighbors: vec![100] },
            ZoneStateSerial { id: 100, state: ZoneState::new(100.0), neighbors: vec![0] },
        ];
        let map = ZoneDistanceMap::build(&zones);
        assert_eq!(map.hops(0, 100), Some(1));
    }

    #[test]
    fn test_disconnected_component_returns_none() {
        let zones = vec![
            ZoneStateSerial { id: 0, state: ZoneState::new(100.0), neighbors: vec![1] },
            ZoneStateSerial { id: 1, state: ZoneState::new(100.0), neighbors: vec![0] },
            ZoneStateSerial { id: 9, state: ZoneState::new(100.0), neighbors: vec![] },
        ];
        let map = ZoneDistanceMap::build(&zones);
        assert_eq!(map.hops(0, 9), None);
    }

    #[test]
    fn test_unknown_zone_returns_none() {
        let map = ZoneDistanceMap::build(&line_of(3));
        assert_eq!(map.hops(0, 77), None);
        assert_eq!(map.hops(77, 0), None);
    }
}
```

Thêm vào `engine/worldos-core/src/lib.rs`:

```rust
pub mod graph_distance;
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core graph_distance 2>&1 | tail -20
```

Expected: FAIL biên dịch — `cannot find type ZoneDistanceMap in this scope`

- [ ] **Step 3: Viết implementation tối thiểu**

Chèn vào **đầu** `engine/worldos-core/src/graph_distance.rs`:

```rust
//! Khoảng cách BFS giữa các zone trên đồ thị láng giềng.
//!
//! Trước đây `apply_attractor_fields` dùng `|zone_id_i − zone_id_j|` làm "khoảng cách",
//! tức là đo trên trục đánh số ID chứ không phải trên đồ thị mà khuếch tán đang dùng.
//! Hai hình học mâu thuẫn cùng tồn tại. Module này cung cấp hình học duy nhất, đúng.

use std::collections::{HashMap, VecDeque};

use crate::types::ZoneStateSerial;

/// Ma trận khoảng cách hop giữa mọi cặp zone. Dựng lại khi topology đổi.
#[derive(Debug, Clone, Default)]
pub struct ZoneDistanceMap {
    /// zone_id -> chỉ số hàng
    index: HashMap<u32, usize>,
    /// Ma trận phẳng n×n; `u32::MAX` = không tới được.
    dist: Vec<u32>,
    n: usize,
}

impl ZoneDistanceMap {
    /// BFS đa nguồn: một lượt BFS cho mỗi zone. `O(V·(V+E))`.
    /// Với vài trăm zone (quy mô hiện tại) chi phí không đáng kể; nếu số zone vượt
    /// vài nghìn, chuyển sang tính theo yêu cầu và cache theo attractor.
    pub fn build(zones: &[ZoneStateSerial]) -> Self {
        let n = zones.len();
        let mut index = HashMap::with_capacity(n);
        for (i, z) in zones.iter().enumerate() {
            index.insert(z.id, i);
        }

        let mut dist = vec![u32::MAX; n * n];

        for (src_idx, _) in zones.iter().enumerate() {
            dist[src_idx * n + src_idx] = 0;
            let mut queue = VecDeque::new();
            queue.push_back(src_idx);

            while let Some(cur) = queue.pop_front() {
                let cur_d = dist[src_idx * n + cur];
                for &nb_id in &zones[cur].neighbors {
                    if let Some(&nb_idx) = index.get(&nb_id) {
                        if dist[src_idx * n + nb_idx] == u32::MAX {
                            dist[src_idx * n + nb_idx] = cur_d + 1;
                            queue.push_back(nb_idx);
                        }
                    }
                }
            }
        }

        Self { index, dist, n }
    }

    /// Số hop ngắn nhất giữa hai zone. `None` khi một trong hai không tồn tại
    /// hoặc chúng thuộc hai thành phần liên thông khác nhau.
    pub fn hops(&self, from_zone_id: u32, to_zone_id: u32) -> Option<u32> {
        let a = *self.index.get(&from_zone_id)?;
        let b = *self.index.get(&to_zone_id)?;
        let d = self.dist[a * self.n + b];
        if d == u32::MAX {
            None
        } else {
            Some(d)
        }
    }
}
```

Sửa `engine/worldos-core/src/universe_social.rs` — thay thân `apply_attractor_fields`
(dòng 104-117):

```rust
    /// Level-8: Civilization Attractor Field — attractors pull zone civ_fields
    /// by distance decay measured on the zone graph (BFS hops).
    pub fn apply_attractor_fields(&mut self) {
        if self.attractors.is_empty() {
            return;
        }
        let dist_map = crate::graph_distance::ZoneDistanceMap::build(&self.zones);

        for attractor in &self.attractors {
            for zone in &mut self.zones {
                // Zone không tới được attractor thì không chịu ảnh hưởng.
                let hops = match dist_map.hops(zone.id, attractor.zone_id) {
                    Some(h) => h,
                    None => continue,
                };
                // Bán kính là ngưỡng cứng: ngoài tầm thì bỏ qua.
                if (hops as f64) > attractor.radius {
                    continue;
                }
                let distance = hops as f64 + 1.0;
                let influence = (attractor.radius / distance).powf(attractor.decay);

                zone.state.civ_fields.power += attractor.power * influence * 0.02;
                zone.state.civ_fields.wealth += attractor.wealth * influence * 0.02;
                zone.state.civ_fields.knowledge += attractor.knowledge * influence * 0.02;
                zone.state.civ_fields.meaning += attractor.meaning * influence * 0.02;
                zone.state.civ_fields.survival += attractor.survival * influence * 0.02;
                zone.state.civ_fields.clamp_mut();
            }
        }
    }
```

- [ ] **Step 4: Chạy test để xác nhận pass**

Thêm test tích hợp vào `#[cfg(test)] mod tests` cuối `universe_social.rs`:

```rust
    /// Zone kề attractor trên đồ thị phải chịu ảnh hưởng mạnh hơn zone xa,
    /// bất kể chênh lệch ID.
    #[test]
    fn test_attractor_uses_graph_distance_not_id_distance() {
        use crate::types::{CivilizationAttractor, ZoneState, ZoneStateSerial};
        let mut state = UniverseState::new(1);
        // ID cố tình đặt lệch: zone 50 kề attractor (zone 0), zone 1 thì ở xa 2 hop.
        state.zones.push(ZoneStateSerial { id: 0,  state: ZoneState::new(100.0), neighbors: vec![50] });
        state.zones.push(ZoneStateSerial { id: 50, state: ZoneState::new(100.0), neighbors: vec![0, 1] });
        state.zones.push(ZoneStateSerial { id: 1,  state: ZoneState::new(100.0), neighbors: vec![50] });
        state.attractors.push(CivilizationAttractor {
            id: 1, zone_id: 0, power: 1.0, wealth: 0.0, knowledge: 0.0,
            meaning: 0.0, survival: 0.0, radius: 4.0, decay: 1.0,
        });

        state.apply_attractor_fields();

        let p50 = state.zones[1].state.civ_fields.power; // 1 hop
        let p1 = state.zones[2].state.civ_fields.power;  // 2 hop
        assert!(
            p50 > p1,
            "zone 50 (1 hop) phải chịu ảnh hưởng mạnh hơn zone 1 (2 hop): {} vs {}",
            p50, p1
        );
    }
```

```bash
DC exec engine cargo test -p worldos-core graph_distance 2>&1 | tail -10
DC exec engine cargo test -p worldos-core universe_social 2>&1 | tail -10
DC exec engine cargo test -p worldos-core 2>&1 | tail -20
```

Expected: 4 test `graph_distance` + 1 test tích hợp PASS. Golden master FAIL → lấy hash
mới, cập nhật `EXPECTED_HASH`, chạy lại tới khi xanh.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/graph_distance.rs engine/worldos-core/src/lib.rs engine/worldos-core/src/universe_social.rs engine/worldos-core/tests/golden_master.rs
git commit -m "fix(engine): measure attractor influence on the zone graph

apply_attractor_fields used |zone_id_i - zone_id_j| as distance, which is
the numbering axis rather than the neighbour graph that diffusion uses.
Replaces it with BFS hops and treats radius as a hard cutoff.

Golden master rebaselined: attractor reach now follows topology."
```

---

## Task 3: Nối lại lây lan niềm tin ở độ phức tạp `O(|E|)`

**Files:**
- Modify: `engine/worldos-grpc/src/belief.rs:110-200`
- Modify: `engine/worldos-grpc/src/engine.rs:364-380` (`compute_belief_outputs`), `:641-643` (call site)
- Modify: `engine/worldos-core/tests/golden_master.rs` (không đổi — belief nằm ở tầng actor, ngoài golden master)

**Interfaces:**
- Consumes: `crate::worldos::simulation::SocialEdge` (`source_id`, `target_id`, `weight`)
- Produces:
  - `BeliefEngine::update_all(&self, trait_matrix: &[f32], current_alignments: &[f32], actor_count: usize, social_graph: &[SocialEdge], config: &ContagionConfig) -> Vec<f32>`
    — thay cho cặp `update_alignments` / `update_alignments_with_contagion` cũ
  - `compute_belief_outputs` bị **xoá** (logic gộp vào `update_all`, gọi một lần cho cả batch)

Hiện `compute_belief_outputs` gọi `update_alignments(..., actor_count = 1)`, mà
`compute_contagion_deltas` return sớm khi `actor_count ≤ 1` → toàn bộ lây lan là mã chết.
Nó còn có một lời gọi `update_alignments(&[], &[], 0)` bị vứt bỏ ngay. Ngoài ra thuật toán
cũ là `O(A²)` — không chạy được ở quy mô 10⁶ actor như thiết kế tuyên bố.

- [ ] **Step 1: Viết test thất bại**

Thêm vào cuối `engine/worldos-grpc/src/belief.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldos::simulation::{BeliefDefinition, SocialEdge};

    fn one_belief() -> Vec<BeliefDefinition> {
        vec![BeliefDefinition {
            trait_weights: vec![0.0; TRAIT_COUNT],
            ..Default::default()
        }]
    }

    fn edge(a: u32, b: u32, w: f32) -> SocialEdge {
        SocialEdge { source_id: a, target_id: b, weight: w, ..Default::default() }
    }

    /// Lây lan phải thực sự xảy ra: actor có alignment thấp, nối với actor
    /// alignment cao, phải được kéo lên.
    #[test]
    fn test_contagion_pulls_toward_connected_peer() {
        let engine = BeliefEngine::new(one_belief());
        let traits = vec![0.5f32; 2 * TRAIT_COUNT];
        let alignments = vec![0.0f32, 1.0f32]; // actor 0 thấp, actor 1 cao
        let graph = vec![edge(0, 1, 1.0), edge(1, 0, 1.0)];

        let out = engine.update_all(&traits, &alignments, 2, &graph, &ContagionConfig::default());

        assert!(out[0] > 0.0, "actor 0 phải bị kéo lên, nhận {}", out[0]);
        assert!(out[1] < 1.0, "actor 1 phải bị kéo xuống, nhận {}", out[1]);
    }

    /// Actor không có cạnh xã hội thì chỉ chịu psychological fit, không chịu lây lan.
    #[test]
    fn test_isolated_actor_gets_no_contagion() {
        let engine = BeliefEngine::new(one_belief());
        let traits = vec![0.5f32; 2 * TRAIT_COUNT];
        let alignments = vec![0.2f32, 0.9f32];
        let graph: Vec<SocialEdge> = vec![]; // không cạnh nào

        let out = engine.update_all(&traits, &alignments, 2, &graph, &ContagionConfig::default());

        // trait_weights toàn 0 → fit_delta = 0 → alignment không đổi
        assert!((out[0] - 0.2).abs() < 1e-6, "actor cô lập không được đổi: {}", out[0]);
    }

    /// Ngưỡng tương đồng phải có tác dụng: peer quá khác thì không lây.
    #[test]
    fn test_similarity_threshold_blocks_dissimilar_peers() {
        let engine = BeliefEngine::new(one_belief());
        let mut traits = vec![0.0f32; 2 * TRAIT_COUNT];
        // actor 0 dồn hết vào chiều 0; actor 1 dồn hết vào chiều 1 → cosine = 0
        traits[0] = 1.0;
        traits[TRAIT_COUNT + 1] = 1.0;
        let alignments = vec![0.0f32, 1.0f32];
        let graph = vec![edge(0, 1, 1.0)];
        let config = ContagionConfig { influence_strength: 0.5, similarity_threshold: 0.5 };

        let out = engine.update_all(&traits, &alignments, 2, &graph, &config);

        assert!((out[0] - 0.0).abs() < 1e-6, "peer không tương đồng vẫn lây: {}", out[0]);
    }

    /// Kết quả bị chặn trong [0, 1].
    #[test]
    fn test_alignments_stay_bounded() {
        let engine = BeliefEngine::new(one_belief());
        let traits = vec![0.9f32; 3 * TRAIT_COUNT];
        let alignments = vec![1.0f32, 1.0f32, 1.0f32];
        let graph = vec![edge(0, 1, 5.0), edge(1, 2, 5.0), edge(2, 0, 5.0)];

        let out = engine.update_all(&traits, &alignments, 3, &graph, &ContagionConfig::default());

        for (i, v) in out.iter().enumerate() {
            assert!((0.0..=1.0).contains(v), "actor {}: {} ngoài [0,1]", i, v);
        }
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-grpc belief:: 2>&1 | tail -20
```

Expected: FAIL biên dịch — `no method named update_all found for struct BeliefEngine`

- [ ] **Step 3: Viết implementation tối thiểu**

Trong `engine/worldos-grpc/src/belief.rs`, **xoá** ba phương thức
`update_alignments`, `update_alignments_with_contagion`, `compute_contagion_deltas`,
`compute_pairwise_similarities` và thay bằng:

```rust
    /// Cập nhật alignment cho toàn bộ batch actor.
    ///
    /// Hai thành phần:
    /// 1. **Psychological fit** — trait của actor khớp trọng số của niềm tin tới đâu.
    /// 2. **Social contagion** — kéo về trung bình có trọng số của các peer **kề trên
    ///    đồ thị xã hội**. Bản cũ so mọi cặp actor (`O(A²)`, không chạy nổi ở 10⁶ actor)
    ///    và trên thực tế bị vô hiệu vì luôn được gọi với `actor_count = 1`.
    pub fn update_all(
        &self,
        trait_matrix: &[f32],
        current_alignments: &[f32],
        actor_count: usize,
        social_graph: &[crate::worldos::simulation::SocialEdge],
        config: &ContagionConfig,
    ) -> Vec<f32> {
        let belief_count = self.definitions.len();
        if belief_count == 0 || actor_count == 0 {
            return vec![];
        }
        debug_assert_eq!(
            trait_matrix.len(),
            actor_count * TRAIT_COUNT,
            "trait_matrix phải dài actor_count * {}; nhận len={} với actor_count={}",
            TRAIT_COUNT, trait_matrix.len(), actor_count,
        );

        // ── 1. Gom peer theo cạnh: O(|E|) ────────────────────────────────
        // peer_sum[i][j] = Σ sim(i,p) * alignment[p][j] ; peer_w[i] = Σ sim(i,p)
        let mut peer_sum = vec![0.0f32; actor_count * belief_count];
        let mut peer_w = vec![0.0f32; actor_count];

        for e in social_graph {
            let (a, b) = (e.source_id as usize, e.target_id as usize);
            if a >= actor_count || b >= actor_count || a == b {
                continue;
            }
            let sim = cosine_similarity(trait_matrix, a, b);
            if sim < config.similarity_threshold {
                continue;
            }
            let w = sim * e.weight.max(0.0);
            if w <= 0.0 {
                continue;
            }
            for j in 0..belief_count {
                peer_sum[a * belief_count + j] += w * current_alignments[b * belief_count + j];
                peer_sum[b * belief_count + j] += w * current_alignments[a * belief_count + j];
            }
            peer_w[a] += w;
            peer_w[b] += w;
        }

        // ── 2. Áp fit + contagion ────────────────────────────────────────
        let mut out = vec![0.0f32; actor_count * belief_count];
        for i in 0..actor_count {
            let actor_traits = &trait_matrix[i * TRAIT_COUNT..(i + 1) * TRAIT_COUNT];
            for (j, belief) in self.definitions.iter().enumerate() {
                let idx = i * belief_count + j;
                let current = current_alignments[idx];

                let mut fit = 0.0f32;
                for k in 0..TRAIT_COUNT {
                    let weight = belief.trait_weights.get(k).copied().unwrap_or(0.0);
                    let tv = actor_traits.get(k).copied().unwrap_or(0.5);
                    fit += weight * (tv - 0.5);
                }
                let fit_delta = (fit * 0.01).clamp(-0.05, 0.05);

                let contagion = if peer_w[i] > 0.0 && config.influence_strength > 0.0 {
                    let peer_avg = peer_sum[idx] / peer_w[i];
                    ((peer_avg - current) * config.influence_strength).clamp(-0.05, 0.05)
                } else {
                    0.0
                };

                out[idx] = (current + fit_delta + contagion).clamp(0.0, 1.0);
            }
        }

        out
    }
}

/// Cosine similarity giữa trait vector của hai actor, cắt về `[0, 1]`.
fn cosine_similarity(trait_matrix: &[f32], a: usize, b: usize) -> f32 {
    let ta = &trait_matrix[a * TRAIT_COUNT..(a + 1) * TRAIT_COUNT];
    let tb = &trait_matrix[b * TRAIT_COUNT..(b + 1) * TRAIT_COUNT];
    let mut dot = 0.0f32;
    let mut na = 0.0f32;
    let mut nb = 0.0f32;
    for k in 0..TRAIT_COUNT {
        let (x, y) = (ta[k], tb[k]);
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    let denom = (na.sqrt() * nb.sqrt()).max(1e-6);
    (dot / denom).clamp(0.0, 1.0)
}
```

Lưu ý dấu `}` đóng `impl BeliefEngine` phải nằm **trước** `fn cosine_similarity` (hàm tự do).

Trong `engine/worldos-grpc/src/engine.rs`:

**a.** Xoá toàn bộ hàm `compute_belief_outputs` (dòng 364-380).

**b.** Trong `run_process_actors_soa`, tính alignment **một lần cho cả batch** trước
vòng `into_par_iter` (đặt cạnh lời gọi `tech_engine.process_step`):

```rust
    let new_belief_alignments = belief_engine.update_all(
        &traits_matrix,
        &belief_alignments,
        count,
        &social_graph,
        &crate::belief::ContagionConfig::default(),
    );
    let belief_count = if count > 0 { new_belief_alignments.len() / count } else { 0 };
```

**c.** Thay lời gọi cũ trong vòng lặp (dòng ~641):

```rust
            let actor_new_beliefs = if belief_count > 0 {
                new_belief_alignments[i * belief_count..(i + 1) * belief_count].to_vec()
            } else {
                Vec::new()
            };
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-grpc belief:: 2>&1 | tail -20
DC exec engine cargo test 2>&1 | tail -20
```

Expected: 4 test belief PASS; test P0 `test_actor_processing_is_reproducible` vẫn PASS.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-grpc/src/belief.rs engine/worldos-grpc/src/engine.rs
git commit -m "fix(engine): wire belief contagion on the social graph in O(|E|)

compute_belief_outputs called update_alignments with actor_count=1, and
compute_contagion_deltas returns early at actor_count<=1, so the entire
contagion model was dead code. It was also all-pairs O(A^2), unusable at
the documented 1M-actor scale.

Replaces both with update_all(), which accumulates peer influence along
social edges once per batch. Also removes the discarded
update_alignments(&[], &[], 0) call."
```

---

## Task 4: Xoá mã chết và hằng chết

**Files:**
- Modify: `engine/worldos-core/src/universe_meta.rs:148`
- Modify: `engine/worldos-core/src/agent.rs:72-93` (xoá `calculate_utility` + test của nó)
- Modify: `engine/worldos-core/tests/golden_master.rs` (re-baseline — ngưỡng meta-cycle đổi)

**Interfaces:**
- Consumes: `constants::META_CYCLE_SCI_THRESHOLD`
- Produces: `Agent::calculate_utility` bị **xoá** — không còn API này

Hai vấn đề:
- `check_meta_cycle` hard-code `0.3` trong khi `META_CYCLE_SCI_THRESHOLD = 0.2` được khai
  báo mà không dùng. Quyết định: **dùng hằng số**, tức ngưỡng thực đổi từ 0.3 → 0.2.
  Đây là thay đổi hành vi có chủ đích, làm meta-cycle hiếm hơn.
- `Agent::calculate_utility` (dot product 17 chiều) không được dùng để chọn hành động —
  FSM quyết định. Hai hệ quyết định song song. Quyết định: **xoá**, vì FSM là đường chạy thật.

- [ ] **Step 1: Viết test thất bại**

Thêm vào `#[cfg(test)] mod tests` cuối `engine/worldos-core/src/universe_meta.rs`:

```rust
    /// Ngưỡng meta-cycle phải đọc từ hằng số, không hard-code.
    #[test]
    fn test_meta_cycle_uses_declared_threshold() {
        use crate::constants::META_CYCLE_SCI_THRESHOLD;

        let mut just_above = UniverseState::with_one_zone(1, 100.0);
        just_above.sci = META_CYCLE_SCI_THRESHOLD + 0.01;
        assert!(!just_above.check_meta_cycle(), "trên ngưỡng không được kích hoạt");

        let mut just_below = UniverseState::with_one_zone(1, 100.0);
        just_below.sci = META_CYCLE_SCI_THRESHOLD - 0.01;
        assert!(just_below.check_meta_cycle(), "dưới ngưỡng phải kích hoạt");
    }

    /// Chốt: SCI = 0.25 nằm giữa ngưỡng cũ (0.3) và mới (0.2) → KHÔNG được kích hoạt.
    #[test]
    fn test_sci_between_old_and_new_threshold_does_not_fire() {
        let mut state = UniverseState::with_one_zone(1, 100.0);
        state.sci = 0.25;
        assert!(!state.check_meta_cycle(), "vẫn đang dùng ngưỡng cũ 0.3");
    }
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core universe_meta::tests::test_meta_cycle 2>&1 | tail -20
DC exec engine cargo test -p worldos-core universe_meta::tests::test_sci_between 2>&1 | tail -20
```

Expected: `test_sci_between_old_and_new_threshold_does_not_fire` FAIL — hiện `0.25 < 0.3`
nên vẫn kích hoạt.

- [ ] **Step 3: Viết implementation tối thiểu**

**a.** `engine/worldos-core/src/universe_meta.rs` — sửa dòng 148:

```rust
    /// Check for Meta-Cycle trigger (§4.3): Major collapse when SCI is too low.
    pub fn check_meta_cycle(&mut self) -> bool {
        if self.sci < crate::constants::META_CYCLE_SCI_THRESHOLD {
```

(phần thân còn lại giữ nguyên)

**b.** `engine/worldos-core/src/agent.rs` — xoá phương thức `calculate_utility` (dòng
72-85) và test `test_trait_vector_utility` (dòng 99-111). Giữ nguyên `push_memory` và
`Agent::new`.

Sau khi xoá, `#[cfg(test)] mod tests` trong `agent.rs` sẽ rỗng — xoá luôn cả khối đó.

**c.** Kiểm tra không còn chỗ nào gọi:

```bash
grep -rn "calculate_utility" engine/ backend/ --include='*.rs' --include='*.php'
```

Expected: không có kết quả. Nếu có, chỗ đó phải chuyển sang dùng FSM trước khi xoá.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core 2>&1 | tail -20
DC exec engine cargo build 2>&1 | tail -10
```

Expected: 2 test mới PASS; build không có cảnh báo `dead_code` mới. Golden master FAIL →
cập nhật `EXPECTED_HASH` (ngưỡng meta-cycle đổi làm quỹ đạo đổi), chạy lại tới khi xanh.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/universe_meta.rs engine/worldos-core/src/agent.rs engine/worldos-core/tests/golden_master.rs
git commit -m "refactor(engine): use declared meta-cycle threshold, drop unused utility fn

check_meta_cycle hard-coded 0.3 while META_CYCLE_SCI_THRESHOLD=0.2 sat
unused. Now reads the constant, so meta-cycles fire less often.

Agent::calculate_utility (17D dot product) never selected an action — the
behaviour FSM does — so two decision systems ran in parallel. Removed.

Golden master rebaselined: meta-cycle threshold moved 0.3 -> 0.2."
```

---

## Task 5: Bỏ khuếch tán chồng ở Laravel

**Files:**
- Modify: `backend/app/Modules/Simulation/Core/Runtime/Stages/MetaCosmicStage.php:66` và chỗ gọi `$this->fieldDiffusionEngine`
- Test: `backend/tests/Unit/Simulation/NoDoubleFieldDiffusionTest.php`

**Interfaces:**
- Consumes: `App\Modules\Intelligence\Services\FieldDiffusionEngine`
- Produces: `MetaCosmicStage` không còn phụ thuộc `FieldDiffusionEngine`

Kernel Rust đã khuếch tán `civ_fields` trong pha `𝒟` (xem `systems/diffusion.rs`). Laravel
`FieldDiffusionEngine` chạy khuếch tán **lần thứ hai** trên cùng dữ liệu ở `MetaCosmicStage`.
Hệ số khuếch tán hiệu dụng vì thế không xác định — và sau Task 1, khi `Φ` không còn bị
decay, khuếch tán chồng sẽ đồng nhất hoá nhanh gấp đôi mong muốn.

- [ ] **Step 1: Viết test thất bại**

Tạo `backend/tests/Unit/Simulation/NoDoubleFieldDiffusionTest.php`:

```php
<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\Simulation\Core\Runtime\Stages\MetaCosmicStage;
use ReflectionClass;
use Tests\TestCase;

final class NoDoubleFieldDiffusionTest extends TestCase
{
    /**
     * civ_fields đã được khuếch tán trong kernel Rust (systems/diffusion.rs).
     * Laravel không được khuếch tán lần hai — xem
     * docs/superpowers/plans/2026-08-04-worldos-math-p3-semantics.md Task 5.
     */
    public function test_meta_cosmic_stage_does_not_depend_on_field_diffusion_engine(): void
    {
        $constructor = (new ReflectionClass(MetaCosmicStage::class))->getConstructor();
        $this->assertNotNull($constructor);

        $types = [];
        foreach ($constructor->getParameters() as $param) {
            $type = $param->getType();
            if ($type instanceof \ReflectionNamedType) {
                $types[] = $type->getName();
            }
        }

        $this->assertNotContains(
            \App\Modules\Intelligence\Services\FieldDiffusionEngine::class,
            $types,
            'MetaCosmicStage vẫn khuếch tán civ_fields lần thứ hai sau kernel Rust',
        );
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec backend php artisan test --filter=NoDoubleFieldDiffusionTest 2>&1 | tail -20
```

Expected: FAIL — `MetaCosmicStage vẫn khuếch tán civ_fields lần thứ hai sau kernel Rust`

- [ ] **Step 3: Viết implementation tối thiểu**

Trong `backend/app/Modules/Simulation/Core/Runtime/Stages/MetaCosmicStage.php`:

1. Xoá tham số constructor `protected \App\Modules\Intelligence\Services\FieldDiffusionEngine $fieldDiffusionEngine,` (dòng 66)
2. Tìm mọi lời gọi `$this->fieldDiffusionEngine->...` trong file và xoá, thay bằng chú thích:

```php
        // civ_fields được khuếch tán trong kernel Rust (engine/worldos-core/src/systems/diffusion.rs).
        // Khuếch tán lần hai ở đây làm hệ số hiệu dụng không xác định — đã gỡ ở P3 Task 5.
```

Tìm chính xác bằng:

```bash
grep -n "fieldDiffusionEngine" backend/app/Modules/Simulation/Core/Runtime/Stages/MetaCosmicStage.php
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec backend php artisan test --filter=NoDoubleFieldDiffusionTest 2>&1 | tail -10
DC exec backend php artisan test 2>&1 | tail -20
DC exec backend vendor/bin/pint --test 2>&1 | tail -5
```

Expected: test mới PASS; suite đầy đủ không hồi quy; pint sạch.

- [ ] **Step 5: Commit**

```bash
git add backend/app/Modules/Simulation/Core/Runtime/Stages/MetaCosmicStage.php backend/tests/Unit/Simulation/NoDoubleFieldDiffusionTest.php
git commit -m "fix(backend): stop diffusing civ_fields a second time after the kernel

The Rust kernel already runs graph diffusion on civ_fields in its diffusion
phase; MetaCosmicStage ran Laravel's FieldDiffusionEngine over the same data
afterwards, leaving the effective coefficient undefined. With the Φ decay
removed in P3 Task 1 this would homogenise zones twice as fast as intended."
```

---

## Task 6: `schema_version` cho snapshot

**Files:**
- Create: `backend/database/migrations/2026_08_04_120000_add_schema_version_to_universe_snapshots.php`
- Modify: `backend/app/Modules/Simulation/Models/UniverseSnapshot.php`
- Modify: `backend/app/Modules/Simulation/Core/Supervisor/SnapshotManager.php:41-75`
- Test: `backend/tests/Feature/Simulation/SnapshotSchemaVersionTest.php`

**Interfaces:**
- Consumes: bảng `universe_snapshots`
- Produces:
  - cột `universe_snapshots.schema_version` (`unsignedSmallInteger`, mặc định 1)
  - hằng `SnapshotManager::SCHEMA_VERSION = 2`
  - trường `schema_version` trong JSON của snapshot resource

Snapshot sinh trước P3 mang ngữ nghĩa `civ_fields` cũ (thấp hơn ~60%). Không backfill
(xem roadmap §2.4) — thay vào đó đánh dấu version để FE cảnh báo khi biểu đồ bắc qua ranh giới.

- [ ] **Step 1: Viết test thất bại**

Tạo `backend/tests/Feature/Simulation/SnapshotSchemaVersionTest.php`:

```php
<?php

declare(strict_types=1);

namespace Tests\Feature\Simulation;

use App\Modules\Simulation\Core\Supervisor\SnapshotManager;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\Schema;
use Tests\TestCase;

final class SnapshotSchemaVersionTest extends TestCase
{
    use RefreshDatabase;

    public function test_column_exists_with_default_one(): void
    {
        $this->assertTrue(
            Schema::hasColumn('universe_snapshots', 'schema_version'),
            'thiếu cột schema_version',
        );
    }

    public function test_current_schema_version_is_two(): void
    {
        $this->assertSame(
            2,
            SnapshotManager::SCHEMA_VERSION,
            'P3 đổi ngữ nghĩa civ_fields nên version phải là 2',
        );
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec backend php artisan test --filter=SnapshotSchemaVersionTest 2>&1 | tail -20
```

Expected: FAIL — `thiếu cột schema_version` và `Undefined constant SCHEMA_VERSION`

- [ ] **Step 3: Viết implementation tối thiểu**

**a.** Tạo `backend/database/migrations/2026_08_04_120000_add_schema_version_to_universe_snapshots.php`:

```php
<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('universe_snapshots', function (Blueprint $table): void {
            // 1 = ngữ nghĩa trước P3 (civ_fields bị nhân 0.4, attractor theo ID)
            // 2 = ngữ nghĩa sau P3
            $table->unsignedSmallInteger('schema_version')->default(1)->after('tick');
            $table->index(['universe_id', 'schema_version']);
        });
    }

    public function down(): void
    {
        Schema::table('universe_snapshots', function (Blueprint $table): void {
            $table->dropIndex(['universe_id', 'schema_version']);
            $table->dropColumn('schema_version');
        });
    }
};
```

**b.** `backend/app/Modules/Simulation/Models/UniverseSnapshot.php` — thêm
`'schema_version'` vào mảng `$fillable` và `'schema_version' => 'integer'` vào `$casts`.

**c.** `backend/app/Modules/Simulation/Core/Supervisor/SnapshotManager.php` — thêm hằng
ngay sau khai báo class:

```php
final class SnapshotManager
{
    /**
     * Phiên bản ngữ nghĩa của state_vector/metrics.
     * 1 = trước P3 (civ_fields bị nhân FIELD_PRESERVATION_RATE, attractor đo theo ID zone)
     * 2 = sau P3 (civ_fields là đại lượng phái sinh thuần, attractor đo bằng BFS)
     */
    public const SCHEMA_VERSION = 2;
```

và trong `saveSnapshot`, thêm vào mảng truyền cho `$this->snapshots->save(...)`:

```php
            'schema_version' => self::SCHEMA_VERSION,
```

Đồng thời thêm vào `$metrics` để nó cũng xuất hiện trong snapshot ảo:

```php
        $metrics['schema_version'] = self::SCHEMA_VERSION;
```

**d.** Kiểm tra `makeVirtualSnapshot` cũng gắn `schema_version` — nếu nó dựng mảng
riêng, thêm khoá tương tự.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec backend php artisan migrate 2>&1 | tail -10
DC exec backend php artisan test --filter=SnapshotSchemaVersionTest 2>&1 | tail -10
DC exec backend php artisan test 2>&1 | tail -20
```

Expected: migration chạy sạch; 2 test PASS; suite đầy đủ không hồi quy.

- [ ] **Step 5: Commit**

```bash
git add backend/database/migrations backend/app/Modules/Simulation/Models/UniverseSnapshot.php backend/app/Modules/Simulation/Core/Supervisor/SnapshotManager.php backend/tests/Feature/Simulation/SnapshotSchemaVersionTest.php
git commit -m "feat(backend): tag snapshots with a semantic schema_version

P3 changes what civ_fields means, so snapshots written before and after are
not comparable. Rather than backfilling 10k+ JSON rows generated by a
non-reproducible RNG, existing rows keep version 1 and new ones get 2, so
the frontend can flag charts that span the boundary."
```

---

## Task 7: Cập nhật hợp đồng và hiển thị frontend

**Files:**
- Create: `frontend/src/shared/lib/schemaVersion.ts`
- Modify: `frontend/src/shared/types/api.ts:70-120` (`Snapshot`, `SnapshotDetail`, `BranchComparisonSide`)
- Modify: `frontend/src/features/chronicle/components/MetricsSparkline.tsx`
- Test: `frontend/src/shared/lib/__tests__/schemaVersion.test.ts`

**Interfaces:**
- Consumes: `Snapshot.schema_version` (từ Task 6)
- Produces:
  - `export const CURRENT_SCHEMA_VERSION = 2`
  - `export function spansSchemaBoundary(versions: number[]): boolean`
  - `export function schemaBoundaryMessage(versions: number[]): string | null`

- [ ] **Step 1: Viết test thất bại**

Tạo `frontend/src/shared/lib/__tests__/schemaVersion.test.ts`:

```typescript
import { describe, it, expect } from 'vitest';
import {
  CURRENT_SCHEMA_VERSION,
  spansSchemaBoundary,
  schemaBoundaryMessage,
} from '@/shared/lib/schemaVersion';

describe('schemaVersion', () => {
  it('phiên bản hiện tại là 2', () => {
    expect(CURRENT_SCHEMA_VERSION).toBe(2);
  });

  it('không báo ranh giới khi mọi snapshot cùng phiên bản', () => {
    expect(spansSchemaBoundary([2, 2, 2])).toBe(false);
    expect(spansSchemaBoundary([1, 1])).toBe(false);
  });

  it('báo ranh giới khi trộn hai phiên bản', () => {
    expect(spansSchemaBoundary([1, 1, 2, 2])).toBe(true);
  });

  it('mảng rỗng không phải ranh giới', () => {
    expect(spansSchemaBoundary([])).toBe(false);
  });

  it('sinh thông điệp khi bắc qua ranh giới', () => {
    expect(schemaBoundaryMessage([1, 2])).toContain('civ_fields');
    expect(schemaBoundaryMessage([2, 2])).toBeNull();
  });
});
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec frontend npm run test -- src/shared/lib/__tests__/schemaVersion.test.ts 2>&1 | tail -20
```

Expected: FAIL — `Cannot find module '@/shared/lib/schemaVersion'`

- [ ] **Step 3: Viết implementation tối thiểu**

**a.** Tạo `frontend/src/shared/lib/schemaVersion.ts`:

```typescript
/**
 * Phiên bản ngữ nghĩa của snapshot mô phỏng.
 *
 * 1 — trước P3: civ_fields bị nhân FIELD_PRESERVATION_RATE (0.4) nên thấp hơn công
 *     thức ~60%; attractor đo khoảng cách theo hiệu số ID zone.
 * 2 — sau P3: civ_fields là đại lượng phái sinh thuần; attractor đo bằng BFS trên đồ thị.
 *
 * Biểu đồ bắc qua ranh giới sẽ có một bậc nhảy không phải do động lực học.
 */
export const CURRENT_SCHEMA_VERSION = 2;

/** Dãy snapshot có trộn nhiều phiên bản ngữ nghĩa hay không. */
export function spansSchemaBoundary(versions: number[]): boolean {
  if (versions.length === 0) return false;
  const first = versions[0];
  return versions.some((v) => v !== first);
}

/** Thông điệp cảnh báo cho người xem, hoặc null nếu không cần cảnh báo. */
export function schemaBoundaryMessage(versions: number[]): string | null {
  if (!spansSchemaBoundary(versions)) return null;
  return (
    'Dải dữ liệu này bắc qua thay đổi ngữ nghĩa: civ_fields trước đây bị suy giảm ' +
    'khoảng 60%. Bậc nhảy trên biểu đồ không phản ánh biến động thật của mô phỏng.'
  );
}
```

**b.** `frontend/src/shared/types/api.ts` — thêm trường vào `Snapshot` (khoảng dòng 70-78):

```typescript
export interface Snapshot {
  id: number;
  universe_id: number;
  tick: number;
  /** Phiên bản ngữ nghĩa; xem @/shared/lib/schemaVersion */
  schema_version: number;
  label: string;
  created_at: string | null;
  summary: string;
  note: string;
  entropy: number;
  stability_index: number;
  metrics: Record<string, unknown>;
}
```

và vào `BranchComparisonSide` (khoảng dòng 112-120):

```typescript
interface BranchComparisonSide {
  id: number;
  name: string;
  status: string;
  forked_at_tick: number;
  current_tick: number;
  snapshot_id: number;
  tick: number;
  schema_version: number;
  entropy: number;
  stability_index: number;
  metrics: Record<string, unknown>;
}
```

**c.** `frontend/src/features/chronicle/components/MetricsSparkline.tsx` — hiển thị cảnh
báo khi dữ liệu bắc qua ranh giới. Thêm import:

```typescript
import { schemaBoundaryMessage } from '@/shared/lib/schemaVersion';
```

và trong thân component, trước phần render biểu đồ:

```tsx
  const boundaryWarning = schemaBoundaryMessage(
    points.map((p) => p.schema_version ?? 1),
  );
```

rồi chèn vào JSX ngay trên biểu đồ:

```tsx
      {boundaryWarning && (
        <p className="mb-2 text-xs text-amber-500" role="status">
          {boundaryWarning}
        </p>
      )}
```

(Đổi `points` thành tên biến dữ liệu thật của component — mở file để xác nhận.)

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec frontend npm run test -- src/shared/lib/__tests__/schemaVersion.test.ts 2>&1 | tail -15
DC exec frontend npm run check 2>&1 | tail -20
DC exec frontend npm run test 2>&1 | tail -20
```

Expected: 5 test mới PASS; `npm run check` (TypeScript + ESLint) sạch; toàn bộ suite FE
không hồi quy.

- [ ] **Step 5: Commit**

```bash
git add frontend/src/shared/lib/schemaVersion.ts frontend/src/shared/lib/__tests__/schemaVersion.test.ts frontend/src/shared/types/api.ts frontend/src/features/chronicle/components/MetricsSparkline.tsx
git commit -m "feat(frontend): surface snapshot schema version and boundary warning

Adds schema_version to the Snapshot contract and warns on charts whose data
spans the P3 semantic change, where civ_fields values jump ~2.5x for reasons
unrelated to simulation dynamics."
```

---

## Task 8: Sửa hai bất nhất trong EcologicalEngine (chuyển từ P0)

**Files:**
- Modify: `engine/worldos-core/src/ecological_engine.rs:15-68` (thân `update`)
- Modify: `engine/worldos-core/src/ecological_engine.rs` (gỡ 2 thuộc tính `#[ignore]`)
- Modify: `engine/worldos-core/tests/golden_master.rs` (re-baseline)

**Interfaces:**
- Consumes: `EcologicalEngine::instability_threshold`, `ZoneState`, `Biome`, `CascadePhase`
- Produces: không có API mới

**Xuất xứ:** P0 Task 0 làm bộ test của `worldos-core` biên dịch được lần đầu, và lộ ra
hai test **luôn fail**. Cả hai mã hoá đúng ý định thiết kế; chính production code sai.
Sửa chúng đổi động lực học nên bị hoãn khỏi P0 và cách ly bằng `#[ignore]` kèm lý do.

| Test bị `#[ignore]` | Bất nhất |
|---|---|
| `test_engine_threshold_prevents_early_shift` | `instability_threshold` là tham số cấu hình, nhưng chuyển Forest→Steppe hard-code `resource_stress > 0.8`, hoàn toàn bỏ qua nó. Đặt threshold = 0.99 vẫn không chặn được chuyển biome. |
| `test_desert_with_no_biomass_stays_desert` | Nhánh kích hoạt sụp đổ chỉ xét `resource_stress`, `entropy`, `material_stress` — không xét còn sinh khối hay không. Sa mạc `biomass = 0` vẫn phát sự kiện "Ecological Collapse Triggered!". |

- [ ] **Step 1: Xác nhận hai test đang bị cách ly và vẫn fail**

```bash
incus exec ipfactory -- bash -lc 'cd /work/engine && . /root/.cargo/env && cargo test -p worldos-core ecological -- --ignored 2>&1 | tail -20'
```

Expected: cả hai chạy và FAIL — `dead desert should not shift` và `left: Steppe, right: Forest`.
Đây là mốc: chúng phải chuyển sang PASS sau Step 3.

- [ ] **Step 2: Gỡ `#[ignore]` để chúng vào lại suite**

Xoá hai thuộc tính `#[ignore = "P3: ..."]` trên `test_engine_threshold_prevents_early_shift`
và `test_desert_with_no_biomass_stays_desert`. **Không** đổi thân test — chúng là đặc tả.

```bash
incus exec ipfactory -- bash -lc 'cd /work/engine && . /root/.cargo/env && cargo test -p worldos-core ecological 2>&1 | tail -20'
```

Expected: 2 test FAIL. Đây là bước "đỏ" của TDD.

- [ ] **Step 3: Sửa `EcologicalEngine::update`**

Trong `engine/worldos-core/src/ecological_engine.rs`, sửa hai chỗ.

**a.** Chuyển biome phải chịu sự chi phối của `instability_threshold`. Thay:

```rust
        if zone.biome == Biome::Forest && zone.eco_fields.resource_stress > 0.8 && zone.eco_fields.biomass < 0.3 {
```

bằng:

```rust
        // Ngưỡng chuyển biome phải bám vào tham số cấu hình của engine, không hard-code.
        // Trước đây `instability_threshold` chỉ chi phối nhánh sụp đổ, nên đặt nó lên
        // 0.99 vẫn không ngăn được Forest → Steppe.
        let shift_threshold = self.instability_threshold.min(0.8);
        if zone.biome == Biome::Forest
            && zone.eco_fields.resource_stress > shift_threshold
            && zone.eco_fields.biomass < 0.3
        {
```

và tương tự cho nhánh Steppe → Desert, thay `> 0.9` bằng:

```rust
        let desert_threshold = self.instability_threshold.max(0.9).min(0.9).max(shift_threshold);
        if zone.biome == Biome::Steppe && zone.eco_fields.resource_stress > desert_threshold {
```

Nếu biểu thức trên khó đọc, dùng dạng tường minh — điều kiện bắt buộc chỉ là:
`instability_threshold` cao hơn phải làm chuyển biome **khó xảy ra hơn**, và với
`instability_threshold = 0.7` (giá trị dùng trong `local_update.rs`) hành vi phải
giữ nguyên như trước để không làm vỡ các test sinh thái khác.

**b.** Không phát sự kiện sụp đổ cho vùng đã không còn sinh khối. Thay:

```rust
        if zone.eco_fields.resource_stress > self.instability_threshold && zone.cascade_phase != CascadePhase::Collapse {
```

bằng:

```rust
        // Vùng đã cạn sinh khối thì không còn gì để "sụp đổ" — phát sự kiện ở đây chỉ
        // tạo nhiễu cho tầng tường thuật.
        const MIN_BIOMASS_TO_COLLAPSE: f64 = 0.01;
        if zone.eco_fields.resource_stress > self.instability_threshold
            && zone.eco_fields.biomass > MIN_BIOMASS_TO_COLLAPSE
            && zone.cascade_phase != CascadePhase::Collapse
        {
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
incus exec ipfactory -- bash -lc 'cd /work/engine && . /root/.cargo/env && cargo test --workspace 2>&1 | tail -25'
```

Expected: **0 failed, 0 ignored**. Hai test vừa gỡ cách ly phải PASS, và mọi test sinh
thái cũ (`test_biome_shift`, `test_healthy_forest_stays_forest`) vẫn PASS.

Golden master FAIL → cập nhật `EXPECTED_HASH`, ghi lý do, chạy lại tới xanh.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/ecological_engine.rs engine/worldos-core/tests/golden_master.rs
git commit -m "fix(engine): honour instability_threshold and require biomass to collapse

Two tests quarantined during P0 encoded correct intent against wrong
behaviour: the Forest->Steppe transition hardcoded 0.8 and ignored the
engine's configurable instability_threshold entirely, and the collapse
trigger fired on an already-barren desert with zero biomass.

Golden master rebaselined: biome transitions and ecological collapse events
now occur under different conditions."
```

---

## Nghiệm thu P3

```bash
# Rust
DC exec engine cargo test 2>&1 | tail -20
DC exec engine cargo test -p worldos-core --test golden_master 2>&1 | tail -5

# Laravel
DC exec backend php artisan migrate 2>&1 | tail -5
DC exec backend php artisan test 2>&1 | tail -20
DC exec backend vendor/bin/pint --test 2>&1 | tail -5

# Frontend
DC exec frontend npm run check 2>&1 | tail -10
DC exec frontend npm run test 2>&1 | tail -20

# Không còn mã chết đã liệt kê
grep -rn "calculate_utility" engine/ backend/ --include='*.rs' --include='*.php' || echo "SACH: calculate_utility"
grep -rn "update_alignments" engine/ --include='*.rs' || echo "SACH: update_alignments"
grep -rn "fieldDiffusionEngine" backend/app/Modules/Simulation/Core/Runtime/Stages/ || echo "SACH: double diffusion"
```

**Điều kiện đạt:**

- [ ] Toàn bộ test Rust / PHP / TS xanh
- [ ] Golden master ổn định qua hai lần chạy tiến trình riêng biệt, `EXPECTED_HASH` đã
      cập nhật với lý do trong commit
- [ ] `npm run check` sạch — không còn lỗi kiểu sau khi đổi contract
- [ ] Ba lệnh grep cuối đều in `SACH`
- [ ] `.dev_status.md` đã cập nhật

**Kiểm chứng thủ công** — `civ_fields` xuất ra API phải khớp công thức:

```bash
DC exec backend php artisan worldos:simulation-batch 1 --ticks=50 --chunk=50
DC exec backend php artisan tinker --execute="
\$u = \App\Modules\World\Models\Universe::find(1);
\$z = \$u->state_vector['zones'][0]['state'];
\$x = \$z['structured_mass'] / (\$z['base_mass'] + 1e-6);
\$expected = max(0, min(1, \$x * 0.4 + (1 - \$z['entropy']) * 0.6));
echo 'survival thực tế: ' . \$z['civ_fields']['survival'] . PHP_EOL;
echo 'công thức cho:    ' . \$expected . PHP_EOL;
"
```

Hai giá trị phải khớp tới ~1e-6 với zone không có láng giềng, hoặc lệch trong biên độ
khuếch tán với zone có láng giềng.
