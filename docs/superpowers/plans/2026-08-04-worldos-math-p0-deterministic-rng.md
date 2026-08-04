# WorldOS P0 — Deterministic Counter-Based RNG Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Thay mọi nguồn giả ngẫu nhiên trong đường chạy mô phỏng bằng một RNG
counter-based có hash thật, để hai lần chạy cùng seed cho kết quả giống hệt nhau và các
"sự kiện hiếm" không còn xảy ra theo chu kỳ cố định.

**Architecture:** Thêm module `worldos-core/src/rng.rs` cung cấp `rng(seed, tick, entity,
stream)` dựa trên splitmix64. Vì không có trạng thái nội tại, nó an toàn khi gọi song song
bằng rayon — kết quả chỉ phụ thuộc bốn tham số, không phụ thuộc thứ tự thread. Mọi call
site cũ (`seed * 31 + id`, `rand::random`) chuyển sang dùng nó. `world_seed` được luồn từ
Laravel xuống tới cả đường chạy actor SoA vốn đang thiếu.

**Tech Stack:** Rust (workspace `engine/`), prost/tonic, PHP 8.3 + Laravel 13.

## Global Constraints

Kế thừa toàn bộ mục "Global Constraints" của `2026-08-04-worldos-math-roadmap.md`.
Nhắc lại những điều dễ vi phạm nhất trong plan này:

- **KHÔNG** chạy `cargo` trên host. Máy này **không có Docker**; môi trường thực thi là
  container Incus tên `ipfactory`, repo mount tại `/work`. Lệnh chuẩn:

  ```bash
  # Rust
  incus exec ipfactory -- bash -lc 'cd /work/engine && . /root/.cargo/env && cargo test --workspace'
  # PHP
  incus exec ipfactory -- bash -lc 'cd /work/backend && php artisan test'
  ```

  Mọi chỗ trong plan viết `DC exec engine cargo ...` đọc là lệnh Rust ở trên;
  `DC exec backend php ...` đọc là lệnh PHP ở trên. Toolchain trong container:
  Rust stable, protoc 3.21.12, PHP 8.3.6, Composer 2.10.2.
- Trait index luôn dùng hằng trong `engine/worldos-core/src/agent.rs`
- Test Rust đặt inline trong `#[cfg(test)] mod tests` cuối file
- PHP: `declare(strict_types=1)`, PSR-12
- Commit không có trailer `Claude-Session:`

**Bối cảnh vấn đề** (từ `WORLDOS_MATHEMATICAL_MODEL.md` §8, đã kiểm chứng số):

| Hiện trạng | Đo được |
|---|---|
| Trôi văn hoá `h₁(t)` | Dốc tuyến tính `+0.0031/tick`, chu kỳ 322.6 tick, **đồng pha mọi zone** |
| Phát hiện công nghệ | Đúng `t = 499, 999, 1499, …` — phương sai 0 |
| Black swan | Đúng mỗi **10 304 tick** trên mọi seed |
| Xúc xắc hazard | Dãy Weyl bước `+0.2331`, phân bố đều nhưng tự tương quan hoàn toàn |
| Tầng actor | `rand::random` không seed ở 3 chỗ → **không tái lập** |

---

## File Structure

**Tạo mới:**
- `engine/worldos-core/src/rng.rs` — toàn bộ nguyên thuỷ RNG + hằng stream. Một trách
  nhiệm duy nhất, không phụ thuộc module khác trong crate.
- `engine/worldos-core/tests/golden_master.rs` — test tích hợp cấp crate (không inline,
  vì nó chạy nhiều tick và cần tách khỏi unit test).
- `.github/workflows/no-nondeterminism.yml` — lưới chắn CI.

**Sửa:**
- `engine/worldos-core/src/lib.rs` — khai báo `pub mod rng;`
- `engine/worldos-core/src/types.rs` — thêm `impl WorldConfig { seed_u64 }`
- `engine/worldos-core/src/systems/local_update.rs:111-126` — trôi văn hoá + phát hiện công nghệ
- `engine/worldos-core/src/cascade.rs:58-68, 258-272` — hazard roll + black swan
- `engine/proto/worldos/simulation.proto:197-226` — thêm `world_seed` field 26
- `engine/worldos-grpc/src/engine.rs:295-360, 423-470, 575-650` — luồng seed + xoá `rand::random`
- `engine/worldos-grpc/src/technology.rs:14-70` — xoá `rand::random`
- `engine/worldos-grpc/src/transport_grpc.rs:168-180`
- `engine/worldos-grpc/src/transport_http.rs:425-440`
- `backend/app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php`
- `backend/app/Modules/Simulation/Services/Core/GrpcSimulationEngineClient.php:87-146`
- `backend/app/Modules/Simulation/Services/Core/HttpSimulationEngineClient.php:217+`
- `backend/app/Modules/Simulation/Services/Core/FfiActorEngine.php:17-30`
- `backend/app/Modules/Simulation/Core/Runtime/Kernel/AgentBatchProcessor.php:151`
- `backend/app/Modules/Simulation/Core/Runtime/Stages/VectorizedActorStage.php:74`

**Không chạm:** frontend (P0 không đổi bất kỳ trường nào frontend đọc).

---

## Task 0: Sửa 18 lỗi biên dịch trong test code (điều kiện tiên quyết)

**Files:**
- Modify: `engine/worldos-core/src/emotion_field.rs:40-141` (khối `#[cfg(test)]`)
- Modify: `engine/worldos-core/src/behavior_graph.rs:150-260` (khối `#[cfg(test)]`)
- Modify: `engine/worldos-core/src/ecological_engine.rs:124-141` (khối `#[cfg(test)]`)

**Interfaces:**
- Consumes: `crate::types::{EmotionField, ActorTable, BehaviorContext, Biome}` (giữ nguyên, KHÔNG đổi)
- Produces: không có API mới — chỉ sửa test cho khớp API hiện có

**Vì sao task này tồn tại:** `cargo build --workspace` sạch, nhưng `cargo test --workspace`
**thất bại với 18 lỗi biên dịch**, toàn bộ nằm trong `#[cfg(test)]`. Tức là bộ test chưa
từng chạy được ở trạng thái hiện tại. Không sửa thì mọi task sau của P0 không phân biệt
được "test mới của tôi fail đúng như thiết kế" với "cả crate không biên dịch".

Danh sách lỗi thực tế (chạy `cargo test --workspace --message-format=short`):

| File | Dòng | Mã lỗi | Nội dung |
|---|---|---|---|
| `emotion_field.rs` | 45 | E0560, E0308 ×2 | `EmotionField` không có field `stress`; truyền `f64` vào field `f32` |
| `emotion_field.rs` | 77, 110, 139 | E0609 ×3 | `no field stress on EmotionField` |
| `emotion_field.rs` | 122 | E0599, E0422 | không có method `apply_impulse`; không có kiểu `EmotionImpulse` |
| `behavior_graph.rs` | 153, 157, 164, 168 | E0308 ×4 | `expected u16, found usize` |
| `behavior_graph.rs` | 175, 206, 224, 237, 257 | E0596 ×5 | `cannot borrow engine as mutable` |
| `ecological_engine.rs` | 140 | E0599 | `Biome::__unused` không tồn tại |

**QUYẾT ĐỊNH ĐÃ CHỐT — sửa test cho khớp code, KHÔNG sửa code cho khớp test.**

`types::EmotionField` hiện có đúng bốn field `fear, anger, hope, trust`, tất cả kiểu `f32`.
Test đang tham chiếu một API chưa từng tồn tại (`stress`, `apply_impulse`, `EmotionImpulse`) —
tàn dư của một thiết kế bị bỏ dở. Thêm chiều `stress` sẽ lan sang `BehaviorContext`,
serialization của `UniverseState`, và cả P1 Task 3. `EmotionFieldEngine::add_impulse`
đã cung cấp đúng năng lực bơm xung mà test muốn.

⚠️ **KHÔNG được sửa `engine/worldos-core/src/types.rs` trong task này.** Nếu thấy mình
đang thêm field vào `EmotionField`, dừng lại — đó là hướng sai.

- [ ] **Step 1: Xác nhận trạng thái hỏng ban đầu**

```bash
incus exec ipfactory -- bash -lc 'cd /work/engine && . /root/.cargo/env && cargo test --workspace 2>&1 | tail -5'
```

Expected: `error: could not compile 'worldos-core' (lib test) due to 18 previous errors`

Ghi lại con số 18 — đây là mốc để đối chiếu ở Step 4.

- [ ] **Step 2: Sửa `emotion_field.rs`**

Thay **toàn bộ** khối `#[cfg(test)] mod tests` bằng bản viết lại khớp API thật
(`fear/anger/hope/trust`, `f32`, bơm xung qua `EmotionFieldEngine::add_impulse`):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn field(fear: f32, anger: f32, hope: f32, trust: f32) -> EmotionField {
        EmotionField { fear, anger, hope, trust }
    }

    fn context_with(fields: Vec<EmotionField>) -> BehaviorContext {
        BehaviorContext { emotion_fields: fields, ..Default::default() }
    }

    #[test]
    fn test_emotion_decay() {
        let mut context = context_with(vec![field(0.5, 0.0, 0.0, 0.0)]);
        let engine = EmotionFieldEngine::new(0.1);

        engine.update(&mut context, &ActorTable::default());

        assert!((context.emotion_fields[0].fear - 0.4).abs() < 1e-6);
    }

    #[test]
    fn test_all_emotions_decay() {
        let mut context = context_with(vec![field(0.5, 0.4, 0.6, 0.8)]);
        let engine = EmotionFieldEngine::new(0.1);

        engine.update(&mut context, &ActorTable::default());

        let f = &context.emotion_fields[0];
        assert!((f.fear - 0.4).abs() < 1e-6, "fear should decay");
        assert!((f.anger - 0.3).abs() < 1e-6, "anger should decay");
        assert!((f.hope - 0.5).abs() < 1e-6, "hope should decay");
        assert!((f.trust - 0.7).abs() < 1e-6, "trust should decay");
    }

    #[test]
    fn test_multiple_fields_decay_independently() {
        let mut context = context_with(vec![
            field(0.9, 0.1, 0.5, 0.1),
            field(0.2, 0.9, 0.8, 0.9),
        ]);
        let engine = EmotionFieldEngine::new(0.2);

        engine.update(&mut context, &ActorTable::default());

        assert!((context.emotion_fields[0].fear - 0.7).abs() < 1e-6, "field 0 fear decay");
        assert!((context.emotion_fields[1].trust - 0.7).abs() < 1e-6, "field 1 trust decay");
    }

    #[test]
    fn test_decay_never_goes_below_zero() {
        let mut context = context_with(vec![field(0.05, 0.0, 0.0, 0.0)]);
        let engine = EmotionFieldEngine::new(0.2);

        engine.update(&mut context, &ActorTable::default());

        let f = &context.emotion_fields[0];
        assert!(f.fear >= 0.0, "fear should not go negative");
        assert!(f.anger >= 0.0, "anger should not go negative");
        assert!(f.hope >= 0.0, "hope should not go negative");
        assert!(f.trust >= 0.0, "trust should not go negative");
    }

    #[test]
    fn test_impulse_adds_to_field() {
        let mut context = context_with(vec![field(0.3, 0.3, 0.3, 0.3)]);
        let engine = EmotionFieldEngine::new(0.0); // không phân rã tự nhiên

        engine.add_impulse(&mut context, 0, field(0.5, 0.0, 0.0, 0.2));

        let f = &context.emotion_fields[0];
        assert!(f.fear > 0.7, "fear should increase from impulse, got {}", f.fear);
        assert!(f.trust > 0.4, "trust should increase from impulse, got {}", f.trust);
    }

    #[test]
    fn test_impulse_is_clamped_to_one() {
        let mut context = context_with(vec![field(0.9, 0.0, 0.0, 0.0)]);
        let engine = EmotionFieldEngine::new(0.0);

        engine.add_impulse(&mut context, 0, field(0.5, 0.0, 0.0, 0.0));

        assert!(context.emotion_fields[0].fear <= 1.0, "impulse must clamp at 1.0");
    }

    #[test]
    fn test_impulse_on_unknown_zone_is_ignored() {
        let mut context = context_with(vec![field(0.3, 0.0, 0.0, 0.0)]);
        let engine = EmotionFieldEngine::new(0.0);

        engine.add_impulse(&mut context, 99, field(1.0, 0.0, 0.0, 0.0));

        assert!((context.emotion_fields[0].fear - 0.3).abs() < 1e-6, "zone khác không bị ảnh hưởng");
    }

    #[test]
    fn test_default_field_is_zeroed() {
        let f = EmotionField::default();
        assert_eq!(f.fear, 0.0);
        assert_eq!(f.anger, 0.0);
        assert_eq!(f.hope, 0.0);
        assert_eq!(f.trust, 0.0);
    }
}
```

- [ ] **Step 3: Sửa `behavior_graph.rs` và `ecological_engine.rs`**

`behavior_graph.rs` — hai loại sửa cơ học, giữ nguyên ý định của từng test:

1. Mọi `let engine = BehaviorGraphEngine::new(...)` mà sau đó gọi `engine.evaluate(...)`
   phải thành `let mut engine = ...` (5 chỗ: dòng ~175, 206, 224, 237, 257).
2. Bốn chỗ `expected u16, found usize` (dòng ~153, 157, 164, 168): đây là các giá trị
   `id` / `target` của `BehaviorNode` và `Transition`, vốn là `u16`. Sửa literal cho
   đúng kiểu — ví dụ `id: 0` → `id: 0u16`, `target: 1` → `target: 1u16`. **Không** ép
   kiểu bằng `as u16` trên biến chỉ số; nếu literal đang là `0`/`1` thì chỉ cần hậu tố.

Mở file đọc ngữ cảnh từng dòng trước khi sửa — đừng sửa mù theo số dòng.

`ecological_engine.rs` dòng ~140 — khẳng định vô nghĩa tham chiếu biến thể không tồn tại:

```rust
        assert!(!matches!(zone.biome, Biome::__unused));
```

Test này (`test_tundra_warming_shifts_to_tundra`) chỉ muốn nói "không panic". Thay bằng
khẳng định có thực chất trên `Biome` thật:

```rust
        // Tundra dưới áp lực cực đại có thể chuyển hoặc giữ nguyên; điều bắt buộc là
        // biome vẫn là một giá trị hợp lệ và resource_stress vẫn bị chặn.
        assert!(matches!(
            zone.biome,
            Biome::Barren | Biome::Tundra | Biome::Forest | Biome::Steppe | Biome::Desert | Biome::Ocean
        ));
        assert!((0.0..=1.0).contains(&zone.eco_fields.resource_stress));
```

- [ ] **Step 4: Chạy test để xác nhận toàn bộ suite biên dịch và xanh**

```bash
incus exec ipfactory -- bash -lc 'cd /work/engine && . /root/.cargo/env && cargo test --workspace 2>&1 | tail -25'
```

Expected: **0 lỗi biên dịch**, và mọi test PASS. Nếu có test nào FAIL (khác với lỗi
biên dịch), ghi lại tên test và nội dung fail vào báo cáo — **không** xoá test để cho
qua, và **không** sửa code sản phẩm để test xanh. Đó sẽ là phát hiện cần báo lên.

Ghi lại tổng số test đã chạy — con số này là mốc để so ở các task sau.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/emotion_field.rs engine/worldos-core/src/behavior_graph.rs engine/worldos-core/src/ecological_engine.rs
git commit -m "fix(engine): repair 18 compile errors in worldos-core test code

cargo build was clean but cargo test could not compile: emotion_field tests
referenced a stress field, an apply_impulse method and an EmotionImpulse type
that never existed; behavior_graph tests were missing mut bindings and passed
usize where u16 was expected; ecological_engine asserted on a nonexistent
Biome::__unused variant.

Tests are rewritten against the real API rather than the API being grown to
match abandoned tests: EmotionField carries fear/anger/hope/trust as f32, and
EmotionFieldEngine::add_impulse already provides the impulse capability.

This unblocks every later task, which needs cargo test to distinguish an
intended red test from a crate that does not compile."
```

---

## Task 1: Module RNG counter-based

**Files:**
- Create: `engine/worldos-core/src/rng.rs`
- Modify: `engine/worldos-core/src/lib.rs`

**Interfaces:**
- Consumes: không có (module lá, không phụ thuộc gì trong crate)
- Produces:
  - `pub const fn splitmix64(z: u64) -> u64`
  - `pub fn rng(seed: u64, tick: u64, entity: u64, stream: u64) -> u64`
  - `pub fn rng_unit(seed: u64, tick: u64, entity: u64, stream: u64) -> f64` → `[0.0, 1.0)`
  - `pub fn rng_signed(seed: u64, tick: u64, entity: u64, stream: u64) -> f64` → `[-1.0, 1.0)`
  - `pub fn rng_bernoulli(seed: u64, tick: u64, entity: u64, stream: u64, p: f64) -> bool`
  - Hằng stream: `STREAM_CULTURAL_INNOVATION = 1`, `STREAM_CULTURAL_MYTH = 2`,
    `STREAM_TECH_DISCOVERY = 3`, `STREAM_CASCADE_HAZARD = 4`, `STREAM_BLACK_SWAN = 5`,
    `STREAM_ACTOR_HUNGER_DRIFT = 6`, `STREAM_ACTOR_ENERGY_DRIFT = 7`,
    `STREAM_ACTOR_TECH_DISCOVERY = 8`, `STREAM_BREED_MUTATION = 9`, `STREAM_ZONE_PARAM = 10`

- [ ] **Step 1: Viết test thất bại**

Tạo `engine/worldos-core/src/rng.rs` chỉ với phần test (chưa có implementation):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    /// Giá trị tham chiếu splitmix64 — chốt để phát hiện nếu ai đó đổi hằng số trộn.
    #[test]
    fn test_splitmix64_reference_vectors() {
        assert_eq!(splitmix64(0), 16294208416658607535);
        assert_eq!(splitmix64(1), 10451216379200822465);
    }

    #[test]
    fn test_rng_is_deterministic() {
        assert_eq!(rng(1, 0, 0, 1), rng(1, 0, 0, 1));
        assert_eq!(rng(1, 0, 0, 1), 10575126335882586723);
        assert_eq!(rng(1, 1, 0, 1), 18296813582680540377);
    }

    /// Avalanche: đổi tick đi 1 phải lật ~nửa số bit. Đây chính là thứ
    /// `seed * 31 + id` không có, và là nguyên nhân của sóng răng cưa.
    #[test]
    fn test_avalanche_between_consecutive_ticks() {
        for t in 0..64u64 {
            let a = rng(1, t, 0, 1);
            let b = rng(1, t + 1, 0, 1);
            let flipped = (a ^ b).count_ones();
            assert!(
                flipped >= 20,
                "tick {} -> {}: chỉ lật {} bit, cần >= 20",
                t, t + 1, flipped
            );
        }
    }

    #[test]
    fn test_rng_unit_in_range() {
        for t in 0..10_000u64 {
            let u = rng_unit(7, t, 3, 1);
            assert!((0.0..1.0).contains(&u), "tick {}: u = {}", t, u);
        }
    }

    /// Phân bố đều: chi-square 10 ô trên 100k mẫu.
    /// Ngưỡng 27.88 = giá trị tới hạn 9 bậc tự do ở mức 0.001.
    #[test]
    fn test_rng_unit_uniformity_chi_square() {
        let mut buckets = [0u32; 10];
        for t in 0..100_000u64 {
            let u = rng_unit(1, t, 0, 1);
            buckets[((u * 10.0) as usize).min(9)] += 1;
        }
        let expected = 10_000.0f64;
        let chi2: f64 = buckets
            .iter()
            .map(|&b| {
                let d = b as f64 - expected;
                d * d / expected
            })
            .sum();
        assert!(chi2 < 27.88, "chi2 = {} (>= 27.88 nghĩa là không đều)", chi2);
    }

    /// HỒI QUY cho phát hiện #1: hiệu giữa hai tick liên tiếp KHÔNG được là hằng số.
    /// Công thức cũ `(seed % 10000)/10000` luôn cho +0.0031.
    #[test]
    fn test_consecutive_deltas_are_not_constant() {
        let deltas: Vec<f64> = (0..64u64)
            .map(|t| rng_unit(1, t + 1, 0, 1) - rng_unit(1, t, 0, 1))
            .collect();
        let first = deltas[0];
        let all_same = deltas.iter().all(|d| (d - first).abs() < 1e-9);
        assert!(!all_same, "hiệu liên tiếp là hằng số — vẫn còn hash tuyến tính");
    }

    /// HỒI QUY cho phát hiện #1: các zone tại cùng tick phải trải rộng, không đồng pha.
    ///
    /// Công thức cũ `(31*(w+t) + z) mod 10^4 / 10^4` khiến zone z và z+1 lệch nhau
    /// ĐÚNG 0.0001, nên 64 zone chỉ trải trên 0.0063 — gần như đồng bộ hoàn toàn.
    ///
    /// Đo bằng hai đại lượng tổng hợp (spread và chênh lệch trung bình giữa zone kề)
    /// chứ KHÔNG dùng khoảng cách nhỏ nhất giữa mọi cặp: với 8 mẫu đều, xác suất tồn
    /// tại một cặp cách nhau < 0.01 là ~44% ngay cả với RNG hoàn hảo — đó là test
    /// mong manh, không phải test.
    ///
    /// Ngưỡng đã kiểm chứng số trên 3600 cặp (seed, tick):
    /// RNG mới cho spread tệ nhất 0.825 và chênh lệch kề tệ nhất 0.198;
    /// hash cũ cho 0.0063 và 0.0001. Biên phân biệt ~100x và ~2000x.
    #[test]
    fn test_zones_are_spread_out_at_same_tick() {
        const ZONES: u64 = 64;
        let vals: Vec<f64> = (0..ZONES).map(|z| rng_unit(1, 100, z, 1)).collect();

        let max = vals.iter().cloned().fold(f64::MIN, f64::max);
        let min = vals.iter().cloned().fold(f64::MAX, f64::min);
        let spread = max - min;
        assert!(
            spread > 0.5,
            "64 zone chỉ trải trên {} — hash cũ cho 0.0063, tức vẫn đồng pha",
            spread
        );

        let mean_adjacent: f64 = vals
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .sum::<f64>()
            / (ZONES - 1) as f64;
        assert!(
            mean_adjacent > 0.10,
            "chênh lệch trung bình giữa hai zone kề là {} — hash cũ cho đúng 0.0001",
            mean_adjacent
        );
    }

    /// Các stream khác nhau phải không tương quan.
    #[test]
    fn test_streams_are_independent() {
        for t in 0..100u64 {
            let a = rng_unit(1, t, 0, STREAM_CULTURAL_INNOVATION);
            let b = rng_unit(1, t, 0, STREAM_CULTURAL_MYTH);
            assert!((a - b).abs() > 1e-6, "tick {}: hai stream trùng giá trị", t);
        }
    }

    #[test]
    fn test_rng_signed_in_range() {
        for t in 0..10_000u64 {
            let s = rng_signed(1, t, 0, 1);
            assert!((-1.0..1.0).contains(&s), "tick {}: s = {}", t, s);
        }
    }

    /// Bernoulli với p = 0.01 trên 100k mẫu phải cho ~1000 lần, sai số < 15%.
    #[test]
    fn test_rng_bernoulli_frequency() {
        let hits = (0..100_000u64)
            .filter(|&t| rng_bernoulli(1, t, 0, 1, 0.01))
            .count();
        assert!(
            (850..=1150).contains(&hits),
            "p=0.01 trên 100k cho {} lần, ngoài dải [850, 1150]",
            hits
        );
    }

    /// HỒI QUY cho phát hiện #3: khoảng cách giữa các biến cố hiếm phải BIẾN THIÊN.
    /// Công thức cũ cho khoảng cách hằng 10304.
    #[test]
    fn test_rare_event_gaps_vary() {
        let hits: Vec<u64> = (0..200_000u64)
            .filter(|&t| rng_bernoulli(1, t, 0, STREAM_BLACK_SWAN, 1.0 / 10_000.0))
            .collect();
        assert!(hits.len() >= 5, "quá ít biến cố để kiểm tra: {}", hits.len());
        let gaps: Vec<u64> = hits.windows(2).map(|w| w[1] - w[0]).collect();
        let first = gaps[0];
        assert!(
            gaps.iter().any(|&g| g != first),
            "mọi khoảng cách đều bằng {} — vẫn là máy đếm nhịp",
            first
        );
    }
}
```

Thêm vào `engine/worldos-core/src/lib.rs`, cạnh các `pub mod` khác:

```rust
pub mod rng;
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core rng:: 2>&1 | tail -20
```

Expected: FAIL khi biên dịch — `cannot find function splitmix64 in this scope` (và các
hàm khác). Đây là thất bại đúng: test tồn tại, implementation chưa có.

- [ ] **Step 3: Viết implementation tối thiểu**

Chèn vào **đầu** `engine/worldos-core/src/rng.rs`, phía trên `#[cfg(test)] mod tests`:

```rust
//! RNG counter-based tất định cho toàn bộ đường chạy mô phỏng.
//!
//! Thay thế hai họ nguồn ngẫu nhiên có vấn đề:
//!   1. Hash tuyến tính kiểu `seed.wrapping_mul(31).wrapping_add(id)` — không trộn bit,
//!      nên `tick` liền nhau cho giá trị liền nhau (sóng răng cưa) và `zone_id` chỉ
//!      dịch pha vi lượng (mọi zone đồng bộ).
//!   2. `rand::random` — ngẫu nhiên thật nhưng phá vỡ tính tái lập từ seed.
//!
//! Vì counter-based (không giữ trạng thái nội tại), hàm này an toàn khi gọi song song
//! bằng rayon: kết quả chỉ phụ thuộc `(seed, tick, entity, stream)`, hoàn toàn độc lập
//! với số thread và thứ tự thực thi.
//!
//! Quy ước tham số:
//! - `seed`   — seed của thế giới (xem `WorldConfig::seed_u64`)
//! - `tick`   — tick hiện tại
//! - `entity` — định danh **bền vững** của thực thể (zone id, actor id). KHÔNG dùng
//!              chỉ số mảng: chỉ số đổi khi zone được thêm/xoá, làm mất tính tái lập.
//! - `stream` — mục đích sử dụng, lấy từ các hằng `STREAM_*` bên dưới. Hai mục đích
//!              khác nhau phải dùng stream khác nhau, nếu không chúng sẽ tương quan.

/// Bộ trộn splitmix64 (Steele, Lea & Flood 2014).
/// Avalanche đầy đủ: đổi 1 bit đầu vào lật trung bình 32 bit đầu ra.
#[inline]
pub const fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

// ── Stream: tách các mục đích dùng RNG để chúng không tương quan ──────────────
pub const STREAM_CULTURAL_INNOVATION: u64 = 1;
pub const STREAM_CULTURAL_MYTH: u64 = 2;
pub const STREAM_TECH_DISCOVERY: u64 = 3;
pub const STREAM_CASCADE_HAZARD: u64 = 4;
pub const STREAM_BLACK_SWAN: u64 = 5;
pub const STREAM_ACTOR_HUNGER_DRIFT: u64 = 6;
pub const STREAM_ACTOR_ENERGY_DRIFT: u64 = 7;
pub const STREAM_ACTOR_TECH_DISCOVERY: u64 = 8;
pub const STREAM_BREED_MUTATION: u64 = 9;
/// Dành cho P1: dẫn tham số genome theo từng vùng.
pub const STREAM_ZONE_PARAM: u64 = 10;

/// Giá trị 64-bit tất định từ bốn toạ độ.
#[inline]
pub fn rng(seed: u64, tick: u64, entity: u64, stream: u64) -> u64 {
    let mut h = seed;
    h = splitmix64(h ^ splitmix64(tick));
    h = splitmix64(h ^ splitmix64(entity));
    h = splitmix64(h ^ splitmix64(stream));
    h
}

/// Giá trị đều trong `[0.0, 1.0)`.
/// Lấy 53 bit cao — đúng độ rộng mantissa của f64, nên không mất phân giải.
#[inline]
pub fn rng_unit(seed: u64, tick: u64, entity: u64, stream: u64) -> f64 {
    (rng(seed, tick, entity, stream) >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

/// Giá trị đều trong `[-1.0, 1.0)`.
#[inline]
pub fn rng_signed(seed: u64, tick: u64, entity: u64, stream: u64) -> f64 {
    rng_unit(seed, tick, entity, stream) * 2.0 - 1.0
}

/// Biến cố Bernoulli với xác suất `p`.
#[inline]
pub fn rng_bernoulli(seed: u64, tick: u64, entity: u64, stream: u64, p: f64) -> bool {
    rng_unit(seed, tick, entity, stream) < p
}
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core rng:: 2>&1 | tail -20
```

Expected: `test result: ok. 11 passed; 0 failed`

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/rng.rs engine/worldos-core/src/lib.rs
git commit -m "feat(engine): add counter-based deterministic RNG module

splitmix64-based rng(seed, tick, entity, stream). Parallel-safe with rayon
since it holds no internal state. Includes regression tests for the sawtooth
drift and constant-gap rare-event defects."
```

---

## Task 9: `history_tracker` — nguồn phi tất định trong lõi kernel

> **Thứ tự thực thi: ngay sau Task 1, và BẮT BUỘC trước Task 7.** Task 7 chốt hash golden
> master; chừng nào `history_tracker` còn `thread_rng` thì hash đó không tồn tại ổn định.

**Files:**
- Modify: `engine/worldos-core/src/rng.rs` (thêm hằng stream)
- Modify: `engine/worldos-core/src/systems/history_tracker.rs` (toàn bộ)
- Modify: `engine/worldos-core/src/systems/mod.rs` (truyền seed vào lời gọi)

**Interfaces:**
- Consumes: `crate::rng::{rng, rng_bernoulli}`, `WorldConfig::seed_u64` (Task 2 — nếu Task 2
  chưa xong, đọc seed trực tiếp bằng cùng biểu thức match trong `cascade.rs`)
- Produces:
  - `history_tracker::run(state: &mut UniverseState, world_seed: u64)` — thêm tham số thứ hai
  - hằng stream mới: `STREAM_HISTORY_COLLAPSE = 11`, `STREAM_HISTORY_GOLDEN_AGE = 12`,
    `STREAM_CELEBRITY_THINKER = 13`, `STREAM_CELEBRITY_RULER = 14`, `STREAM_ARTIFACT = 15`,
    `STREAM_ENTITY_ID = 16`

**Vì sao task này tồn tại.** Phát hiện trong lúc thực thi P0, không có trong bản plan gốc.
`history_tracker::run` là bước 5 của `run_all_systems` — **bên trong** vòng tick của kernel —
và nó dùng `rand::thread_rng()` với 10 lần rút. Hệ quả đo được: `test_snapshot_reproducibility`
đỏ khoảng **1 trên 10 lần chạy**, với khác biệt duy nhất là `pending_history_events` khi có
khi không.

`test_tick_determinism` vẫn xanh vì nó chỉ so `global_entropy`, `sci`, `embodied_knowledge` —
ba đại lượng `history_tracker` không đụng tới.

- [ ] **Step 1: Tái hiện tính phi tất định**

```bash
incus exec ipfactory -- bash -lc 'cd /work/engine && . /root/.cargo/env && for i in $(seq 1 30); do cargo test -p worldos-core --lib test_snapshot_reproducibility 2>&1 | grep "^test result"; done | sort | uniq -c'
```

Expected: hỗn hợp `ok` và `FAILED` — khoảng 1/10 là FAILED. Ghi lại tỷ lệ quan sát được.

Nếu 30 lần đều `ok`, tăng lên 100 lần. Nếu vẫn đều xanh, DỪNG và báo — nghĩa là giả thiết
của tôi sai và cần điều tra lại trước khi sửa.

- [ ] **Step 2: Thêm hằng stream**

Trong `engine/worldos-core/src/rng.rs`, thêm vào khối `STREAM_*` đã có:

```rust
pub const STREAM_HISTORY_COLLAPSE: u64 = 11;
pub const STREAM_HISTORY_GOLDEN_AGE: u64 = 12;
pub const STREAM_CELEBRITY_THINKER: u64 = 13;
pub const STREAM_CELEBRITY_RULER: u64 = 14;
pub const STREAM_ARTIFACT: u64 = 15;
/// Sinh ID cho thực thể mới (danh nhân, cổ vật).
pub const STREAM_ENTITY_ID: u64 = 16;
```

- [ ] **Step 3: Viết lại `history_tracker.rs`**

Thay `use rand::Rng;` bằng import từ module rng, đổi chữ ký `run`, và thay từng lần rút.
Giữ nguyên mọi ngưỡng và mọi xác suất — task này **chỉ** đổi nguồn ngẫu nhiên:

```rust
use crate::rng::{
    rng, rng_bernoulli, STREAM_ARTIFACT, STREAM_CELEBRITY_RULER, STREAM_CELEBRITY_THINKER,
    STREAM_ENTITY_ID, STREAM_HISTORY_COLLAPSE, STREAM_HISTORY_GOLDEN_AGE,
};
use crate::types::*;

/// Evaluates state to emit spontaneous Raw Items
/// E.g. Epoch Shifts, new Celebrities, new Artifacts based on zone pressures and thresholds.
///
/// Mọi lần rút đều tất định theo `(world_seed, tick, zone_id, stream)`. Trước đây hàm này
/// dùng `rand::thread_rng()`, khiến kernel không tái lập được: hai vũ trụ cùng seed cho
/// lịch sử khác nhau, và `test_snapshot_reproducibility` đỏ ~1/10 lần chạy.
pub fn run(state: &mut UniverseState, world_seed: u64) {
    let tick = state.tick;

    // Clear out old pendings (they should be consumed by callers each tick)
    state.pending_history_events.clear();
    state.pending_celebrities.clear();
    state.pending_artifacts.clear();

    for zone_serial in &state.zones {
        let z = &zone_serial.state;
        let zid = zone_serial.id;
        let entity = zid as u64;

        // 1. Check for History Events
        if z.trauma > 0.9 && rng_bernoulli(world_seed, tick, entity, STREAM_HISTORY_COLLAPSE, 0.1) {
            state.pending_history_events.push(HistoricalEventRaw {
                tick,
                zone_id: zid,
                event_type: "collapse".to_string(),
                impact_score: z.trauma as f64,
                trigger_data: serde_json::json!({"trauma": z.trauma}),
            });
        }

        if z.knowledge_frontier > 0.8
            && rng_bernoulli(world_seed, tick, entity, STREAM_HISTORY_GOLDEN_AGE, 0.05)
        {
            state.pending_history_events.push(HistoricalEventRaw {
                tick,
                zone_id: zid,
                event_type: "golden_age".to_string(),
                impact_score: z.knowledge_frontier as f64,
                trigger_data: serde_json::json!({"knowledge": z.knowledge_frontier}),
            });
        }

        // 2. Discover Celebrities
        if z.cultural.innovation_openness > 0.85
            && rng_bernoulli(world_seed, tick, entity, STREAM_CELEBRITY_THINKER, 0.02)
        {
            state.pending_celebrities.push(CelebrityRaw {
                id: rng(world_seed, tick, entity, STREAM_ENTITY_ID),
                zone_id: zid,
                fame: 0.8,
                vocation: "Architect of Thought".to_string(),
                origin_tick: tick,
            });
        }
        if z.civ_fields.power > 0.8
            && rng_bernoulli(world_seed, tick, entity, STREAM_CELEBRITY_RULER, 0.02)
        {
            state.pending_celebrities.push(CelebrityRaw {
                // entity lệch để hai danh nhân cùng tick cùng zone không trùng ID
                id: rng(world_seed, tick, entity ^ 0xC0FFEE, STREAM_ENTITY_ID),
                zone_id: zid,
                fame: 0.9,
                vocation: "Supreme Ruler".to_string(),
                origin_tick: tick,
            });
        }

        // 3. Discover Artifacts
        if z.free_energy > 50.0
            && z.embodied_knowledge > 0.7
            && rng_bernoulli(world_seed, tick, entity, STREAM_ARTIFACT, 0.01)
        {
            let mass_u = crate::rng::rng_unit(world_seed, tick, entity, STREAM_ARTIFACT);
            state.pending_artifacts.push(ArtifactRaw {
                id: rng(world_seed, tick, entity ^ 0xBEEF, STREAM_ENTITY_ID),
                zone_id: zid,
                // giữ nguyên dải cũ rng.gen_range(1.0..5.0)
                mass: 1.0 + mass_u * 4.0,
                knowledge_encoded: z.embodied_knowledge as f64,
                origin_tick: tick,
            });
        }
    }
}
```

Trong `engine/worldos-core/src/systems/mod.rs`, đổi lời gọi ở bước 5:

```rust
    // 5. Raw Generation (History, VIPs, Artifacts)
    history_tracker::run(state, world.seed_u64(state.universe_id));
```

Nếu Task 2 (`seed_u64`) chưa hoàn thành, dùng tạm biểu thức match giống `cascade.rs` và ghi
rõ trong báo cáo để Task 2 dọn lại sau.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
incus exec ipfactory -- bash -lc 'cd /work/engine && . /root/.cargo/env && for i in $(seq 1 50); do cargo test -p worldos-core --lib test_snapshot_reproducibility 2>&1 | grep "^test result"; done | sort | uniq -c'
```

Expected: **50/50 `ok`**. Một lần FAILED cũng là chưa xong.

Rồi chạy toàn bộ workspace 20 lần để chắc không còn nguồn phi tất định nào khác trong kernel:

```bash
incus exec ipfactory -- bash -lc 'cd /work/engine && . /root/.cargo/env && for i in $(seq 1 20); do cargo test --workspace 2>&1 | grep -c "test result: FAILED"; done | sort | uniq -c'
```

Expected: 20 lần đều là `0`.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/rng.rs engine/worldos-core/src/systems/history_tracker.rs engine/worldos-core/src/systems/mod.rs
git commit -m "fix(engine): remove thread_rng from the kernel history tracker

history_tracker::run is step 5 of run_all_systems, i.e. inside the kernel
tick, and drew from rand::thread_rng() ten times. Two universes with the
same seed produced different histories, and test_snapshot_reproducibility
failed roughly one run in ten with pending_history_events as the only
difference.

test_tick_determinism stayed green throughout because it only compares
global_entropy, sci and embodied_knowledge, none of which this system
touches.

All thresholds and probabilities are unchanged; only the source of
randomness moved to rng(seed, tick, zone_id, stream)."
```

---

## Task 2: Helper `WorldConfig::seed_u64`

**Files:**
- Modify: `engine/worldos-core/src/types.rs` (thêm `impl WorldConfig` sau khối `struct WorldConfig`, khoảng dòng 23)

**Interfaces:**
- Consumes: `WorldConfig` (đã có), `serde_json::Value`
- Produces: `pub fn WorldConfig::seed_u64(&self, universe_id: u64) -> u64`

Hiện tại logic này bị lặp lại nguyên văn hai lần trong `cascade.rs` (dòng 58-61 và
259-262). Task này gom về một chỗ và bổ sung hỗ trợ seed dạng chuỗi.

- [ ] **Step 1: Viết test thất bại**

Thêm vào `#[cfg(test)] mod tests` cuối `engine/worldos-core/src/types.rs`:

```rust
    #[test]
    fn test_seed_u64_from_number() {
        let w = WorldConfig {
            world_id: 5,
            world_seed: Some(serde_json::json!(42)),
            ..Default::default()
        };
        assert_eq!(w.seed_u64(99), 42);
    }

    #[test]
    fn test_seed_u64_from_string_is_stable_and_distinct() {
        let mk = |s: &str| WorldConfig {
            world_id: 5,
            world_seed: Some(serde_json::json!(s)),
            ..Default::default()
        };
        let a = mk("alpha").seed_u64(1);
        let b = mk("beta").seed_u64(1);
        assert_eq!(a, mk("alpha").seed_u64(1), "cùng chuỗi phải cho cùng seed");
        assert_ne!(a, b, "chuỗi khác phải cho seed khác");
        assert_ne!(a, 0, "seed chuỗi không được suy biến về 0");
    }

    #[test]
    fn test_seed_u64_fallback_uses_world_and_universe() {
        let w = WorldConfig { world_id: 5, world_seed: None, ..Default::default() };
        assert_eq!(w.seed_u64(7), 12);
    }
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core types::tests::test_seed_u64 2>&1 | tail -20
```

Expected: FAIL — `no method named seed_u64 found for struct WorldConfig`

- [ ] **Step 3: Viết implementation tối thiểu**

Thêm vào `engine/worldos-core/src/types.rs`, ngay sau khối `pub struct WorldConfig { ... }`:

```rust
impl WorldConfig {
    /// Seed tất định cho mọi lời gọi `crate::rng::*`.
    ///
    /// Ưu tiên `world_seed` do Laravel truyền xuống. Hỗ trợ cả số và chuỗi
    /// (chuỗi băm bằng FNV-1a 64-bit). Khi không có, quay về
    /// `world_id + universe_id` — giữ nguyên hành vi cũ để không làm vỡ
    /// các vũ trụ đang chạy mà chưa gán seed.
    pub fn seed_u64(&self, universe_id: u64) -> u64 {
        match &self.world_seed {
            Some(serde_json::Value::Number(n)) => n.as_u64().unwrap_or(0),
            Some(serde_json::Value::String(s)) => s
                .bytes()
                .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                    (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
                }),
            _ => self.world_id.wrapping_add(universe_id),
        }
    }
}
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core types::tests::test_seed_u64 2>&1 | tail -20
```

Expected: `test result: ok. 3 passed`

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/types.rs
git commit -m "feat(engine): add WorldConfig::seed_u64 helper

Centralises seed derivation duplicated in cascade.rs. Adds string seed
support via FNV-1a so Laravel can send human-readable world seeds."
```

---

## Task 3: Thay nguồn ngẫu nhiên trong local_update

**Files:**
- Modify: `engine/worldos-core/src/systems/local_update.rs:1-8` (import), `:111-126` (thân)

**Interfaces:**
- Consumes: `crate::rng::{rng_signed, rng_bernoulli, STREAM_CULTURAL_INNOVATION, STREAM_CULTURAL_MYTH, STREAM_TECH_DISCOVERY}`, `WorldConfig::seed_u64`
- Produces: không có hàm mới; thay đổi hành vi của `local_update::run`

**Điểm cần chú ý:** code cũ đưa cả `z.id` **và** `idx` (chỉ số mảng) vào seed. Bản mới
chỉ dùng `z.id` — chỉ số mảng thay đổi khi zone được thêm/xoá, nên đưa nó vào seed sẽ
làm mất tính tái lập. Đây là thay đổi hành vi có chủ đích.

- [ ] **Step 1: Viết test thất bại**

Thêm vào cuối `engine/worldos-core/src/systems/local_update.rs`:

```rust
#[cfg(test)]
mod tests {
    use crate::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

    fn world_with_seed(seed: u64) -> WorldConfig {
        WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(seed)),
            ..Default::default()
        }
    }

    fn state_with_zones(n: u32) -> UniverseState {
        let mut s = UniverseState::new(1);
        for i in 0..n {
            let mut z = ZoneState::new(100.0);
            z.cultural.innovation_openness = 0.5;
            z.cultural.myth_belief = 0.5;
            z.population_proxy = 0.5;
            z.update_material_stress();
            s.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
        }
        s
    }

    /// HỒI QUY phát hiện #1: drift giữa các zone phải TRẢI RỘNG, không chỉ "khác nhau".
    ///
    /// ⚠️ Bản đầu của test này khẳng định `deltas.iter().any(|d| d != first)` — chỉ loại
    /// trừ trường hợp mọi zone trôi ĐÚNG cùng một lượng. Hash cũ lệch các zone đi 0.0001:
    /// khác nhau, nên assertion đó PASS dù bug còn nguyên. Đã kiểm chứng thực nghiệm.
    ///
    /// Đo bằng spread. Ngưỡng đo trên cả hai bản: hash cũ cho 0.000016,
    /// RNG mới cho tối thiểu 0.00227 qua 3000 tick.
    #[test]
    fn test_cultural_drift_is_spread_across_zones() {
        let world = world_with_seed(12345);
        let mut state = state_with_zones(6);
        let before: Vec<f64> = state
            .zones.iter().map(|z| z.state.cultural.innovation_openness).collect();

        super::run(&mut state, &world, None);

        let deltas: Vec<f64> = state
            .zones.iter().enumerate()
            .map(|(i, z)| z.state.cultural.innovation_openness - before[i])
            .collect();

        let max = deltas.iter().cloned().fold(f64::MIN, f64::max);
        let min = deltas.iter().cloned().fold(f64::MAX, f64::min);
        let spread = max - min;
        assert!(
            spread > 0.0005,
            "drift chỉ trải trên {} giữa 6 zone — hash cũ cho 0.000016, tức vẫn đồng bộ",
            spread
        );
    }

    /// HỒI QUY phát hiện #1: drift theo thời gian không được là dốc tuyến tính.
    ///
    /// ⚠️ Bản đầu dùng cùng assertion "không phải mọi delta bằng nhau" — vô dụng, vì
    /// một dốc tuyến tính có các delta BIẾN THIÊN đều. Sai phân bậc hai mới là thứ
    /// phân biệt: đường thẳng cho bậc hai bằng 0.
    ///
    /// Ngưỡng đo trên cả hai bản: hash cũ chỉ 0.6% số sai phân bậc hai vượt 1e-4;
    /// RNG mới cho 99%.
    #[test]
    fn test_cultural_drift_is_not_a_linear_ramp() {
        const TICKS: usize = 2000;
        let world = world_with_seed(12345);
        let mut state = state_with_zones(1);

        let mut drift = Vec::with_capacity(TICKS);
        for t in 0..TICKS {
            state.tick = t as u64;
            let before = state.zones[0].state.cultural.innovation_openness;
            super::run(&mut state, &world, None);
            drift.push(state.zones[0].state.cultural.innovation_openness - before);
        }

        let curved = drift
            .windows(3)
            .filter(|w| (w[2] - 2.0 * w[1] + w[0]).abs() > 1e-4)
            .count();
        let fraction = curved as f64 / (drift.len() - 2) as f64;

        assert!(
            fraction > 0.80,
            "chỉ {:.3} số sai phân bậc hai khác 0 — dốc tuyến tính cho 0.006, tức vẫn là sóng răng cưa",
            fraction
        );
    }

    /// HỒI QUY phát hiện #2: phát hiện công nghệ không được đúng chu kỳ 500 tick.
    #[test]
    fn test_tech_discovery_gaps_vary() {
        let world = world_with_seed(999);
        let mut state = state_with_zones(1);
        state.zones[0].state.tech_ceiling = 1.0;
        state.zones[0].state.population_proxy = 0.5;

        let mut hits = Vec::new();
        for t in 0..6000u64 {
            state.tick = t;
            let before = state.zones[0].state.knowledge_frontier;
            super::run(&mut state, &world, None);
            // Tăng trưởng nền là 0.001*(Θ-φ); bước nhảy khám phá là 0.01.
            if state.zones[0].state.knowledge_frontier - before > 0.005 {
                hits.push(t);
            }
        }
        assert!(hits.len() >= 4, "quá ít lần khám phá: {}", hits.len());
        let gaps: Vec<u64> = hits.windows(2).map(|w| w[1] - w[0]).collect();
        let first = gaps[0];
        assert!(
            gaps.iter().any(|&g| g != first),
            "mọi khoảng cách khám phá đều bằng {} — vẫn là máy đếm nhịp", first
        );
    }

    /// Seed khác nhau phải cho quỹ đạo khác nhau.
    #[test]
    fn test_different_seeds_diverge() {
        let mut a = state_with_zones(3);
        let mut b = state_with_zones(3);
        for t in 0..20u64 {
            a.tick = t;
            b.tick = t;
            super::run(&mut a, &world_with_seed(1), None);
            super::run(&mut b, &world_with_seed(2), None);
        }
        assert_ne!(
            a.zones[0].state.cultural.innovation_openness,
            b.zones[0].state.cultural.innovation_openness,
            "hai seed cho kết quả giống hệt — seed không được dùng"
        );
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core local_update::tests 2>&1 | tail -30
```

Expected: FAIL — `test_cultural_drift_is_not_synchronised_across_zones` và
`test_cultural_drift_is_not_a_linear_ramp` và `test_tech_discovery_gaps_vary` báo
"vẫn đồng pha" / "vẫn là sóng răng cưa" / "vẫn là máy đếm nhịp".
`test_different_seeds_diverge` cũng FAIL vì code cũ dùng `world_id` chứ không dùng `world_seed`.

- [ ] **Step 3: Viết implementation tối thiểu**

Trong `engine/worldos-core/src/systems/local_update.rs`, sửa khối import ở đầu file:

```rust
use std::collections::HashMap;
use crate::constants;
use crate::rng::{
    rng_bernoulli, rng_signed, STREAM_CULTURAL_INNOVATION, STREAM_CULTURAL_MYTH,
    STREAM_TECH_DISCOVERY,
};
use crate::types::{UniverseState, WorldConfig, StructuredScar, MacroAgentType};
use crate::memory::ZoneActorIndex;
```

Trong thân `run`, ngay sau `let world_id = world.world_id;` (khoảng dòng 16), thêm:

```rust
    let world_seed = world.seed_u64(state.universe_id);
```

Đổi vòng lặp từ `for (idx, z) in state.zones.iter_mut().enumerate()` thành
`for z in state.zones.iter_mut()` (biến `idx` không còn dùng).

Thay nguyên khối dòng 111-126 (từ `// Deep Sim Phase 3: Cultural drift` tới hết khối
tech discovery) bằng:

```rust
        // Deep Sim Phase 3: Cultural drift (tất định, counter-based).
        // Trước đây dùng hash tuyến tính `31*(w+t) + z.id + idx`, cho ra sóng răng cưa
        // chu kỳ ~323 tick và đồng pha giữa mọi zone. Xem WORLDOS_MATHEMATICAL_MODEL.md §8.1.
        let zone_key = z.id as u64;
        let drift1 = rng_signed(world_seed, tick, zone_key, STREAM_CULTURAL_INNOVATION)
            * constants::CULTURAL_DRIFT_MAGNITUDE;
        let drift2 = rng_signed(world_seed, tick, zone_key, STREAM_CULTURAL_MYTH)
            * constants::CULTURAL_DRIFT_MAGNITUDE;
        z.state.cultural.innovation_openness =
            (z.state.cultural.innovation_openness + drift1).clamp(0.0, 1.0);
        z.state.cultural.myth_belief = (z.state.cultural.myth_belief + drift2).clamp(0.0, 1.0);

        // Deep Sim Phase 3: Tech discovery — Bernoulli thật, không còn chu kỳ cố định.
        let p_discovery = 1.0 / constants::TECH_DISCOVERY_MOD as f64;
        let ok_stress = z.state.material_stress < 0.75;
        let ok_pop = z.state.population_proxy > 0.1;
        if ok_stress
            && ok_pop
            && rng_bernoulli(world_seed, tick, zone_key, STREAM_TECH_DISCOVERY, p_discovery)
        {
            z.state.knowledge_frontier =
                (z.state.knowledge_frontier + constants::TECH_DISCOVERY_DELTA)
                    .min(z.state.tech_ceiling);
        }
```

Nếu `world_id` không còn chỗ dùng nào khác trong hàm, xoá dòng `let world_id = world.world_id;`
để tránh cảnh báo `unused_variables`.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core local_update:: 2>&1 | tail -20
DC exec engine cargo test -p worldos-core 2>&1 | tail -20
```

Expected: 4 test mới PASS. Toàn bộ suite `worldos-core` vẫn PASS — đặc biệt
`universe::tests::test_tick_determinism` và `test_multi_zone_determinism` phải còn xanh.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/systems/local_update.rs
git commit -m "fix(engine): replace linear hash with counter-based RNG in local_update

Cultural drift was a deterministic sawtooth (+0.0031/tick, period ~323) in
phase across every zone; tech discovery fired exactly every 500 ticks with
zero variance. Both now use rng() with distinct streams. Zone identity is
z.id, not the array index, so the sequence survives zone insertion."
```

---

## Task 4: Thay nguồn ngẫu nhiên trong cascade

**Files:**
- Modify: `engine/worldos-core/src/cascade.rs:1-6` (import), `:49-68` (hazard roll), `:258-272` (black swan)

**Interfaces:**
- Consumes: `crate::rng::{rng, rng_unit, rng_bernoulli, STREAM_CASCADE_HAZARD, STREAM_BLACK_SWAN}`, `WorldConfig::seed_u64`
- Produces: không có hàm mới

**Điểm cần chú ý:** hazard roll cũ dùng `i` (chỉ số vòng lặp) làm định danh zone. Bản mới
dùng `state.zones[i].id`, cùng lý do như Task 3.

- [ ] **Step 1: Viết test thất bại**

Thêm vào `#[cfg(test)] mod tests` cuối `engine/worldos-core/src/cascade.rs`:

```rust
    fn seeded_world(seed: u64) -> WorldConfig {
        WorldConfig {
            world_id: 1,
            world_seed: Some(serde_json::json!(seed)),
            ..Default::default()
        }
    }

    /// HỒI QUY phát hiện #3: khoảng cách giữa các black swan phải biến thiên.
    /// Công thức cũ cho đúng 10304 tick trên mọi seed.
    #[test]
    fn test_black_swan_gaps_vary() {
        let world = seeded_world(2026);
        let mut state = UniverseState::with_one_zone(1, 100.0);

        let mut hits = Vec::new();
        for _ in 0..150_000u64 {
            let events = tick_with_cascade(&mut state, &world, 20, None);
            if events.iter().any(|e| {
                matches!(
                    e,
                    SimEvent::BlackSwanMeteor | SimEvent::BlackSwanPlague | SimEvent::BlackSwanProphet
                )
            }) {
                hits.push(state.tick);
            }
        }
        assert!(hits.len() >= 5, "quá ít black swan: {}", hits.len());
        let gaps: Vec<u64> = hits.windows(2).map(|w| w[1] - w[0]).collect();
        let first = gaps[0];
        assert!(
            gaps.iter().any(|&g| g != first),
            "mọi khoảng cách black swan đều bằng {} — vẫn là máy đếm nhịp", first
        );
    }

    /// HỒI QUY phát hiện #4: xúc xắc hazard không được là dãy có bước cố định.
    #[test]
    fn test_hazard_rolls_are_not_an_arithmetic_progression() {
        use crate::rng::{rng_unit, STREAM_CASCADE_HAZARD};
        let rolls: Vec<f64> = (0..32u64)
            .map(|t| rng_unit(2026, t, 0, STREAM_CASCADE_HAZARD))
            .collect();
        let deltas: Vec<f64> = rolls
            .windows(2)
            .map(|w| (w[1] - w[0] + 1.0) % 1.0)
            .collect();
        let first = deltas[0];
        assert!(
            deltas.iter().any(|d| (d - first).abs() > 1e-6),
            "bước giữa các lần tung đều bằng {} — vẫn là dãy Weyl", first
        );
    }

    /// Cùng seed → cùng quỹ đạo. Đây là bất biến trung tâm của P0.
    #[test]
    fn test_same_seed_reproduces_exactly() {
        let world = seeded_world(777);
        let mut a = UniverseState::with_one_zone(1, 100.0);
        let mut b = UniverseState::with_one_zone(1, 100.0);
        for _ in 0..500 {
            tick_with_cascade(&mut a, &world, 20, None);
            tick_with_cascade(&mut b, &world, 20, None);
        }
        assert_eq!(a.global_entropy, b.global_entropy);
        assert_eq!(a.sci, b.sci);
        assert_eq!(a.scars.len(), b.scars.len());
    }

    /// Seed khác → quỹ đạo khác.
    #[test]
    fn test_different_seeds_produce_different_histories() {
        let mut a = UniverseState::with_one_zone(1, 100.0);
        let mut b = UniverseState::with_one_zone(1, 100.0);
        for _ in 0..2000 {
            tick_with_cascade(&mut a, &seeded_world(1), 20, None);
            tick_with_cascade(&mut b, &seeded_world(2), 20, None);
        }
        assert_ne!(
            (a.global_entropy, a.scars.len()),
            (b.global_entropy, b.scars.len()),
            "hai seed cho lịch sử giống hệt"
        );
    }
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core cascade::tests 2>&1 | tail -30
```

Expected: `test_black_swan_gaps_vary` FAIL với "mọi khoảng cách black swan đều bằng 10304";
`test_hazard_rolls_are_not_an_arithmetic_progression` FAIL (hàm `rng_unit` đã có từ Task 1
nên test này thực ra PASS ngay — nếu vậy giữ nguyên, nó là lưới chắn cho tương lai);
`test_different_seeds_produce_different_histories` FAIL vì code cũ chỉ dùng `world_seed`
khi nó là Number, và cả hai đều rơi vào cùng nhánh tính toán tuyến tính.

- [ ] **Step 3: Viết implementation tối thiểu**

Sửa import ở đầu `engine/worldos-core/src/cascade.rs`:

```rust
use crate::constants;
use crate::rng::{rng, rng_bernoulli, rng_unit, STREAM_BLACK_SWAN, STREAM_CASCADE_HAZARD};
use crate::types::{CascadePhase, WorldConfig, UniverseState};
use serde::{Serialize, Deserialize};
```

Trong `tick_with_cascade`, ngay sau `let mut events = Vec::new();`, thêm:

```rust
    let world_seed = world.seed_u64(state.universe_id);
```

Thay khối dòng 58-68 (từ `let seed_u = match &world.world_seed {` tới hết phép tính `roll`) bằng:

```rust
        // Xúc xắc hazard tất định. Định danh zone dùng z.id (bền vững), không dùng
        // chỉ số vòng lặp. Xem WORLDOS_MATHEMATICAL_MODEL.md §8.4.
        let roll = rng_unit(
            world_seed,
            state.tick,
            state.zones[i].id as u64,
            STREAM_CASCADE_HAZARD,
        );
```

Thay khối black swan (dòng 258-272, từ `let seed_u = match &world.world_seed {` tới
`let shock_type = (h / 10000) % 3;`) bằng:

```rust
    // Doc 21 §8: Black Swan — Bernoulli thật. Công thức cũ cho đúng 10304 tick một lần
    // trên mọi seed. Xem WORLDOS_MATHEMATICAL_MODEL.md §8.3.
    const BLACK_SWAN_PROB: f64 = 1.0 / 10_000.0;
    if !state.zones.is_empty()
        && rng_bernoulli(world_seed, state.tick, 0, STREAM_BLACK_SWAN, BLACK_SWAN_PROB)
    {
        let zone_idx =
            (rng(world_seed, state.tick, 1, STREAM_BLACK_SWAN) % state.zones.len() as u64) as usize;
        let shock_type = rng(world_seed, state.tick, 2, STREAM_BLACK_SWAN) % 3;
```

Giữ nguyên phần thân bên trong (`state.zones[zone_idx].state.entropy = ...` trở đi) và
khối `match shock_type`.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core cascade:: 2>&1 | tail -20
DC exec engine cargo test -p worldos-core 2>&1 | tail -20
```

Expected: 4 test mới PASS; toàn bộ suite `worldos-core` PASS.
Lưu ý `test_black_swan_gaps_vary` chạy 150k tick nên mất ~20-40 giây — bình thường.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/cascade.rs
git commit -m "fix(engine): replace linear hash with counter-based RNG in cascade

Black swan events fired on an exact 10304-tick metronome regardless of seed;
the hazard roll was a Weyl sequence with a fixed +0.2331 step, synchronising
phase transitions across zones. Both now draw from rng() with distinct
streams, and zone identity is z.id rather than the loop index."
```

---

> **Đính chính sau khi thực thi Task 4.** Hai test trong Task 4 ở trên đã được thay vì
> chúng không bắt được bug:
>
> - `test_black_swan_gaps_vary` **PASS trên code lỗi**: 13/14 khoảng cách đúng 10304, một
>   ngoại lệ 7984 (wrap ở 2^64) đủ thoả `any(g != first)`. Thay bằng
>   `test_black_swan_gaps_are_irregular`, đo **mode share** của giá trị gap — metronome
>   0.929, RNG mới 0.056–0.125 trên 10 seed, ngưỡng 0.30.
> - `test_different_seeds_produce_different_histories` fail **sau khi sửa đúng**:
>   `global_entropy` bão hoà bất kể seed. Một bản thay thế trung gian ghim áp lực để
>   sigmoid = 0.5 cũng hỏng — `update_material_stress()` trong `local_update` tính lại
>   `material_stress` sau khi ghim nên Π chỉ đạt 0.733. Bản cuối dựa vào trôi văn hoá có
>   seed (tất định từ tick 0), khởi tạo trường ở 0.5 để drift âm không clamp về 0.
>   Nó là **bất biến toàn kernel**, không phải vùng phủ hồi quy cho cascade.
>
> Code đã commit ở `0784f83` là nguồn chân lý; các khối test ở trên giữ nguyên làm dấu vết.

---

## Task 5: Luồng `world_seed` xuống đường chạy actor (phía Rust)

**Files:**
- Modify: `engine/proto/worldos/simulation.proto:197-226`
- Modify: `engine/worldos-grpc/src/engine.rs:423-450` (chữ ký), `:295-310`, `:575-650`
- Modify: `engine/worldos-grpc/src/technology.rs:14-70`
- Modify: `engine/worldos-grpc/src/transport_grpc.rs:168-200`
- Modify: `engine/worldos-grpc/src/transport_http.rs:425-445`
- Modify: `engine/worldos-grpc/src/calamity.rs:1-80` — **bổ sung sau khi soạn plan**
- Modify: `engine/worldos-grpc/src/engine.rs:220-230` (`run_evaluate_rules`) — **bổ sung sau khi soạn plan**

> **Hai chỗ bổ sung.** Quét đầy đủ trong lúc thực thi (`rand::|thread_rng|from_entropy|gen_bool|gen_range`)
> cho thấy bản plan gốc chỉ phủ 3 trên 6 nguồn phi tất định. Ngoài ba `rand::random` đã
> liệt kê, còn:
>
> - `calamity.rs:31` — `rand::thread_rng()` với 4 lần `gen_bool`. `assess_risks` đã nhận
>   sẵn `tick`, chỉ cần thêm `world_seed: u64` làm tham số ĐẦU TIÊN và thay từng
>   `rng.gen_bool(p)` bằng `rng_bernoulli(world_seed, tick, <entity>, <stream>, p)` với
>   stream riêng cho mỗi loại thảm hoạ (`STREAM_CALAMITY_PANDEMIC = 17`,
>   `STREAM_CALAMITY_WAR = 18`, `STREAM_CALAMITY_ECO = 19`, `STREAM_CALAMITY_TECH = 20`).
>   Lời gọi ở `engine.rs:695` truyền `world_seed` xuống. Giữ nguyên mọi ngưỡng.
> - `engine.rs:222` — `StdRng::from_entropy()` cấp cho rules DSL. Đổi chữ ký thành
>   `run_evaluate_rules(state_json: &str, dsl: &str, world_seed: u64)` và dùng
>   `StdRng::seed_from_u64(world_seed)`. Cập nhật lời gọi ở `transport_grpc.rs` và
>   `transport_http.rs`; thêm trường `world_seed` vào message `EvaluateRulesRequest` trong
>   proto (số hiệu field tiếp theo còn trống của message đó) và truyền từ Laravel như
>   Task 6 làm với `ProcessActorsSoaRequest`.
>
> Nguồn thứ tư đã bỏ sót — `history_tracker.rs` trong kernel — được xử lý riêng ở **Task 9**
> vì nó không thuộc crate này.

**Interfaces:**
- Consumes: `worldos_core::rng::{rng_signed, rng_bernoulli, STREAM_ACTOR_HUNGER_DRIFT, STREAM_ACTOR_ENERGY_DRIFT, STREAM_ACTOR_TECH_DISCOVERY, STREAM_BREED_MUTATION}`
- Produces:
  - proto: `ProcessActorsSoaRequest.world_seed` (field 26, `uint64`)
  - `run_process_actors_soa(tick: u64, world_seed: u64, ids: Vec<u64>, ...)` — tham số
    thứ hai là mới, mọi tham số còn lại giữ nguyên thứ tự
  - `TechnologyEngine::process_step(&self, world_seed: u64, tick: u64, actor_count: usize, trait_matrix: &[f32], current_tech_levels: &[f32], belief_alignments: &[f32], social_graph: &[SocialEdge], actor_ids: &[u64]) -> Vec<f32>`
  - `compute_trait_outputs(tick: u64, world_seed: u64, inputs: &ActorInputs, ...)` — tham số thứ hai là mới

- [ ] **Step 1: Viết test thất bại**

Thêm vào `#[cfg(test)] mod tests` cuối `engine/worldos-grpc/src/engine.rs`:

```rust
    /// Bộ tham số tối thiểu cho một actor, dùng chung cho các test tái lập.
    fn one_actor_args(world_seed: u64) -> (u64, u64, Vec<u64>, Vec<u32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>) {
        (
            10,                       // tick
            world_seed,
            vec![1],                  // ids
            vec![0],                  // zone_ids
            vec![0.5],                // hunger
            vec![0.5],                // energy
            vec![0.5],                // fear
            vec![0.5],                // trauma
            vec![0.5; 17],            // traits_matrix
        )
    }

    fn run_one(world_seed: u64) -> ProcessActorsSoaResponse {
        let (tick, seed, ids, zone_ids, hunger, energy, fear, trauma, traits) =
            one_actor_args(world_seed);
        run_process_actors_soa(
            tick, seed, ids, zone_ids, hunger, energy, fear, trauma,
            vec![0], vec![0], vec![0], traits, vec![0],
            vec![], vec!["Commoner".to_string()], vec![], vec![], vec![],
            vec![-1], vec![0.5], false, vec![], vec![], vec![], vec![], vec![],
        )
    }

    /// Bất biến trung tâm của P0 ở tầng actor: cùng seed → cùng kết quả.
    #[test]
    fn test_actor_processing_is_reproducible() {
        let a = run_one(4242);
        let b = run_one(4242);
        assert_eq!(a.outputs.len(), b.outputs.len());
        for (x, y) in a.outputs.iter().zip(b.outputs.iter()) {
            assert_eq!(x.new_hunger, y.new_hunger, "hunger không tái lập");
            assert_eq!(x.new_energy, y.new_energy, "energy không tái lập");
            assert_eq!(x.new_trauma, y.new_trauma, "trauma không tái lập");
        }
    }

    /// Seed khác phải cho drift khác.
    #[test]
    fn test_actor_processing_depends_on_seed() {
        let a = run_one(1);
        let b = run_one(2);
        let differs = a.outputs.iter().zip(b.outputs.iter()).any(|(x, y)| {
            x.new_hunger != y.new_hunger || x.new_energy != y.new_energy
        });
        assert!(differs, "đổi seed không đổi kết quả — seed chưa được dùng");
    }
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-grpc engine::tests::test_actor_processing 2>&1 | tail -20
```

Expected: FAIL khi biên dịch — `run_process_actors_soa` nhận 25 tham số, test truyền 26.

- [ ] **Step 3: Viết implementation tối thiểu**

**3a.** `engine/proto/worldos/simulation.proto` — thêm dòng cuối cùng của
`ProcessActorsSoaRequest` (ngay trước dấu `}` đóng, sau `actor_tech_levels = 25`):

```proto
    uint64 world_seed = 26;  // Seed tất định; 0 = chưa gán (engine sẽ dùng 0 làm seed).
```

**3b.** `engine/worldos-grpc/src/technology.rs` — thay chữ ký và thân `process_step`:

```rust
use crate::worldos::simulation::TechnologyDefinition;
use worldos_core::rng::{rng_bernoulli, STREAM_ACTOR_TECH_DISCOVERY};

pub struct TechnologyEngine {
    definitions: Vec<TechnologyDefinition>,
}

impl TechnologyEngine {
    pub fn new(definitions: Vec<TechnologyDefinition>) -> Self {
        Self { definitions }
    }

    /// Process technology discovery and propagation.
    ///
    /// `world_seed` + `tick` + `actor_ids` thay cho `rand::random` để giữ tính tái lập
    /// khi chạy song song bằng rayon.
    #[allow(clippy::too_many_arguments)]
    pub fn process_step(
        &self,
        world_seed: u64,
        tick: u64,
        actor_count: usize,
        trait_matrix: &[f32],
        current_tech_levels: &[f32],
        belief_alignments: &[f32],
        social_graph: &[crate::worldos::simulation::SocialEdge],
        actor_ids: &[u64],
    ) -> Vec<f32> {
        let tech_count = self.definitions.len();
        if tech_count == 0 {
            return vec![];
        }

        let mut new_tech_levels = current_tech_levels.to_vec();

        // 1. Discovery Phase
        for i in 0..actor_count {
            let logic = trait_matrix[i * 17 + 10];
            let intelligence = trait_matrix[i * 17 + 1];
            let actor_id = actor_ids.get(i).copied().unwrap_or(i as u64);

            for j in 0..tech_count {
                let current_lv = new_tech_levels[i * tech_count + j];
                if current_lv >= 1.0 {
                    continue;
                }

                let discovery_prob = (logic * 0.1 + intelligence * 0.05) * 0.01;
                let belief_boost = if belief_alignments.len() > i {
                    belief_alignments[i] * 0.2
                } else {
                    0.0
                };

                // entity trộn actor_id với chỉ số tech để hai tech không cùng nổ một lúc.
                let entity = actor_id
                    .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    .wrapping_add(j as u64);
                let p = (discovery_prob + belief_boost) as f64;
                if rng_bernoulli(world_seed, tick, entity, STREAM_ACTOR_TECH_DISCOVERY, p) {
                    new_tech_levels[i * tech_count + j] = (current_lv + 0.1).min(1.0);
                }
            }
        }

        // 2. Propagation Phase (Knowledge Spreads through Social Graph)
        for edge in social_graph {
            let src = edge.source_id as usize;
            let dst = edge.target_id as usize;

            if src < actor_count && dst < actor_count {
                for j in 0..tech_count {
                    let src_lv = new_tech_levels[src * tech_count + j];
                    let dst_lv = new_tech_levels[dst * tech_count + j];

                    if src_lv > dst_lv {
                        let spread = (src_lv - dst_lv) * edge.weight * 0.05;
                        new_tech_levels[dst * tech_count + j] = (dst_lv + spread).min(1.0);
                    }
                }
            }
        }

        new_tech_levels
    }

    /// Calculate aggregate effects of technology on actor parameters
    pub fn get_metabolism_multiplier(
        &self,
        actor_index: usize,
        tech_levels: &[f32],
        tech_count: usize,
    ) -> f32 {
        let mut multiplier = 1.0;
        for (j, tech) in self.definitions.iter().enumerate() {
            let lv = tech_levels[actor_index * tech_count + j];
            if lv > 0.1 && tech.effects_json.contains("metabolism_bonus") {
                multiplier -= lv * 0.05;
            }
        }
        multiplier.max(0.1)
    }
}
```

**3c.** `engine/worldos-grpc/src/engine.rs` — thêm import ở đầu file:

```rust
use worldos_core::rng::{
    rng_signed, STREAM_ACTOR_ENERGY_DRIFT, STREAM_ACTOR_HUNGER_DRIFT, STREAM_BREED_MUTATION,
};
```

Sửa chữ ký `compute_trait_outputs` (dòng 295) — thêm `world_seed` làm tham số thứ hai:

```rust
#[allow(clippy::too_many_arguments)]
fn compute_trait_outputs(
    tick: u64,
    world_seed: u64,
    inputs: &ActorInputs,
    h_delta: f32,
    _e_delta: f32,
    t_delta: f32,
    resource_delta: f32,
    fear_surge: f32,
    fear_mult: f32,
    _is_observed: bool,
) -> (Vec<AgentScar>, Vec<f32>, bool, f32, f32, f32) {
    let drift: f32 =
        rng_signed(world_seed, tick, inputs.id, STREAM_ACTOR_HUNGER_DRIFT) as f32 * 0.005;
```

(Phần còn lại của hàm giữ nguyên.)

Sửa chữ ký `run_process_actors_soa` (dòng 423) — thêm `world_seed` làm tham số thứ hai:

```rust
#[allow(clippy::too_many_arguments)]
pub fn run_process_actors_soa(
    tick: u64,
    world_seed: u64,
    ids: Vec<u64>,
    zone_ids: Vec<u32>,
    // … giữ nguyên toàn bộ tham số còn lại theo đúng thứ tự cũ
```

Sửa lời gọi `tech_engine.process_step` (dòng ~509):

```rust
    let new_tech_levels_matrix = tech_engine.process_step(
        world_seed,
        tick,
        count,
        &traits_matrix,
        &actor_tech_levels,
        &belief_alignments,
        &social_graph,
        &ids,
    );
```

Sửa khối `Breed` (dòng ~603) — bỏ `StdRng`, dùng `rng_signed`:

```rust
                "Breed" => {
                    if inputs.e_val > 0.8 && inputs.h_val < 0.2 {
                        e_delta -= 0.6;
                        let mut child_traits = inputs.actor_traits.clone();
                        for (idx, t) in child_traits.iter_mut().enumerate() {
                            let mut range = match idx {
                                5 | 6 => 0.04,
                                7 | 10 => 0.20,
                                _ => 0.10,
                            };
                            if is_observed {
                                range /= 2.0;
                            }
                            // entity trộn actor_id với chỉ số trait để 17 chiều
                            // không đột biến cùng hướng.
                            let entity = inputs
                                .id
                                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                                .wrapping_add(idx as u64);
                            let mutation = rng_signed(
                                world_seed, tick, entity, STREAM_BREED_MUTATION,
                            ) as f32
                                * (range / 2.0);
                            *t = (*t + mutation).clamp(0.0, 1.0);
                        }
                        actor_spawned.push(NewActor {
                            parent_id: inputs.id,
                            zone_id: inputs.z_id,
                            archetype: inputs.archetype.clone(),
                            trait_vector: child_traits,
                        });
                    }
                },
```

Sửa lời gọi `compute_trait_outputs` (dòng ~637):

```rust
            let (scars, mutated_traits, traits_mutated, final_hunger, final_trauma, saga_fear) =
                compute_trait_outputs(
                    tick, world_seed, &inputs, h_delta, e_delta, t_delta, resource_delta,
                    fear_surge, fear_mult, is_observed,
                );
```

Sửa lời gọi `assemble_actor_outputs` (dòng ~645) — thay `rand::random` bằng `rng_signed`:

```rust
            let output = assemble_actor_outputs(
                i, &inputs, new_b_state, final_hunger, e_delta,
                rng_signed(world_seed, tick, inputs.id, STREAM_ACTOR_ENERGY_DRIFT) as f32 * 0.005,
                energy_bonus, final_trauma, resource_delta, &mutated_traits, traits_mutated,
                inputs.current_faction, current_loyalty, actor_new_beliefs,
                tech_count, &new_tech_levels_matrix, saga_fear,
            );
```

Nếu `use rand::...` / `use rand::rngs::StdRng` / `SeedableRng` không còn dùng ở đâu trong
file, xoá các dòng import đó.

**3d.** `engine/worldos-grpc/src/transport_grpc.rs` — trong `process_actors_soa` (dòng 168),
truyền field mới. Sau khi đọc `let req = request.into_inner();`, sửa lời gọi:

```rust
        let response = engine::run_process_actors_soa(
            req.tick as u64,
            req.world_seed,
            // … giữ nguyên các đối số còn lại
```

**3e.** `engine/worldos-grpc/src/transport_http.rs` — thêm `world_seed` vào struct
`ProcessActorsSoaHttpRequest`:

```rust
    #[serde(default)]
    pub world_seed: u64,
```

và truyền nó vào `engine::run_process_actors_soa` ở dòng 426 làm đối số thứ hai, ngay sau `tick`.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo build 2>&1 | tail -20
DC exec engine cargo test -p worldos-grpc 2>&1 | tail -20
DC exec engine cargo test 2>&1 | tail -20
```

Expected: build sạch (proto sinh lại code có `world_seed`); 2 test mới PASS; toàn workspace PASS.

- [ ] **Step 5: Commit**

```bash
git add engine/proto/worldos/simulation.proto engine/worldos-grpc/src/
git commit -m "feat(engine): thread world_seed through the actor SoA path

Adds ProcessActorsSoaRequest.world_seed (field 26) and replaces all three
rand::random call sites plus the Breed StdRng with counter-based rng().
The actor layer was the only non-reproducible part of the simulation; two
runs with identical input now produce identical output."
```

---

## Task 6: Luồng `world_seed` từ Laravel (phía PHP)

**Files:**
- Modify: `backend/app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php`
- Modify: `backend/app/Modules/Simulation/Services/Core/GrpcSimulationEngineClient.php:87-146`
- Modify: `backend/app/Modules/Simulation/Services/Core/HttpSimulationEngineClient.php:217+`
- Modify: `backend/app/Modules/Simulation/Services/Core/FfiActorEngine.php:17-30`
- Modify: `backend/app/Modules/Simulation/Core/Runtime/Kernel/AgentBatchProcessor.php:151`
- Modify: `backend/app/Modules/Simulation/Core/Runtime/Stages/VectorizedActorStage.php:74`
- Test: `backend/tests/Unit/Simulation/WorldSeedPropagationTest.php`

**Interfaces:**
- Consumes: `ProcessActorsSoaRequest.world_seed` (từ Task 5)
- Produces: `processActorsSoa(int $tick, int $worldSeed, array $ids, ...)` — `$worldSeed`
  là tham số thứ hai trên cả `SimulationEngineClientInterface`, `GrpcSimulationEngineClient`,
  `HttpSimulationEngineClient` và `FfiActorEngine`

- [ ] **Step 1: Viết test thất bại**

Tạo `backend/tests/Unit/Simulation/WorldSeedPropagationTest.php`:

```php
<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\Simulation\Services\Core\Grpc\GrpcRequestBuilder;
use Tests\TestCase;

final class WorldSeedPropagationTest extends TestCase
{
    public function test_request_builder_sets_world_seed(): void
    {
        $builder = app(GrpcRequestBuilder::class);

        $request = $builder->buildProcessActorsSoaRequest(
            tick: 10,
            worldSeed: 4242,
            ids: [1],
            zoneIds: [0],
            hunger: [0.5],
            energy: [0.5],
            fear: [0.5],
            trauma: [0.5],
            traitsMatrix: array_fill(0, 17, 0.5),
        );

        $this->assertSame(4242, (int) $request->getWorldSeed());
    }

    public function test_world_seed_defaults_to_zero_when_universe_has_none(): void
    {
        $builder = app(GrpcRequestBuilder::class);

        $request = $builder->buildProcessActorsSoaRequest(
            tick: 10,
            worldSeed: 0,
            ids: [1],
            zoneIds: [0],
            hunger: [0.5],
            energy: [0.5],
            fear: [0.5],
            trauma: [0.5],
            traitsMatrix: array_fill(0, 17, 0.5),
        );

        $this->assertSame(0, (int) $request->getWorldSeed());
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec backend php artisan test --filter=WorldSeedPropagationTest 2>&1 | tail -20
```

Expected: FAIL — `buildProcessActorsSoaRequest` chưa có tham số `worldSeed`, hoặc
`getWorldSeed()` chưa tồn tại trên class proto sinh ra.

Nếu class PHP sinh từ proto chưa được cập nhật, sinh lại trước:

```bash
DC exec backend bash -c "cd /var/www && protoc --php_out=... " # dùng đúng lệnh sinh proto của dự án
```

Tra lệnh sinh proto trong `DEVELOPER_GUIDE.md` hoặc `.github/workflows/`; nếu proto PHP
được commit sẵn trong repo thì cập nhật file sinh ra tương ứng.

- [ ] **Step 3: Viết implementation tối thiểu**

**3a.** `GrpcRequestBuilder.php` — thêm `int $worldSeed` làm tham số thứ hai của
`buildProcessActorsSoaRequest`, và trong thân hàm, sau khi khởi tạo `$request`:

```php
        $request->setWorldSeed($worldSeed);
```

**3b.** `App\Contracts\SimulationEngineClientInterface` (hoặc interface tương ứng mà
`GrpcSimulationEngineClient` và `HttpSimulationEngineClient` cùng implement) — thêm
`int $worldSeed` làm tham số thứ hai của `processActorsSoa`.

**3c.** `GrpcSimulationEngineClient.php:87` — thêm tham số và truyền tiếp:

```php
    public function processActorsSoa(
        int $tick,
        int $worldSeed,
        array $ids,
        // … giữ nguyên các tham số còn lại
    ): array {
        // …
        $request = $this->requestBuilder->buildProcessActorsSoaRequest(
            $tick,
            $worldSeed,
            $ids,
            // … giữ nguyên
        );
```

**3d.** `HttpSimulationEngineClient.php:217` — thêm tham số tương tự và đưa
`'world_seed' => $worldSeed` vào payload JSON gửi tới `/process-actors-soa`.

**3e.** `FfiActorEngine.php:17` — thêm tham số và truyền tiếp xuống `$this->client->processActorsSoa(...)`.

**3f.** `AgentBatchProcessor.php:151` và `VectorizedActorStage.php:74` — lấy seed từ
universe và truyền vào. Thêm ngay trước lời gọi:

```php
        $worldSeed = (int) ($universe->world->world_seed ?? 0);
```

rồi truyền `$worldSeed` làm đối số thứ hai của `processActorsSoa(...)`.

Nếu biến `$universe` không có sẵn ở scope đó, lấy từ tham số gần nhất mang universe
(kiểm tra chữ ký hàm bao quanh) — không tự tạo truy vấn DB mới trong vòng lặp tick.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec backend php artisan test --filter=WorldSeedPropagationTest 2>&1 | tail -20
DC exec backend php artisan test --testsuite=Unit 2>&1 | tail -20
DC exec backend vendor/bin/pint --test 2>&1 | tail -10
```

Expected: 2 test mới PASS; suite Unit không hồi quy; pint sạch.

- [ ] **Step 5: Commit**

```bash
git add backend/app/Modules/Simulation backend/tests/Unit/Simulation/WorldSeedPropagationTest.php
git commit -m "feat(backend): propagate world_seed to the actor SoA engine call

Threads the universe world seed from AgentBatchProcessor and
VectorizedActorStage down through FfiActorEngine and both engine clients
into ProcessActorsSoaRequest, so the Rust actor path can be deterministic."
```

---

## Task 7: Golden master

**Files:**
- Create: `engine/worldos-core/tests/golden_master.rs`

**Interfaces:**
- Consumes: `worldos_core::{cascade::tick_with_cascade, types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial}}`
- Produces: không có API mới; là lưới chắn hồi quy

Golden master chốt hash trạng thái sau 1000 tick. Bất kỳ thay đổi động lực học nào cũng
làm hash đổi — buộc người sửa phải cập nhật hằng số **và giải thích lý do trong commit**.

- [ ] **Step 1: Viết test thất bại**

Tạo `engine/worldos-core/tests/golden_master.rs`:

```rust
//! Golden master: chốt quỹ đạo mô phỏng cho một seed cố định.
//!
//! Khi test này đỏ, nghĩa là động lực học đã thay đổi. Đó không nhất thiết là lỗi —
//! nhưng BẮT BUỘC phải cập nhật hằng số dưới đây trong cùng commit gây ra thay đổi,
//! kèm một dòng giải thích vì sao. Golden master đổi mà không giải thích = reject.

use worldos_core::cascade::tick_with_cascade;
use worldos_core::types::{UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

/// FNV-1a 64-bit trên biểu diễn JSON của state — ổn định giữa các lần chạy
/// vì serde_json giữ nguyên thứ tự field của struct.
fn hash_state(state: &UniverseState) -> u64 {
    let json = serde_json::to_string(state).expect("state phải serialize được");
    json.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn build_world() -> WorldConfig {
    WorldConfig {
        world_id: 1,
        world_seed: Some(serde_json::json!(20260804u64)),
        origin: "golden".to_string(),
        ..Default::default()
    }
}

fn build_state() -> UniverseState {
    let mut s = UniverseState::new(1);
    for i in 0..5u32 {
        let mut z = ZoneState::new(100.0);
        z.entropy = 0.2 + i as f64 * 0.05;
        z.structured_mass = 40.0;
        z.population_proxy = 0.4;
        z.knowledge_frontier = 0.1;
        z.update_material_stress();
        s.zones.push(ZoneStateSerial { id: i, state: z, neighbors: vec![] });
    }
    // Vòng 5 đỉnh — mọi zone có đúng 2 láng giềng.
    for i in 0..5usize {
        s.zones[i].neighbors = vec![((i + 4) % 5) as u32, ((i + 1) % 5) as u32];
    }
    s
}

/// Chạy hai lần trong cùng tiến trình phải cho hash giống hệt.
#[test]
fn test_golden_master_is_self_consistent() {
    let run = || {
        let world = build_world();
        let mut state = build_state();
        for _ in 0..1000 {
            let idx = state.build_macro_index();
            tick_with_cascade(&mut state, &world, 4, Some(&idx));
        }
        hash_state(&state)
    };
    assert_eq!(run(), run(), "hai lần chạy cùng seed cho hash khác nhau");
}

/// Hash chốt. Cập nhật khi (và chỉ khi) động lực học thay đổi có chủ đích.
#[test]
fn test_golden_master_hash_is_pinned() {
    let world = build_world();
    let mut state = build_state();
    for _ in 0..1000 {
        let idx = state.build_macro_index();
        tick_with_cascade(&mut state, &world, 4, Some(&idx));
    }

    // NOTE: chạy `cargo test golden_master -- --nocapture` để lấy giá trị hiện tại.
    const EXPECTED_HASH: u64 = 0;

    let actual = hash_state(&state);
    assert_eq!(
        actual, EXPECTED_HASH,
        "\nGolden master đã đổi.\n  hash mới = {}\n\
         Nếu đây là thay đổi có chủ đích, cập nhật EXPECTED_HASH và ghi lý do vào commit.",
        actual
    );
}

/// Seed khác phải cho hash khác — xác nhận seed thực sự được dùng.
#[test]
fn test_different_seed_gives_different_hash() {
    let run = |seed: u64| {
        let world = WorldConfig {
            world_seed: Some(serde_json::json!(seed)),
            ..build_world()
        };
        let mut state = build_state();
        for _ in 0..1000 {
            let idx = state.build_macro_index();
            tick_with_cascade(&mut state, &world, 4, Some(&idx));
        }
        hash_state(&state)
    };
    assert_ne!(run(1), run(2), "hai seed cho cùng hash — seed không có tác dụng");
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec engine cargo test -p worldos-core --test golden_master 2>&1 | tail -25
```

Expected: `test_golden_master_is_self_consistent` PASS (đây là bằng chứng P0 đã hiệu lực);
`test_golden_master_hash_is_pinned` FAIL và **in ra hash thật** trong thông báo lỗi;
`test_different_seed_gives_different_hash` PASS.

- [ ] **Step 3: Viết implementation tối thiểu**

Chép giá trị `hash mới = …` từ output ở Step 2 vào hằng số:

```rust
    const EXPECTED_HASH: u64 = <dán giá trị in ra ở Step 2>;
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec engine cargo test -p worldos-core --test golden_master 2>&1 | tail -20
```

Expected: `test result: ok. 3 passed; 0 failed`

Chạy lại lần nữa để chắc chắn hash bền giữa các tiến trình:

```bash
DC exec engine cargo test -p worldos-core --test golden_master 2>&1 | tail -5
```

Expected: vẫn `ok. 3 passed`. Nếu lần chạy thứ hai đỏ, nghĩa là vẫn còn nguồn
không tất định — quay lại Task 5 và tìm `rand::random` còn sót.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/tests/golden_master.rs
git commit -m "test(engine): pin simulation trajectory with a golden master

Hashes universe state after 1000 ticks from a fixed seed. Any deliberate
dynamics change must update EXPECTED_HASH in the same commit with a reason."
```

---

## Task 8: Lưới chắn CI chống phi tất định

**Files:**
- Create: `.github/workflows/no-nondeterminism.yml`

**Interfaces:**
- Consumes: không có
- Produces: job CI `no-nondeterminism` chặn merge khi có API phi tất định trong kernel

- [ ] **Step 1: Viết test thất bại**

Tạo `.github/workflows/no-nondeterminism.yml`:

```yaml
name: no-nondeterminism

on:
  pull_request:
    paths:
      - 'engine/**'

jobs:
  guard:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Cấm API phi tất định trong đường chạy mô phỏng
        run: |
          set -euo pipefail

          # Loại trừ: thư mục test, file rng.rs (nơi định nghĩa nguyên thuỷ),
          # và build.rs (chạy lúc build, không ảnh hưởng state).
          PATTERN='rand::random|thread_rng|SystemTime::now|Instant::now'

          HITS=$(grep -rnE "$PATTERN" \
            --include='*.rs' \
            engine/worldos-core/src engine/worldos-grpc/src \
            | grep -v '/rng\.rs:' \
            | grep -v 'build\.rs:' \
            | grep -vE '^\S+:[0-9]+:\s*//' \
            || true)

          if [ -n "$HITS" ]; then
            echo "::error::Phát hiện API phi tất định trong kernel mô phỏng."
            echo "Dùng worldos_core::rng::{rng, rng_unit, rng_signed, rng_bernoulli} thay thế."
            echo "$HITS"
            exit 1
          fi

          echo "OK — không có nguồn phi tất định."
```

- [ ] **Step 2: Chạy check tại chỗ để xác nhận nó bắt được vi phạm**

Tạo tạm một vi phạm rồi chạy chính đoạn script trên:

```bash
echo 'fn tmp() -> f32 { rand::random::<f32>() }' >> engine/worldos-core/src/rng_guard_probe.rs
bash -c 'PATTERN="rand::random|thread_rng|SystemTime::now|Instant::now"; grep -rnE "$PATTERN" --include="*.rs" engine/worldos-core/src engine/worldos-grpc/src | grep -v "/rng\.rs:" | grep -v "build\.rs:" || echo "KHONG BAT DUOC"'
```

Expected: in ra dòng `engine/worldos-core/src/rng_guard_probe.rs:1: … rand::random …`
— tức lưới chắn hoạt động.

Dọn file thử:

```bash
rm engine/worldos-core/src/rng_guard_probe.rs
```

- [ ] **Step 3: Xác nhận repo hiện tại sạch**

```bash
bash -c 'PATTERN="rand::random|thread_rng|SystemTime::now|Instant::now"; grep -rnE "$PATTERN" --include="*.rs" engine/worldos-core/src engine/worldos-grpc/src | grep -v "/rng\.rs:" | grep -v "build\.rs:" || echo "SACH"'
```

Expected: `SACH`. Nếu còn dòng nào, đó là chỗ Task 5 bỏ sót — quay lại sửa trước khi đi tiếp.

- [ ] **Step 4: Chạy toàn bộ suite lần cuối**

```bash
DC exec engine cargo test 2>&1 | tail -20
DC exec backend php artisan test 2>&1 | tail -20
```

Expected: toàn bộ PASS.

- [ ] **Step 5: Commit**

```bash
git add .github/workflows/no-nondeterminism.yml
git commit -m "ci: block nondeterministic APIs in the simulation kernel

Fails the build when rand::random, thread_rng, SystemTime::now or
Instant::now appear under engine/*/src, excluding rng.rs itself."
```

---

## Nghiệm thu P0

Chạy toàn bộ checklist trước khi mở PR:

```bash
# 1. Toàn bộ test Rust
DC exec engine cargo test 2>&1 | tail -20

# 2. Golden master ổn định giữa hai tiến trình
DC exec engine cargo test -p worldos-core --test golden_master 2>&1 | tail -5
DC exec engine cargo test -p worldos-core --test golden_master 2>&1 | tail -5

# 3. Test PHP
DC exec backend php artisan test 2>&1 | tail -20
DC exec backend vendor/bin/pint --test 2>&1 | tail -5

# 4. Frontend không bị ảnh hưởng nhưng vẫn kiểm tra
DC exec frontend npm run check 2>&1 | tail -10

# 5. Lưới chắn phi tất định
bash -c 'grep -rnE "rand::random|thread_rng|SystemTime::now|Instant::now" --include="*.rs" engine/worldos-core/src engine/worldos-grpc/src | grep -v "/rng\.rs:" | grep -v "build\.rs:" || echo SACH'
```

**Điều kiện đạt:**

- [ ] Toàn bộ test Rust xanh, kể cả `test_tick_determinism` và `test_snapshot_reproducibility` cũ
- [ ] Golden master cho cùng hash qua hai lần chạy tiến trình riêng biệt
- [ ] Test PHP xanh, pint sạch
- [ ] `npm run check` sạch (P0 không đổi contract nên phải sạch nguyên trạng)
- [ ] Grep lưới chắn trả về `SACH`
- [ ] `.dev_status.md` đã cập nhật

**Kiểm chứng thủ công cuối** — chạy hai lần cùng seed qua API thật và so hash:

```bash
DC exec backend php artisan worldos:simulation-batch 1 --ticks=500 --chunk=500
DC exec backend php artisan tinker --execute="\$u=\App\Modules\World\Models\Universe::find(1); echo md5(json_encode(\$u->state_vector));"
# reset, chạy lại đúng seed đó, so md5 — phải giống hệt
```
