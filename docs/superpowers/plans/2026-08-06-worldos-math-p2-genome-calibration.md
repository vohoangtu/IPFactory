# WorldOS P2 — Hiệu chuẩn genome (sửa lại) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Sửa dạng hàm cân bằng entropy để hệ hết bão hoà ở trần, rồi chuyển `KernelGenome` từ
chỉnh tay sang hiệu chuẩn có mục tiêu bằng một vòng search 10 chiều.

**Architecture:** Ba giai đoạn có cổng. (I) Thống nhất nguồn chân lý genome rồi mở rộng 5→10
chiều với `serde default` = hằng cũ, chứng minh bằng golden master **không đổi**. (II) Đo lưới
`λ_base × κ` trước, rồi mới cài sink vô điều kiện tuyến tính và gỡ 3 test đang cách ly.
(III) Bộ đo chất lượng có trục thời gian → hàm mục tiêu `J` → search → chốt genome → UI so sánh.

**Tech Stack:** Rust (workspace `engine/`), PHP 8.3 + Laravel 13, Next.js 16 + TypeScript, protobuf.

**Spec:** `docs/superpowers/specs/2026-08-06-p2-genome-calibration-design.md`
**Thay thế:** `docs/superpowers/plans/2026-08-04-worldos-math-p2-genome-calibration.md`

---

## Global Constraints

Kế thừa `2026-08-04-worldos-math-roadmap.md` §1. Nhắc lại nguyên văn những mục ràng buộc task:

- **KHÔNG BAO GIỜ** chạy `composer`, `npm`, `cargo` trên máy host — mọi lệnh chạy trong container
- PHP giữ ở `^8.3` trong `composer.json` — không nâng cấp
- PHP: PSR-12, `declare(strict_types=1)`, lint bằng Pint **chỉ trên file đã chạm**
- TypeScript: strict mode, functional components
- Import feature chỉ qua public API `@/features/<name>`, không chạm internals
- Rust: trait index **luôn** dùng hằng trong `engine/worldos-core/src/agent.rs`
- Rust: test đặt inline trong `#[cfg(test)] mod tests` cuối file — theo pattern sẵn có
- Cấm `rand::random` / `thread_rng` / `SystemTime` / `Instant` trong đường chạy mô phỏng.
  Vòng search **được phép** dùng RNG có seed rõ ràng nhưng phải nằm trong `src/bin/` hoặc `tests/`
- **Mọi thay đổi động lực học phải re-baseline golden master trong cùng commit, kèm lý do**
- Breaking API in place: Rust → proto → Laravel DTO → FE types đi **cùng một PR**
- Commit message tiếng Anh, thân bài tiếng Việt được
- **KHÔNG** thêm trailer `Claude-Session:` vào commit; giữ `Co-Authored-By:`
- Kết thúc phiên: cập nhật `.dev_status.md` ở gốc repo

### Môi trường — máy này KHÔNG có Docker

Roadmap viết `DC exec <service> ...`. Máy hiện tại không có Docker; toolchain nằm trong container
Incus `ipfactory`, repo mount tại `/work`. Mọi lệnh trong plan này đã viết sẵn dạng đúng:

```bash
# Rust
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace'
# PHP
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test'
# Frontend  (--pool=threads BẮT BUỘC: pool forks crash trong Incus)
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run test -- --pool=threads'
```

Cargo ở `/root/.cargo/bin`, phải thêm vào `PATH` mỗi lệnh.

### Bất biến số phải giữ suốt plan

```
diffusion_rate × spread_max × ψ_max < 1        (ổn định lược đồ Euler cho khuếch tán, ψ_max = 2.5)
λ_base > ENTROPY_DRIFT_PER_TICK = 0.003        (điểm cân bằng entropy nằm trong (0,1))
```

Bất đẳng thức thứ nhất **đổi bản chất** ở plan này: `spread_max` trước đây là hằng `1.5`, nay là
chiều search thứ 8. Nên `diffusion_rate` và `param_spread` phải bị ràng buộc **ghép đôi**, không
phải độc lập từng cái. Task 8 có test riêng cho việc này.

---

## File Structure

**Tạo mới:**
- `engine/worldos-core/src/entropy_balance.rs` — dạng hàm cân bằng entropy, hàm thuần
- `engine/worldos-core/src/quality.rs` — bộ đo chất lượng quỹ đạo + hàm mục tiêu `J`
- `engine/worldos-core/src/bin/calibrate.rs` — vòng search 10 chiều
- `engine/worldos-core/tests/entropy_equilibrium_grid.rs` — cổng đo lưới `λ_base × κ` (Task 4)
- `backend/app/Modules/Simulation/Actions/CompareGenomesAction.php`
- `frontend/src/features/simulation/components/GenomeCompare.tsx`
- `frontend/src/features/simulation/__tests__/genomeCompare.test.tsx`
- `docs/superpowers/specs/2026-08-06-genome-calibration-results.md` (Task 9)

**Sửa (Rust):**
- `engine/worldos-core/src/types.rs:146-165` — `KernelGenome` +5 field
- `engine/worldos-core/src/lib.rs` — `pub mod entropy_balance;`, `pub mod quality;`
- `engine/worldos-core/src/zone_params.rs` — `ZoneParams` thêm `sink_rate`, `PARAM_SPREAD` từ genome
- `engine/worldos-core/src/systems/local_update.rs:59-61` — gọi `entropy_balance`, **bỏ sàn cứng**
- `engine/worldos-core/src/scar_ledger.rs:22,45` — `SCAR_DECAY_PER_TICK`/`MYTH_DECAY_PER_TICK` từ genome
- `engine/worldos-core/Cargo.toml` — `[[bin]] calibrate`
- `engine/worldos-core/tests/golden_master.rs` — re-baseline **đúng 4 lần** (Task 5, Task 9,
  Task 9b, Task 9b fix round 1). Kế hoạch viết "2 lần"; sửa ở vòng review cuối — xem bảng lý do
  từng lần trong §Điều kiện đạt ở cuối tài liệu.

**Sửa (hợp đồng):**
- `engine/proto/worldos/simulation.proto:70-76` — `KernelGenome` +5 field number
- `backend/app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php:61-68`
- `backend/app/Modules/Simulation/Services/Ecology/KernelMutationService.php:17-23,53`
- `backend/app/Modules/Simulation/routes/api.php` — endpoint so genome
- `backend/app/Modules/Simulation/Core/Supervisor/SnapshotManager.php` — `SCHEMA_VERSION` 2 → 3
- `frontend/src/shared/lib/schemaVersion.ts` + test — mô tả ranh giới 2→3
- `frontend/src/shared/types/api.ts` — `KernelGenome`, `GenomeComparison`
- `frontend/src/features/simulation/index.ts` — export `GenomeCompare`

---

## Task 1: Một nguồn chân lý cho genome mặc định

**Files:**
- Create: `backend/tests/Unit/Simulation/GenomeDefaultParityTest.php`
- Modify: `backend/app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php:61-68`
- Modify: `backend/app/Modules/Simulation/Services/Ecology/KernelMutationService.php:17-23`

**Interfaces:**
- Produces: `KernelMutationService::DEFAULT_GENOME` (hằng public, nguồn chân lý phía PHP)

Genome mặc định hiện tồn tại ở **ba** nơi và mâu thuẫn ở 3/5 field:

| Field | Rust `types.rs:154` | `GrpcRequestBuilder:63` | `KernelMutationService:17` |
|---|---|---|---|
| `diffusion_rate` | 0.05 | **0.1** | **0.1** |
| `entropy_coefficient` | 1.0 | 1.0 | 1.0 |
| `mutation_rate` | 0.05 | **0.01** | 0.05 |
| `attractor_gravity` | 1.0 | 1.0 | 1.0 |
| `complexity_bonus` | 1.0 | **0.5** | 1.0 |

Toàn bộ mục đích của P2 là hiệu chuẩn **một** genome rồi chốt làm mặc định. Với ba nguồn, Task 9
chỉ sửa được một trong ba và hai cái kia âm thầm ghi đè. Phải đóng trước mọi thứ khác.

Quyết định: **Rust là nguồn chân lý** (roadmap §2.1 — kernel là nguồn chân lý của động lực học).
PHP giữ một hằng duy nhất phản chiếu Rust, và có test khoá hai bên bằng nhau.

- [ ] **Step 1: Viết test thất bại**

Tạo `backend/tests/Unit/Simulation/GenomeDefaultParityTest.php`:

```php
<?php

declare(strict_types=1);

namespace Tests\Unit\Simulation;

use App\Modules\Simulation\Services\Ecology\KernelMutationService;
use Tests\TestCase;

/**
 * Khoá genome mặc định phía PHP bằng đúng `impl Default for KernelGenome`
 * trong engine/worldos-core/src/types.rs.
 *
 * Trước P2 có BA bộ mặc định mâu thuẫn (Rust, GrpcRequestBuilder, KernelMutationService),
 * lệch nhau ở diffusion_rate, mutation_rate và complexity_bonus. Hiệu chuẩn ở Task 9 chỉ
 * sửa được một nguồn, nên hai nguồn còn lại sẽ âm thầm ghi đè kết quả.
 */
final class GenomeDefaultParityTest extends TestCase
{
    /**
     * Đọc thẳng từ engine/worldos-core/src/types.rs — nếu Rust đổi mà PHP không đổi,
     * test này đỏ. Đó là mục đích của nó.
     */
    private const RUST_DEFAULTS = [
        'diffusion_rate' => 0.05,
        'entropy_coefficient' => 1.0,
        'mutation_rate' => 0.05,
        'attractor_gravity' => 1.0,
        'complexity_bonus' => 1.0,
    ];

    public function test_php_default_genome_matches_the_rust_kernel(): void
    {
        foreach (self::RUST_DEFAULTS as $key => $expected) {
            $this->assertArrayHasKey(
                $key,
                KernelMutationService::DEFAULT_GENOME,
                "DEFAULT_GENOME thiếu khoá {$key}"
            );
            $this->assertEqualsWithDelta(
                $expected,
                KernelMutationService::DEFAULT_GENOME[$key],
                1e-9,
                "{$key} lệch khỏi mặc định của kernel Rust"
            );
        }
    }

    public function test_there_is_exactly_one_php_source_of_default_genome(): void
    {
        $builder = file_get_contents(
            base_path('app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php')
        );

        $this->assertStringNotContainsString(
            '?? 0.1',
            $builder,
            'GrpcRequestBuilder vẫn tự đoán mặc định thay vì dùng KernelMutationService::DEFAULT_GENOME'
        );
        $this->assertStringContainsString(
            'KernelMutationService::DEFAULT_GENOME',
            $builder,
            'GrpcRequestBuilder phải lấy mặc định từ nguồn chân lý duy nhất'
        );
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test --filter=GenomeDefaultParityTest 2>&1 | tail -20'
```

Expected: FAIL — `DEFAULT_GENOME` chưa tồn tại (hiện là property `private`/mảng không tên), và
`GrpcRequestBuilder` vẫn chứa `?? 0.1`.

- [ ] **Step 3: Viết implementation tối thiểu**

Trong `KernelMutationService.php`, đổi mảng mặc định ở dòng 17-23 thành hằng public và sửa 3 giá
trị lệch cho khớp Rust:

```php
    /**
     * Nguồn chân lý DUY NHẤT của genome mặc định phía PHP.
     *
     * Phản chiếu `impl Default for KernelGenome` trong engine/worldos-core/src/types.rs.
     * GenomeDefaultParityTest khoá hai bên bằng nhau — sửa một bên mà quên bên kia thì test đỏ.
     */
    public const DEFAULT_GENOME = [
        'diffusion_rate' => 0.05,      // Tốc độ lan truyền các trường (Beta)
        'entropy_coefficient' => 1.0,  // Hệ số sinh entropy (Ec)
        'mutation_rate' => 0.05,       // Tỉ lệ đột biến của genome này (Mu)
        'attractor_gravity' => 1.0,    // Sức hút của các Attractor Fields
        'complexity_bonus' => 1.0,     // Hệ số thưởng cho tri thức/văn minh
    ];
```

Mọi chỗ trong file đang đọc mảng cũ phải trỏ sang `self::DEFAULT_GENOME`.

Trong `GrpcRequestBuilder.php`, thay khối dòng 61-68:

```php
        if (isset($worldConfig['genome'])) {
            $genome = new KernelGenome();
            // Mặc định lấy từ nguồn chân lý duy nhất, KHÔNG đoán tại chỗ. Trước đây khối này
            // tự đặt 0.1 / 0.01 / 0.5 — lệch với kernel Rust ở ba field, nên một genome thiếu
            // khoá sẽ chạy bằng tham số khác hẳn thứ engine coi là mặc định.
            $defaults = KernelMutationService::DEFAULT_GENOME;
            $genome->setDiffusionRate($worldConfig['genome']['diffusion_rate'] ?? $defaults['diffusion_rate']);
            $genome->setEntropyCoefficient($worldConfig['genome']['entropy_coefficient'] ?? $defaults['entropy_coefficient']);
            $genome->setMutationRate($worldConfig['genome']['mutation_rate'] ?? $defaults['mutation_rate']);
            $genome->setAttractorGravity($worldConfig['genome']['attractor_gravity'] ?? $defaults['attractor_gravity']);
            $genome->setComplexityBonus($worldConfig['genome']['complexity_bonus'] ?? $defaults['complexity_bonus']);
            $config->setGenome($genome);
```

Thêm `use App\Modules\Simulation\Services\Ecology\KernelMutationService;` vào đầu file nếu chưa có.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test --filter=GenomeDefaultParityTest 2>&1 | tail -15'
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test --testsuite=Unit 2>&1 | tail -5'
```

Expected: 2 test mới PASS. Unit suite giữ nguyên số pass/fail so với trước task (đo trước khi
sửa để có mốc so).

- [ ] **Step 5: Lint và commit**

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && vendor/bin/pint app/Modules/Simulation/Services/Ecology/KernelMutationService.php app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php tests/Unit/Simulation/GenomeDefaultParityTest.php'

git add backend/app/Modules/Simulation/Services/Ecology/KernelMutationService.php \
        backend/app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php \
        backend/tests/Unit/Simulation/GenomeDefaultParityTest.php
git commit -m "fix(backend): give the default genome a single source of truth

The default genome existed in three places that disagreed. Rust's
impl Default has diffusion_rate 0.05, mutation_rate 0.05 and
complexity_bonus 1.0; GrpcRequestBuilder guessed 0.1 / 0.01 / 0.5 inline and
KernelMutationService had a fourth opinion again. A universe whose genome was
missing a key therefore ran on parameters the engine does not consider default.

This blocks P2 directly: the whole point is to calibrate one genome and adopt
it, and with three sources the adoption step would fix one and be overwritten
by the other two.

Rust is the source of truth. PHP now mirrors it in one public constant and a
test locks the two together, so changing one side without the other goes red."
```

---

## Task 2: Mở rộng `KernelGenome` 5 → 10 chiều

**Files:**
- Modify: `engine/worldos-core/src/types.rs:146-165`

**Interfaces:**
- Produces: `KernelGenome` với 5 field mới, tất cả có `#[serde(default = "...")]`
  - `entropy_sink_rate: Fix` (λ_base), `entropy_order_coupling: Fix` (κ)
  - `param_spread: Fix`, `myth_decay_per_tick: Fix`, `scar_decay_per_tick: Fix`

Đây là task **chỉ mở hợp đồng**, chưa nối vào động lực học. Điều kiện nghiệm thu chính là
**golden master KHÔNG đổi** — đó là bằng chứng cơ chế `serde default` chặn được rủi ro R4 (vũ trụ
cũ thiếu field mới đổi quỹ đạo), kiểm trước khi có thứ gì khác đổi để lẫn tín hiệu.

Giá trị mặc định lấy **đúng bằng hằng hiện hành**, tra tại chỗ:
- `param_spread` ← `zone_params.rs:14` `PARAM_SPREAD = 0.5`
- `myth_decay_per_tick` ← `scar_ledger.rs:45` `MYTH_DECAY_PER_TICK = 0.995`
- `scar_decay_per_tick` ← `scar_ledger.rs:22` `SCAR_DECAY_PER_TICK = 0.995`
- `entropy_sink_rate` và `entropy_order_coupling` chưa có tiền lệ. Đặt `0.0` — **cả hai bằng 0
  nghĩa là sink tắt hoàn toàn**, tức hành vi y hệt hiện tại. Đây là lý do golden master không đổi.

- [ ] **Step 1: Viết test thất bại**

Thêm vào cuối `engine/worldos-core/src/types.rs`, trong `#[cfg(test)] mod tests` (tạo mới nếu
file chưa có):

```rust
#[cfg(test)]
mod genome_tests {
    use super::*;

    /// Mặc định của 5 chiều mới phải bằng ĐÚNG hằng chúng thay thế, nếu không
    /// mọi vũ trụ đang chạy đổi quỹ đạo ngay khi deploy.
    #[test]
    fn test_new_dimensions_default_to_the_constants_they_replace() {
        let g = KernelGenome::default();
        assert_eq!(g.param_spread, 0.5, "phải khớp zone_params.rs PARAM_SPREAD");
        assert_eq!(g.myth_decay_per_tick, 0.995, "phải khớp scar_ledger.rs MYTH_DECAY_PER_TICK");
        assert_eq!(g.scar_decay_per_tick, 0.995, "phải khớp scar_ledger.rs SCAR_DECAY_PER_TICK");
    }

    /// Sink tắt theo mặc định: đó là thứ giữ golden master không đổi ở task này.
    #[test]
    fn test_entropy_sink_is_off_by_default() {
        let g = KernelGenome::default();
        assert_eq!(g.entropy_sink_rate, 0.0);
        assert_eq!(g.entropy_order_coupling, 0.0);
    }

    /// HỒI QUY R4: state_vector cũ không có 5 khoá mới. Deserialise phải thành công
    /// và rơi về đúng mặc định, không phải lỗi hay 0.
    #[test]
    fn test_legacy_genome_json_deserialises_with_defaults() {
        let legacy = r#"{
            "diffusion_rate": 0.05,
            "entropy_coefficient": 1.0,
            "mutation_rate": 0.05,
            "attractor_gravity": 1.0,
            "complexity_bonus": 1.0
        }"#;
        let g: KernelGenome = serde_json::from_str(legacy).expect("genome cũ phải đọc được");
        assert_eq!(g.param_spread, 0.5);
        assert_eq!(g.myth_decay_per_tick, 0.995);
        assert_eq!(g.scar_decay_per_tick, 0.995);
        assert_eq!(g.entropy_sink_rate, 0.0);
        assert_eq!(g.entropy_order_coupling, 0.0);
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core genome_tests 2>&1 | tail -20'
```

Expected: FAIL biên dịch — `no field param_spread on type KernelGenome`.

- [ ] **Step 3: Viết implementation tối thiểu**

Thay khối `engine/worldos-core/src/types.rs:146-165`:

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KernelGenome {
    pub diffusion_rate: Fix,
    pub entropy_coefficient: Fix,
    pub mutation_rate: Fix,
    pub attractor_gravity: Fix,
    pub complexity_bonus: Fix,

    // --- P2: năm chiều mới ---
    // Mỗi field có serde default BẰNG ĐÚNG hằng nó thay thế, nên state_vector cũ
    // (không có các khoá này) deserialise ra hành vi y hệt trước đây.
    /// λ_base — tốc độ sink entropy vô điều kiện. 0.0 = tắt sink (hành vi tiền-P2).
    #[serde(default)]
    pub entropy_sink_rate: Fix,
    /// κ — mức tổ chức của zone khuếch đại sink bao nhiêu. 0.0 = không phụ thuộc tổ chức.
    #[serde(default)]
    pub entropy_order_coupling: Fix,
    /// Biên độ biến thiên tham số theo vùng. Trước P2 là hằng PARAM_SPREAD trong zone_params.rs.
    #[serde(default = "default_param_spread")]
    pub param_spread: Fix,
    /// Trước P2 là hằng MYTH_DECAY_PER_TICK trong scar_ledger.rs.
    #[serde(default = "default_myth_decay")]
    pub myth_decay_per_tick: Fix,
    /// Trước P2 là hằng SCAR_DECAY_PER_TICK trong scar_ledger.rs.
    #[serde(default = "default_scar_decay")]
    pub scar_decay_per_tick: Fix,
}

fn default_param_spread() -> Fix {
    0.5
}
fn default_myth_decay() -> Fix {
    0.995
}
fn default_scar_decay() -> Fix {
    0.995
}

impl Default for KernelGenome {
    fn default() -> Self {
        Self {
            diffusion_rate: 0.05,
            entropy_coefficient: 1.0,
            mutation_rate: 0.05,
            attractor_gravity: 1.0,
            complexity_bonus: 1.0,
            entropy_sink_rate: 0.0,
            entropy_order_coupling: 0.0,
            param_spread: default_param_spread(),
            myth_decay_per_tick: default_myth_decay(),
            scar_decay_per_tick: default_scar_decay(),
        }
    }
}
```

**Lưu ý biên dịch:** mọi chỗ khởi tạo `KernelGenome { .. }` bằng literal đầy đủ sẽ vỡ. Sửa bằng
cách thêm `..Default::default()` thay vì liệt kê 5 field mới ở từng chỗ. Tìm chúng bằng:

```bash
incus exec ipfactory -- sh -c 'cd /work/engine && grep -rn "KernelGenome {" --include=*.rs . | grep -v target'
```

- [ ] **Step 4: Chạy test để xác nhận pass — VÀ golden master không đổi**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core genome_tests 2>&1 | tail -15'
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace 2>&1 | grep -E "^test result"'
```

Expected: 3 test mới PASS. **Golden master PASS mà KHÔNG cần sửa `EXPECTED_HASH`.**

Nếu golden master đỏ ở task này: **dừng lại**. Nghĩa là một mặc định mới không khớp hằng cũ, hoặc
có chỗ khởi tạo genome bằng literal đã vô tình nhận giá trị khác. Tìm nguyên nhân trước khi đi
tiếp — đây chính là phép thử mà task này tồn tại để chạy.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/types.rs
git commit -m "feat(engine): widen KernelGenome to ten dimensions

The knobs that actually govern spatial diversity are compile-time constants,
so the calibration binary cannot vary them without recompiling per trial.
Genome is the parameter vector that is already threaded through the kernel and
persisted, so the five new dimensions live there: the entropy sink rate and its
order coupling (both new), plus param_spread, myth_decay_per_tick and
scar_decay_per_tick lifted from zone_params.rs and scar_ledger.rs.

Nothing is wired to the dynamics yet. Every new field carries a serde default
equal to the constant it replaces, and the two genuinely new ones default to
zero, which means the sink is off. Golden master is unchanged, and that is the
point of doing this as its own commit: it proves old state_vector rows without
these keys keep their exact trajectory before anything else starts moving."
```

---

## Task 3: Lan hợp đồng ra proto, PHP và frontend

**Files:**
- Modify: `engine/proto/worldos/simulation.proto:70-76`
- Modify: `backend/app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php`
- Modify: `backend/app/Modules/Simulation/Services/Ecology/KernelMutationService.php`
- Modify: `frontend/src/shared/types/api.ts`
- Modify: `backend/tests/Unit/Simulation/GenomeDefaultParityTest.php`

**Interfaces:**
- Consumes: `KernelGenome` 10 chiều từ Task 2
- Produces: type FE `KernelGenome` trong `shared/types/api.ts`

Roadmap §1 bắt buộc chuỗi Rust → proto → Laravel DTO → FE types đi cùng một PR. Task này đóng nốt
chuỗi. Field number proto mới **phải** là 6-10, không tái sử dụng số cũ.

- [ ] **Step 1: Viết test thất bại**

Mở rộng `GenomeDefaultParityTest::RUST_DEFAULTS` thành đủ 10 khoá và thêm test mới:

```php
    private const RUST_DEFAULTS = [
        'diffusion_rate' => 0.05,
        'entropy_coefficient' => 1.0,
        'mutation_rate' => 0.05,
        'attractor_gravity' => 1.0,
        'complexity_bonus' => 1.0,
        'entropy_sink_rate' => 0.0,
        'entropy_order_coupling' => 0.0,
        'param_spread' => 0.5,
        'myth_decay_per_tick' => 0.995,
        'scar_decay_per_tick' => 0.995,
    ];

    public function test_proto_declares_all_ten_genome_fields(): void
    {
        $proto = file_get_contents(base_path('../engine/proto/worldos/simulation.proto'));
        $start = strpos($proto, 'message KernelGenome {');
        $this->assertNotFalse($start, 'không tìm thấy message KernelGenome trong proto');
        $body = substr($proto, $start, strpos($proto, '}', $start) - $start);

        foreach (array_keys(self::RUST_DEFAULTS) as $field) {
            $this->assertStringContainsString(
                $field,
                $body,
                "proto KernelGenome thiếu field {$field} — hợp đồng lệch với kernel Rust"
            );
        }
    }
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test --filter=GenomeDefaultParityTest 2>&1 | tail -20'
```

Expected: FAIL — `DEFAULT_GENOME` thiếu 5 khoá mới, và proto chưa có 5 field mới.

- [ ] **Step 3: Viết implementation tối thiểu**

**a.** `engine/proto/worldos/simulation.proto`, thay `message KernelGenome`:

```protobuf
message KernelGenome {
  double diffusion_rate = 1;
  double entropy_coefficient = 2;
  double mutation_rate = 3;
  double attractor_gravity = 4;
  double complexity_bonus = 5;
  // P2: năm chiều mới. Field number 6-10 là MỚI, không tái dùng số đã nghỉ hưu.
  double entropy_sink_rate = 6;
  double entropy_order_coupling = 7;
  double param_spread = 8;
  double myth_decay_per_tick = 9;
  double scar_decay_per_tick = 10;
}
```

**b.** `KernelMutationService::DEFAULT_GENOME` thêm 5 khoá:

```php
    public const DEFAULT_GENOME = [
        'diffusion_rate' => 0.05,
        'entropy_coefficient' => 1.0,
        'mutation_rate' => 0.05,
        'attractor_gravity' => 1.0,
        'complexity_bonus' => 1.0,
        'entropy_sink_rate' => 0.0,
        'entropy_order_coupling' => 0.0,
        'param_spread' => 0.5,
        'myth_decay_per_tick' => 0.995,
        'scar_decay_per_tick' => 0.995,
    ];
```

`KernelMutationService::mutate()` lặp `foreach ($childGenome as $key => $value)` nên tự phủ field
mới. Nhưng khối clamp ở dòng ~53 đang đặc biệt hoá `['diffusion_rate', 'mutation_rate']` — thêm
`'param_spread'` vào danh sách đó, vì nó cũng phải nằm trong `[0, 1]` và tham gia bất đẳng thức
ổn định Euler.

**c.** `GrpcRequestBuilder` thêm 5 setter, cùng mẫu như 5 cái cũ:

```php
            $genome->setEntropySinkRate($worldConfig['genome']['entropy_sink_rate'] ?? $defaults['entropy_sink_rate']);
            $genome->setEntropyOrderCoupling($worldConfig['genome']['entropy_order_coupling'] ?? $defaults['entropy_order_coupling']);
            $genome->setParamSpread($worldConfig['genome']['param_spread'] ?? $defaults['param_spread']);
            $genome->setMythDecayPerTick($worldConfig['genome']['myth_decay_per_tick'] ?? $defaults['myth_decay_per_tick']);
            $genome->setScarDecayPerTick($worldConfig['genome']['scar_decay_per_tick'] ?? $defaults['scar_decay_per_tick']);
```

**d.** Sinh lại lớp protobuf PHP (`app/Protogen`). P0 đã ghi nhận cây này từng bị stale và gây
`Class not found`; đừng sửa tay:

```bash
incus exec ipfactory -- sh -c 'cd /work && protoc --php_out=backend/app/Protogen -I engine/proto engine/proto/worldos/simulation.proto'
```

**e.** `frontend/src/shared/types/api.ts` — hiện **không có** type genome nào. Thêm mới:

```typescript
/**
 * Vector tham số của một vũ trụ. Phản chiếu KernelGenome trong
 * engine/worldos-core/src/types.rs và message cùng tên trong simulation.proto.
 * Năm chiều cuối thêm ở P2 (hiệu chuẩn genome).
 */
export interface KernelGenome {
  diffusion_rate: number;
  entropy_coefficient: number;
  mutation_rate: number;
  attractor_gravity: number;
  complexity_bonus: number;
  entropy_sink_rate: number;
  entropy_order_coupling: number;
  param_spread: number;
  myth_decay_per_tick: number;
  scar_decay_per_tick: number;
}
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test --filter=GenomeDefaultParityTest 2>&1 | tail -15'
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace 2>&1 | grep -E "^test result"'
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run check 2>&1 | tail -10'
```

Expected: 3 test PHP PASS; Rust workspace giữ nguyên 143/0/3 và golden master **vẫn không đổi**;
`npm run check` sạch.

- [ ] **Step 5: Lint và commit**

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && vendor/bin/pint app/Modules/Simulation/Services/Ecology/KernelMutationService.php app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php'

git add engine/proto/worldos/simulation.proto backend/app/Protogen \
        backend/app/Modules/Simulation/Services/Ecology/KernelMutationService.php \
        backend/app/Modules/Simulation/Services/Core/Grpc/GrpcRequestBuilder.php \
        backend/tests/Unit/Simulation/GenomeDefaultParityTest.php \
        frontend/src/shared/types/api.ts
git commit -m "feat: carry the ten-dimension genome across the whole contract

Rust, proto, the PHP request builder and the frontend types move together in
one commit, per the roadmap rule that no tick may exist where proto and the
frontend disagree. Proto takes field numbers 6-10, none of them recycled.

The frontend had no genome type at all before this, so that part is additive
rather than breaking. KernelMutationService::mutate iterates the genome map so
it covers the new dimensions for free, but param_spread joins the clamped list
next to diffusion_rate: it is bounded in [0,1] and it participates in the Euler
stability inequality.

Protogen regenerated rather than hand-edited — P0 recorded that this tree had
gone stale and was one non-empty array away from a fatal Class not found."
```

---

## Task 4: Cổng đo — quét lưới `λ_base × κ`

**Files:**
- Create: `engine/worldos-core/tests/entropy_equilibrium_grid.rs`
- Create: `docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md`

**Interfaces:**
- Consumes: `KernelGenome` 10 chiều (Task 2)
- Produces: **không có API mới** — task này chỉ đo và ghi kết quả

Đây là cổng quan trọng nhất của plan. P1 đã thử dạng `k·x·H` và chỉ đo **hai điểm**
(`k = 0.03`, `k = 0.15`), thấy cả hai đều thoái hoá rồi kết luận không có cửa sổ ở giữa. Task này
quét lưới đầy đủ cho **dạng hàm mới** trước khi cài nó vào kernel.

Lập luận đại số ở spec §3.3 chỉ chặn `H` **khi cho trước `x`**. Nhưng `x` (`structured_mass`) có
động lực học riêng phụ thuộc ngược vào `H` (`local_update.rs:56` — `structured -= entropy * 0.02 *
structured`). Thứ phải chứng minh là hệ **ghép** `(H, x)` có điểm bất động nội. Đại số không trả
lời được; chỉ có đo.

**Nếu lưới cho thấy không có cửa sổ nội liên thông: DỪNG Ở TASK NÀY.** Ghi số đo, báo lại, thiết
kế lại dạng hàm. Không đi tiếp.

- [ ] **Step 1: Viết test thất bại**

Tạo `engine/worldos-core/tests/entropy_equilibrium_grid.rs`:

```rust
//! Cổng đo P2: hệ ghép (H, x) có điểm bất động nội trên dải λ_base × κ hay không.
//!
//! Chạy có in số:
//!   cargo test -p worldos-core --test entropy_equilibrium_grid -- --nocapture

use worldos_core::types::KernelGenome;

/// Mô phỏng rút gọn đúng hai phương trình ghép nhau trong local_update.rs,
/// tách khỏi phần còn lại của kernel để cô lập câu hỏi.
///
/// H' = H + drift - lambda(x) * H          (dạng hàm P2)
/// x' = x + base*extraction*0.1 - H*0.02*x (đúng local_update.rs:50-57)
fn settle(lambda_base: f64, kappa: f64, ticks: u64) -> (f64, f64) {
    const DRIFT: f64 = 0.003;
    const BASE: f64 = 100.0;

    let mut h = 0.5_f64;
    let mut x = 40.0_f64;

    for _ in 0..ticks {
        let order = (x / (BASE + 1e-6)).clamp(0.0, 1.0);
        let lambda = lambda_base * (1.0 + kappa * order);

        let extraction = (0.01_f64).min((BASE - x).max(0.0) / (BASE + 1e-6));
        let delta_structured = BASE * extraction * 0.1;

        let h_next = (h + DRIFT - lambda * h).clamp(0.0, 1.0);
        x = (x + delta_structured - h * 0.02 * x).max(0.0);
        h = h_next;
    }

    (h, x)
}

/// Một ô của lưới là "nội" nếu H dừng ở trong khoảng, không dính trần cũng không dính sàn.
fn is_interior(h: f64) -> bool {
    (0.02..=0.95).contains(&h)
}

#[test]
fn test_there_is_a_connected_interior_window_in_the_lambda_kappa_grid() {
    let lambdas: Vec<f64> = (0..12).map(|i| 0.004 + i as f64 * 0.001).collect();
    let kappas: Vec<f64> = (0..11).map(|i| i as f64 * 0.5).collect();

    let mut interior = 0usize;
    let mut total = 0usize;

    println!("lambda_base  kappa    H*        x*      interior");
    for &l in &lambdas {
        for &k in &kappas {
            let (h, x) = settle(l, k, 5000);
            total += 1;
            let ok = is_interior(h);
            if ok {
                interior += 1;
            }
            println!("{:>10.4} {:>7.2} {:>9.5} {:>8.3} {}", l, k, h, x, ok);
        }
    }

    println!("\nnội: {}/{} ô", interior, total);
    assert!(
        interior * 4 >= total,
        "chỉ {}/{} ô cho cân bằng nội — dải tham số không dùng được, DỪNG và thiết kế lại dạng hàm",
        interior,
        total
    );
}

/// Điều kiện then chốt cho test thứ ba của P1: zone tổ chức tốt phải dừng ở
/// entropy THẤP HƠN zone tồi, với cùng lambda_base.
#[test]
fn test_order_coupling_separates_organised_from_ragged() {
    let lambda = 0.008;
    let kappa = 3.0;

    // Zone "tồi": ép order về 0 bằng cách cho x xuất phát từ 0 và không tích luỹ.
    let (h_ragged, _) = settle_fixed_order(lambda, kappa, 0.0, 5000);
    let (h_organised, _) = settle_fixed_order(lambda, kappa, 1.0, 5000);

    println!("ragged H* = {:.6}, organised H* = {:.6}", h_ragged, h_organised);
    assert!(
        h_organised < h_ragged - 0.05,
        "tổ chức không kéo entropy xuống đủ: {} vs {}",
        h_organised,
        h_ragged
    );
}

/// Bản `settle` với `order` giữ cố định — cô lập ảnh hưởng của kappa khỏi động lực học của x.
fn settle_fixed_order(lambda_base: f64, kappa: f64, order: f64, ticks: u64) -> (f64, f64) {
    const DRIFT: f64 = 0.003;
    let lambda = lambda_base * (1.0 + kappa * order);
    let mut h = 0.5_f64;
    for _ in 0..ticks {
        h = (h + DRIFT - lambda * h).clamp(0.0, 1.0);
    }
    (h, order)
}

/// Bất biến bắt buộc: lambda_base phải lớn hơn drift, nếu không H* >= 1 và ta lại về trần.
#[test]
fn test_sink_rate_must_exceed_drift() {
    let g = KernelGenome::default();
    // Mặc định là 0.0 (sink tắt) nên bất biến này chỉ áp khi sink được bật.
    if g.entropy_sink_rate > 0.0 {
        assert!(
            g.entropy_sink_rate > 0.003,
            "entropy_sink_rate {} <= drift 0.003 → cân bằng nằm ngoài [0,1]",
            g.entropy_sink_rate
        );
    }
    // Và với mọi lambda dùng trong lưới, bất biến phải giữ.
    for i in 0..12 {
        let l = 0.004 + i as f64 * 0.001;
        assert!(l > 0.003, "lambda {} trong lưới vi phạm lambda > drift", l);
    }
}
```

- [ ] **Step 2: Chạy để lấy số**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core --test entropy_equilibrium_grid -- --nocapture 2>&1 | tail -150'
```

Expected: in ra lưới 12×11 = 132 ô. **Đọc số thật, đừng lướt qua.**

- [ ] **Step 3: Ghi kết quả đo**

Tạo `docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md` với:
- Lệnh đã chạy, đầy đủ tham số
- Bảng lưới đầy đủ (dán nguyên `--nocapture`)
- Cửa sổ nội tìm được: dải `λ_base` và `κ` nào cho `H*` trong `[0.02, 0.95]`
- Khoảng cách tổ chức/tồi đo được ở `test_order_coupling_separates_organised_from_ragged`
- **Kết luận: đi tiếp hay dừng lại.** Nếu dừng, ghi rõ chế độ hỏng quan sát được

Cận cho `BOUNDS` của Task 8 lấy **từ bảng này**, không đoán.

- [ ] **Step 4: Cổng quyết định**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace 2>&1 | grep -E "^test result"'
```

Expected: 3 test mới PASS, golden master **không đổi** (task này không chạm kernel).

**Nếu `test_there_is_a_connected_interior_window_in_the_lambda_kappa_grid` ĐỎ:** dừng plan tại
đây, báo lại kèm bảng số. Không sửa ngưỡng `interior * 4 >= total` cho dễ đạt — đó là làm giả kết
quả, đúng thứ P1 từ chối làm với `PARAM_SPREAD`.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/tests/entropy_equilibrium_grid.rs docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md
git commit -m "test(engine): measure the coupled (H,x) fixed point before changing the kernel

P1 tried a dissipation term k*x*H, measured exactly two coefficients, found
both degenerate and concluded there was no window between them. That
conclusion was right for that functional form, but two points are not a map.

This sweeps a 12x11 grid over the P2 form's two parameters and records where
the coupled system settles. The algebra in the spec only bounds H for a GIVEN
x; x has its own dynamics that depend back on H, so whether the coupled pair
has an interior fixed point is a question only measurement answers.

No kernel code changes here on purpose. If the grid had shown no connected
interior window this is where the plan stops and the form gets redesigned,
which is the failure mode P1 discovered too late."
```

---

## Task 5: Cài `entropy_balance.rs` và gỡ ba test cách ly

**Files:**
- Create: `engine/worldos-core/src/entropy_balance.rs`
- Modify: `engine/worldos-core/src/lib.rs`
- Modify: `engine/worldos-core/src/zone_params.rs`
- Modify: `engine/worldos-core/src/systems/local_update.rs:59-61`
- Modify: `engine/worldos-core/src/scar_ledger.rs:22,45`
- Modify: `engine/worldos-core/tests/heterogeneity.rs`
- Modify: `engine/worldos-core/tests/golden_master.rs`

**Interfaces:**
- Consumes: `KernelGenome` 10 chiều, `ZoneParams`
- Produces:
  - `pub fn entropy_balance::sink_rate(zp: &ZoneParams, order: f64) -> f64`
  - `pub fn entropy_balance::next_entropy(current: f64, sink_rate: f64, drift: f64) -> f64`
  - `ZoneParams` thêm field `pub sink_rate: f64`

Giá trị mặc định của `entropy_sink_rate` sau task này **không còn là 0.0** — lấy từ cửa sổ nội đo
ở Task 4. Đó là lý do golden master đổi.

- [ ] **Step 1: Viết test thất bại**

Tạo `engine/worldos-core/src/entropy_balance.rs`, phần test:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::KernelGenome;
    use crate::zone_params::ZoneParams;

    fn genome_with_sink(lambda: f64, kappa: f64) -> KernelGenome {
        KernelGenome {
            entropy_sink_rate: lambda,
            entropy_order_coupling: kappa,
            ..Default::default()
        }
    }

    /// Cân bằng đóng dạng: H* = drift / lambda. Kiểm bằng cách chạy tới hội tụ.
    #[test]
    fn test_equilibrium_matches_the_closed_form() {
        let lambda = 0.01;
        let drift = 0.003;
        let mut h = 0.5;
        for _ in 0..5000 {
            h = next_entropy(h, lambda, drift);
        }
        let expected = drift / lambda;
        assert!(
            (h - expected).abs() < 1e-6,
            "H* = {} lệch khỏi dạng đóng {}",
            h,
            expected
        );
    }

    /// Entropy luôn nằm trong [0, 1] với mọi đầu vào, kể cả vô lý.
    #[test]
    fn test_entropy_stays_bounded_for_extreme_inputs() {
        for &(h, lambda) in &[(0.0, 0.0), (1.0, 10.0), (0.5, -1.0), (2.0, 0.01)] {
            let out = next_entropy(h, lambda, 0.003);
            assert!(
                (0.0..=1.0).contains(&out),
                "next_entropy({}, {}) = {} ngoài [0,1]",
                h,
                lambda,
                out
            );
        }
    }

    /// order cao → sink mạnh hơn → cân bằng thấp hơn. Đây là thứ gánh
    /// test_entropy_separates_organised_from_ragged_zones.
    #[test]
    fn test_more_order_gives_a_stronger_sink() {
        let g = genome_with_sink(0.008, 3.0);
        let zp = ZoneParams::derive(&g, 42, 0);
        assert!(
            sink_rate(&zp, 1.0) > sink_rate(&zp, 0.0),
            "kappa không làm tổ chức tăng sink"
        );
    }

    /// order bị clamp: structured_mass vượt base_mass không làm sink phân kỳ.
    /// Đây chính là cận chính xác thay cho tanh — xem spec §3.3.
    #[test]
    fn test_sink_rate_is_bounded_however_large_order_gets() {
        let g = genome_with_sink(0.008, 3.0);
        let zp = ZoneParams::derive(&g, 42, 0);
        let ceiling = zp.sink_rate * (1.0 + g.entropy_order_coupling);
        for order in [0.0, 0.5, 1.0, 5.0, 1e6] {
            let r = sink_rate(&zp, order);
            assert!(
                r <= ceiling + 1e-12,
                "order {} cho sink {} vượt trần {}",
                order,
                r,
                ceiling
            );
        }
    }

    /// Sink tắt (lambda = 0) phải giữ nguyên hành vi cũ: chỉ có drift.
    #[test]
    fn test_zero_sink_rate_reproduces_pure_drift() {
        let h = next_entropy(0.5, 0.0, 0.003);
        assert!((h - 0.503).abs() < 1e-12, "sink tắt mà entropy vẫn đổi khác: {}", h);
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core entropy_balance 2>&1 | tail -20'
```

Expected: FAIL biên dịch — `cannot find function next_entropy in this scope`.

- [ ] **Step 3: Viết implementation tối thiểu**

**a.** Chèn vào đầu `engine/worldos-core/src/entropy_balance.rs`:

```rust
//! Cân bằng entropy của một zone.
//!
//! Trước P2, entropy có ĐÚNG MỘT nguồn vô điều kiện (`ENTROPY_DRIFT_PER_TICK = +0.003`,
//! `systems/local_update.rs:59`) và MỌI sink đều có điều kiện (Ruler macro-agent, boost
//! bùng nổ trí tuệ, hệ số `order` của vật liệu). Zone không có Ruler chỉ đi lên:
//! `+0.003 × 2000 = +6.0` trên thang `[0,1]`, nên nó ghim ở trần 1.0 từ khoảng tick 330.
//!
//! P1 đã thử một số hạng tiêu tán `k·x·H` và ĐO được hai chế độ, cả hai thoái hoá:
//! `k = 0.03` ghim 0.9985, `k = 0.15` sụp về sàn 0.008. Không có cửa sổ ở giữa vì `k·x·H`
//! tuyến tính theo `x` nên không có gì chặn nó khi `x` tăng.
//!
//! Dạng ở đây khác ở chỗ `order` bị **clamp vào `[0,1]`**, nên với mọi giá trị
//! `structured_mass` có thể xảy ra:
//!
//! ```text
//! λᵢ  ∈ [λ_base ,  λ_base·(1 + κ)]
//! H*ᵢ ∈ [drift/(λ_base·(1+κ)) ,  drift/λ_base]
//! ```
//!
//! Cả hai đầu đều nội miễn `λ_base > drift`. Đó là cận chính xác, không phải quan sát.
//! Lưới đo hệ ghép `(H, x)`: docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md

use crate::zone_params::ZoneParams;

/// Mức tổ chức của zone, chuẩn hoá và clamp vào `[0,1]`.
///
/// Clamp là thứ chặn loop gain — bỏ nó đi là quay lại đúng chế độ hỏng của P1.
pub fn order_of(structured_mass: f64, base_mass: f64) -> f64 {
    (structured_mass / (base_mass + 1e-6)).clamp(0.0, 1.0)
}

/// Tốc độ sink hiệu dụng của một zone: `λ_base · (1 + κ · order)`.
pub fn sink_rate(zp: &ZoneParams, order: f64) -> f64 {
    zp.sink_rate * (1.0 + zp.order_coupling * order.clamp(0.0, 1.0))
}

/// Một bước cân bằng: `H' = clamp(H + drift − λ·H, 0, 1)`.
///
/// KHÔNG có sàn cứng ở đây. `local_update.rs:61` từng ép
/// `entropy.max(ENTROPY_DRIFT_PER_TICK)` — đó chính là "sàn drift 0.008" mà chế độ
/// `k = 0.15` của P1 rơi vào, và nó che mất việc entropy đã sụp.
pub fn next_entropy(current: f64, sink_rate: f64, drift: f64) -> f64 {
    (current + drift - sink_rate * current).clamp(0.0, 1.0)
}
```

**b.** `engine/worldos-core/src/lib.rs` — thêm `pub mod entropy_balance;`

**c.** `engine/worldos-core/src/zone_params.rs` — `PARAM_SPREAD` lấy từ genome, thêm 2 field:

```rust
#[derive(Debug, Clone, Copy)]
pub struct ZoneParams {
    pub diffusion_rate: f64,
    pub entropy_coefficient: f64,
    /// λ_base của zone — tốc độ sink entropy nền, trước khi nhân hệ số tổ chức.
    pub sink_rate: f64,
    /// κ — sao chép từ genome, không biến thiên theo vùng (biến thiên nằm ở λ_base).
    pub order_coupling: f64,
}

impl ZoneParams {
    pub fn derive(genome: &KernelGenome, world_seed: u64, zone_id: u32) -> Self {
        // tick = 0: tham số cố định suốt vòng đời vũ trụ, không trôi theo thời gian.
        let z = zone_id as u64;
        let spread = genome.param_spread;
        let m_diff = 1.0 + (rng_unit(world_seed, 0, z, STREAM_ZONE_PARAM) * 2.0 - 1.0) * spread;
        let m_ent = 1.0
            + (rng_unit(world_seed, 0, z.wrapping_add(1 << 32), STREAM_ZONE_PARAM) * 2.0 - 1.0)
                * spread;
        // Chiều thứ ba dùng offset entity khác hẳn hai chiều trên, cùng stream.
        let m_sink = 1.0
            + (rng_unit(world_seed, 0, z.wrapping_add(2 << 32), STREAM_ZONE_PARAM) * 2.0 - 1.0)
                * spread;

        Self {
            diffusion_rate: genome.diffusion_rate * m_diff,
            entropy_coefficient: genome.entropy_coefficient * m_ent,
            sink_rate: genome.entropy_sink_rate * m_sink,
            order_coupling: genome.entropy_order_coupling,
        }
    }
}
```

Xoá hằng `const PARAM_SPREAD: f64 = 0.5;` ở dòng 14 — giờ nó là `genome.param_spread`.

**d.** `engine/worldos-core/src/systems/local_update.rs`, thay hai dòng 59 và 61:

```rust
        // Cân bằng entropy: drift (nguồn) trừ sink vô điều kiện theo vùng.
        // Trước P2 chỉ có dòng cộng drift và một sàn cứng `.max(DRIFT)`; mọi sink đều có
        // điều kiện nên zone không có Ruler ghim ở trần 1.0 từ ~tick 330.
        // Xem engine/worldos-core/src/entropy_balance.rs
        let order = crate::entropy_balance::order_of(z.state.structured_mass, z.state.base_mass);
        let lambda = crate::entropy_balance::sink_rate(&zp, order);
        z.state.entropy = crate::entropy_balance::next_entropy(
            z.state.entropy,
            lambda,
            constants::ENTROPY_DRIFT_PER_TICK,
        );
```

`zp` đã có sẵn trong thân vòng lặp từ P1 Task 1 (`let zp = crate::zone_params::ZoneParams::derive(...)`).
Nếu nó được khai báo **sau** vị trí này, dời khai báo lên trên.

**e.** `engine/worldos-core/src/scar_ledger.rs` — hai hằng lấy từ genome. Đổi chữ ký hàm dùng
chúng để nhận `&KernelGenome`, thay `SCAR_DECAY_PER_TICK` → `genome.scar_decay_per_tick` và
`MYTH_DECAY_PER_TICK` → `genome.myth_decay_per_tick`. Giữ hai `const` cũ làm giá trị mặc định
được `types.rs` tham chiếu trong doc comment, nhưng đánh dấu deprecated bằng comment.

**f.** `engine/worldos-core/src/types.rs` — đổi mặc định `entropy_sink_rate` và
`entropy_order_coupling` từ `0.0` sang giá trị lấy từ Task 4.

**Quy tắc chọn, để không phải đoán:** lấy **tâm** của cửa sổ nội liên thông trong bảng
`docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md` — tức trung điểm của dải `λ_base`
có ô nội, và trung điểm của dải `κ` thoả `test_order_coupling_separates_organised_from_ragged`.
Tâm chứ không phải mép: mép là chỗ một thay đổi nhỏ đẩy hệ ra khỏi chế độ dùng được, đúng thứ
P1 gọi là "knife edge". Ghi giá trị đã chọn và lý do vào commit.

Cập nhật luôn `genome_tests::test_entropy_sink_is_off_by_default` thành giá trị mới và đổi tên
test cho đúng nghĩa: `test_entropy_sink_defaults_to_the_measured_window`.

**g.** `engine/worldos-core/tests/heterogeneity.rs` — xoá thuộc tính `#[ignore = "..."]`.

**h.** `engine/worldos-core/src/systems/local_update.rs` — xoá `#[ignore = "..."]` ở dòng 326 và 347.

- [ ] **Step 4: Viết test không-đóng-băng (rủi ro R1)**

Thêm vào cuối `engine/worldos-core/tests/heterogeneity.rs`:

```rust
/// R1: tiêu chí đa dạng KHÔNG GIAN có thể bị lách bằng một thế giới đóng băng —
/// mỗi zone ngồi im ở một H* khác nhau thì variance vẫn > 0.05 mà không có gì xảy ra.
/// Test này đo trục THỜI GIAN: entropy trong từng zone phải còn biến động.
#[test]
fn test_zones_are_not_frozen_at_their_equilibrium() {
    let world = WorldConfig {
        world_id: 1,
        world_seed: Some(serde_json::json!(7u64)),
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

    // Bỏ qua 500 tick đầu để hệ về gần cân bằng, rồi mới đo biến động.
    for _ in 0..500 {
        let idx = state.build_macro_index();
        tick_with_cascade(&mut state, &world, 4, Some(&idx));
    }

    let mut series: Vec<Vec<f64>> = vec![Vec::new(); 8];
    for _ in 0..1500 {
        let idx = state.build_macro_index();
        tick_with_cascade(&mut state, &world, 4, Some(&idx));
        for (i, z) in state.zones.iter().enumerate() {
            series[i].push(z.state.entropy);
        }
    }

    let temporal: Vec<f64> = series.iter().map(|s| variance(s)).collect();
    let mean_temporal = temporal.iter().sum::<f64>() / temporal.len() as f64;
    println!("phương sai theo thời gian mỗi zone: {:?}", temporal);

    assert!(
        mean_temporal > 1e-5,
        "entropy đóng băng ở cân bằng (var thời gian trung bình = {:.3e}) — \
         thế giới đạt tiêu chí không gian mà không còn gì xảy ra",
        mean_temporal
    );
}
```

- [ ] **Step 5: Chạy test, re-baseline golden master #1**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core entropy_balance 2>&1 | tail -15'
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core --test heterogeneity -- --nocapture 2>&1 | tail -25'
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace 2>&1 | grep -E "^test result"'
```

Expected:
- 5 test `entropy_balance` PASS
- `test_zone_entropy_stays_heterogeneous_across_seeds` PASS với **≥8/10 seed**
- `test_zones_are_not_frozen_at_their_equilibrium` PASS
- `test_entropy_does_not_saturate_without_rulers` và
  `test_entropy_separates_organised_from_ragged_zones` PASS
- Workspace: **0 ignored** (trước là 3)
- Golden master ĐỎ → cập nhật `EXPECTED_HASH` bằng giá trị `actual` trong thông báo lỗi, chạy lại
  tới xanh

**Bite-check bắt buộc trước khi commit.** P0 đã có hai test *không thể đỏ* lọt qua vì bỏ bước này.
Xoá hẳn lời gọi `next_entropy` trong `local_update.rs` (khôi phục hai dòng cũ), chạy lại, xác nhận
ba test P1 đỏ **thật**, rồi khôi phục:

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core --test heterogeneity 2>&1 | tail -10'
```

- [ ] **Step 6: Commit**

```bash
git add engine/worldos-core/src/entropy_balance.rs engine/worldos-core/src/lib.rs \
        engine/worldos-core/src/zone_params.rs engine/worldos-core/src/systems/local_update.rs \
        engine/worldos-core/src/scar_ledger.rs engine/worldos-core/src/types.rs \
        engine/worldos-core/tests/heterogeneity.rs engine/worldos-core/tests/golden_master.rs
git commit -m "feat(engine): give entropy an unconditional sink, and un-quarantine P1's criterion

Entropy had exactly one unconditional source, +0.003 a tick, and every sink was
conditional on something a zone might not have. A zone with no Ruler only ever
went up, so it pinned at the clamp ceiling from around tick 330 and spatial
variance was not merely small but exactly zero.

P1 tried k*x*H and measured two degenerate regimes with no window between them.
The difference here is that order is clamped to [0,1], so lambda is bounded in
[lambda_base, lambda_base*(1+kappa)] and the equilibrium drift/lambda is bounded
with it — an exact bound rather than a coefficient that happened to work. The
coupled (H,x) fixed point was measured on a grid before any of this was written.

The hard floor at local_update.rs:61 is gone. It was clamping entropy up to the
drift value, which is the 0.008 floor P1's k=0.15 regime landed on, and it hid
the collapse rather than preventing it.

P1's three quarantined tests are un-ignored and pass; the workspace has zero
ignored tests for the second time in its history. A fourth test is added
alongside them, not replacing them: the existing criterion measures spatial
variance only, so a frozen world with a different constant per zone would pass
it while nothing happens. The new one measures variance over time.

Golden master rebaselined: the entropy sink is on by default now."
```

---

## Task 5b: Đánh dấu ranh giới ngữ nghĩa entropy trong snapshot

**Files:**
- Modify: `backend/app/Modules/Simulation/Core/Supervisor/SnapshotManager.php`
- Modify: `frontend/src/shared/lib/schemaVersion.ts`
- Modify: `frontend/src/shared/lib/__tests__/schemaVersion.test.ts`
- Modify: `backend/tests/Unit/Simulation/` (test khoá hằng, tên file theo test có sẵn của P3)

**Interfaces:**
- Consumes: `SnapshotManager::SCHEMA_VERSION` (P3 đặt, hiện `= 2`)
- Produces: `SCHEMA_VERSION = 3`

Task 5 vừa đổi **ngữ nghĩa** của `entropy`: giá trị cũ trong `universe_snapshots.state_vector`
sinh ra dưới luật "ghim 1.0", giá trị mới ngồi ở `H* = drift/λ` (~0.2–0.6). Biểu đồ lịch sử bắc
qua ranh giới sẽ có một bậc nhảy, y hệt tình huống `civ_fields` của P3.

P3 đã dựng sẵn toàn bộ cơ chế cho đúng việc này — cột `universe_snapshots.schema_version`, hằng
`SnapshotManager::SCHEMA_VERSION`, helper FE `schemaVersion.ts` và dải cảnh báo ở `SnapshotPanel`.
Task này **dùng lại**, không làm mới. Không backfill, theo quyết định roadmap §2.4.

Đây là task riêng chứ không gộp vào Task 5 vì nó chạm PHP + FE, còn Task 5 thuần Rust — hai
phạm vi review khác nhau.

- [ ] **Step 1: Viết test thất bại**

Sửa test có sẵn của P3 để khẳng định hằng đã lên 3. Tìm nó trước:

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && grep -rn "SCHEMA_VERSION" tests/ app/'
incus exec ipfactory -- sh -c 'cd /work/frontend && grep -rn "SCHEMA_VERSION\|schemaVersion" src/shared/lib/'
```

Trong test PHP tương ứng, đổi giá trị kỳ vọng `2` → `3` và thêm:

```php
    public function test_schema_version_three_marks_the_entropy_semantics_change(): void
    {
        $this->assertSame(
            3,
            SnapshotManager::SCHEMA_VERSION,
            'P2 đổi ngữ nghĩa entropy (trần 1.0 → cân bằng drift/lambda); '
            .'snapshot mới phải phân biệt được với snapshot cũ'
        );
    }
```

Trong `frontend/src/shared/lib/__tests__/schemaVersion.test.ts`, thêm case cho ranh giới 2→3
theo đúng mẫu case 1→2 đã có.

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test --filter=SCHEMA_VERSION 2>&1 | tail -15'
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run test -- --pool=threads src/shared/lib/__tests__/schemaVersion.test.ts 2>&1 | tail -15'
```

Expected: FAIL — hằng vẫn là 2 ở cả hai phía.

- [ ] **Step 3: Viết implementation tối thiểu**

`SnapshotManager.php`:

```php
    /**
     * 1 = tiền-P3.
     * 2 = P3: civ_fields là đại lượng phái sinh, không còn decay.
     * 3 = P2: entropy có sink vô điều kiện. Trước đó mọi zone ghim ở trần 1.0 từ ~tick 330;
     *     giờ nó ngồi ở cân bằng drift/lambda. Biểu đồ bắc qua ranh giới này có bậc nhảy.
     */
    public const SCHEMA_VERSION = 3;
```

`frontend/src/shared/lib/schemaVersion.ts` — mở rộng bảng mô tả ranh giới theo đúng cấu trúc P3
đã dùng cho 1→2, thêm mục 2→3 với thông điệp về entropy.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test --testsuite=Unit 2>&1 | tail -5'
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run test -- --pool=threads 2>&1 | grep -E "Test Files|Tests "'
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run check 2>&1 | tail -5'
```

Expected: test mới PASS, không hồi quy, `check` sạch.

- [ ] **Step 5: Lint và commit**

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && vendor/bin/pint app/Modules/Simulation/Core/Supervisor/SnapshotManager.php'

git add backend/app/Modules/Simulation/Core/Supervisor/SnapshotManager.php backend/tests \
        frontend/src/shared/lib/schemaVersion.ts frontend/src/shared/lib/__tests__/schemaVersion.test.ts
git commit -m "feat: mark the entropy semantics boundary with schema_version 3

Task 5 changed what entropy means. Old snapshots were written when every zone
pinned at the clamp ceiling from around tick 330; new ones sit at the
drift/lambda equilibrium. A history chart spanning the boundary shows a step
that is real data, not a bug, and readers need to be told which it is.

P3 already built this machinery for exactly this situation when civ_fields
changed semantics — the column, the constant, the frontend helper and the
warning band. This reuses all of it and adds one boundary description. No
backfill, per the roadmap decision: rewriting 10k+ JSON rows costs more than it
returns, and the old rows came from a pre-P0 RNG that is not reproducible
anyway."
```

---

## Task 6: Bộ đo chất lượng quỹ đạo

**Files:**
- Create: `engine/worldos-core/src/quality.rs`
- Modify: `engine/worldos-core/src/lib.rs`

**Interfaces:**
- Consumes: `UniverseState`, `WorldConfig`, `crate::cascade::{SimEvent, tick_with_cascade}`
- Produces:
  - `pub struct TrajectoryQuality { pub zone_diversity: f64, pub temporal_variance: f64, pub event_density: f64, pub phase_entropy: f64, pub collapsed_to_uniform: bool, pub final_tick: u64 }`
  - `pub fn measure(state: &mut UniverseState, world: &WorldConfig, ticks: u64) -> TrajectoryQuality`

Khác plan P2 cũ ở hai chỗ: `zone_diversity` thêm `myth_belief` (trường duy nhất P1 chứng minh có
biến thiên không gian thật, 0.013–0.026), và `temporal_variance` là **chỉ số mới** — thứ duy nhất
bắt được thế giới đóng băng (R1).

- [ ] **Step 1: Viết test thất bại**

Tạo `engine/worldos-core/src/quality.rs`, phần test:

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

    /// R1: một quỹ đạo đóng băng phải cho temporal_variance ~0, kể cả khi
    /// zone_diversity cao. Dựng bằng cách không chạy tick nào.
    #[test]
    fn test_frozen_trajectory_has_zero_temporal_variance() {
        let (mut s, w) = ring(4, 9);
        let q = measure(&mut s, &w, 1);
        assert!(
            q.temporal_variance < 1e-12,
            "một tick duy nhất không thể có biến động thời gian: {}",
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
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core quality 2>&1 | tail -20'
```

Expected: FAIL biên dịch — `cannot find function measure in this scope`.

- [ ] **Step 3: Viết implementation tối thiểu**

Chèn vào đầu `engine/worldos-core/src/quality.rs`:

```rust
//! Bộ đo chất lượng quỹ đạo mô phỏng.
//!
//! WorldOS là mô hình hiện tượng luận: không hiệu chuẩn theo hiện thực được, nhưng hoàn
//! toàn hiệu chuẩn theo **phân bố câu chuyện mong muốn** được. Module này định lượng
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
```

Thêm `pub mod quality;` vào `engine/worldos-core/src/lib.rs`.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core quality 2>&1 | tail -15'
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace 2>&1 | grep -E "^test result"'
```

Expected: 6 test PASS; golden master **KHÔNG đổi** (module này chỉ đo, không sửa động lực học).

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/quality.rs engine/worldos-core/src/lib.rs
git commit -m "feat(engine): add trajectory quality metrics

Five metrics, each catching a distinct failure mode: spatial diversity
(homogenisation), temporal variance (a world frozen at equilibrium), event
density (dead or collapsing), phase entropy (stuck at one civilization stage)
and a uniformity-collapse flag.

Two differences from the metric set the original P2 plan specified. Spatial
diversity now includes myth_belief, which is the one field P1 demonstrated
carries real spatial variance. And temporal variance is new: the acceptance
criterion this feeds measures spatial spread only, so a world where each zone
sits motionless at its own equilibrium scores well while nothing happens.
That failure mode is not hypothetical for a design that creates equilibria
deliberately."
```

---

## Task 7: Hàm mục tiêu `J`

**Files:**
- Modify: `engine/worldos-core/src/quality.rs` (thêm trước `#[cfg(test)]`)

**Interfaces:**
- Consumes: `TrajectoryQuality`
- Produces:
  - `pub struct ObjectiveWeights { pub diversity: f64, pub temporal: f64, pub event_density: f64, pub phase_entropy: f64, pub uniformity_penalty: f64, pub target_event_density: f64 }`
  - `impl Default for ObjectiveWeights`
  - `pub fn objective(q: &TrajectoryQuality, w: &ObjectiveWeights) -> f64`

- [ ] **Step 1: Viết test thất bại**

Thêm vào `#[cfg(test)] mod tests` trong `engine/worldos-core/src/quality.rs`:

```rust
    fn q(diversity: f64, temporal: f64, events: f64, phase: f64, collapsed: bool) -> TrajectoryQuality {
        TrajectoryQuality {
            zone_diversity: diversity,
            temporal_variance: temporal,
            event_density: events,
            phase_entropy: phase,
            collapsed_to_uniform: collapsed,
            final_tick: 2000,
        }
    }

    #[test]
    fn test_more_diversity_scores_higher() {
        let w = ObjectiveWeights::default();
        assert!(
            objective(&q(0.10, 0.01, 20.0, 0.5, false), &w)
                > objective(&q(0.01, 0.01, 20.0, 0.5, false), &w)
        );
    }

    /// R1: hai thế giới cùng đa dạng không gian, thế giới CÒN BIẾN ĐỘNG phải thắng.
    #[test]
    fn test_a_living_world_beats_a_frozen_one_at_equal_spatial_diversity() {
        let w = ObjectiveWeights::default();
        let frozen = objective(&q(0.10, 0.0, 20.0, 0.5, false), &w);
        let living = objective(&q(0.10, 0.02, 20.0, 0.5, false), &w);
        assert!(
            living > frozen,
            "hàm mục tiêu không phân biệt được thế giới sống với thế giới đóng băng: {} vs {}",
            living,
            frozen
        );
    }

    /// Mật độ sự kiện bị phạt hai đầu: quá ít và quá nhiều đều tệ hơn mục tiêu.
    #[test]
    fn test_event_density_is_penalised_on_both_sides() {
        let w = ObjectiveWeights::default();
        let at_target = objective(&q(0.05, 0.01, w.target_event_density, 0.5, false), &w);
        let too_few = objective(&q(0.05, 0.01, 0.0, 0.5, false), &w);
        let too_many = objective(&q(0.05, 0.01, 300.0, 0.5, false), &w);
        assert!(at_target > too_few, "quá ít sự kiện phải bị phạt");
        assert!(at_target > too_many, "quá nhiều sự kiện phải bị phạt");
    }

    #[test]
    fn test_uniform_collapse_is_heavily_penalised() {
        let w = ObjectiveWeights::default();
        let ok = objective(&q(0.05, 0.01, 20.0, 0.5, false), &w);
        let collapsed = objective(&q(0.05, 0.01, 20.0, 0.5, true), &w);
        assert!(collapsed < ok - 0.5, "hội tụ đồng nhất chưa bị phạt đủ nặng");
    }

    #[test]
    fn test_objective_is_finite_for_extreme_inputs() {
        let w = ObjectiveWeights::default();
        for v in [
            objective(&q(0.0, 0.0, 0.0, 0.0, true), &w),
            objective(&q(1e6, 1e6, 1e6, 1.0, false), &w),
        ] {
            assert!(v.is_finite(), "J = {} không hữu hạn", v);
        }
    }
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core quality::tests::test_more_diversity 2>&1 | tail -20'
```

Expected: FAIL biên dịch — `cannot find type ObjectiveWeights in this scope`.

- [ ] **Step 3: Viết implementation tối thiểu**

Thêm vào `engine/worldos-core/src/quality.rs`, ngay trước `#[cfg(test)]`:

```rust
/// Trọng số của hàm mục tiêu. Đây là chỗ mã hoá "câu chuyện thế nào là hay" —
/// chỉnh ở đây, không chỉnh hằng số động lực học.
#[derive(Debug, Clone, Copy)]
pub struct ObjectiveWeights {
    pub diversity: f64,
    /// Trọng số cho biến động theo thời gian. Không có nó thì một thế giới đóng băng
    /// ở cân bằng ăn điểm ngang một thế giới còn sống — xem spec §4 R1.
    pub temporal: f64,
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
            temporal: 3.0,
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

    // Biến động thời gian: cùng cách bão hoà, thang khác vì biên độ nhỏ hơn hẳn.
    let temporal_term = w.temporal * (q.temporal_variance * 100.0).tanh();

    // Mật độ sự kiện: phạt hai đầu, dùng sai số tương đối trên thang log
    // để 0 sự kiện và 300 sự kiện đều bị phạt mà không phân kỳ.
    let ratio = (q.event_density + 1.0) / (w.target_event_density + 1.0);
    let density_term = w.event_density * (-ratio.ln().abs());

    let phase_term = w.phase_entropy * q.phase_entropy;

    let penalty = if q.collapsed_to_uniform { w.uniformity_penalty } else { 0.0 };

    diversity_term + temporal_term + density_term + phase_term - penalty
}
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core quality 2>&1 | tail -15'
```

Expected: 11 test PASS (6 từ Task 6 + 5 mới).

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/quality.rs
git commit -m "feat(engine): add the genome objective function

Encodes what a good simulated history looks like: diverse zones, entropy that
still moves within each zone, an event cadence near one per 50 ticks penalised
on both sides, a spread of civilization phases, and a hard penalty for
converging to uniformity.

The temporal term is what stops the search from buying spatial diversity by
freezing the world, which the new sink makes easy to do by accident."
```

---

## Task 8: Vòng search 10 chiều

**Files:**
- Create: `engine/worldos-core/src/bin/calibrate.rs`
- Modify: `engine/worldos-core/Cargo.toml`

**Interfaces:**
- Consumes: `worldos_core::quality::{measure, objective, ObjectiveWeights, TrajectoryQuality}`, `KernelGenome`, `worldos_core::rng::rng_unit`
- Produces: nhị phân `calibrate`, in JSON ra stdout

Random search chứ không phải CMA-ES: 10 chiều vẫn nằm dưới ngưỡng ~15 nơi random search bắt đầu
xuống cấp, và nó song song hoàn hảo, không có siêu tham số phải chỉnh.

**Cận `BOUNDS` cho `entropy_sink_rate` và `entropy_order_coupling` lấy TỪ BẢNG ĐO ở Task 4**,
không đoán. Cận dưới các chiều còn lại giữ như plan P2 cũ.

- [ ] **Step 1: Viết test thất bại**

Tạo `engine/worldos-core/src/bin/calibrate.rs`, phần test:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_genome_is_deterministic() {
        let a = sample_genome(1234, 7);
        let b = sample_genome(1234, 7);
        assert_eq!(a.diffusion_rate, b.diffusion_rate);
        assert_eq!(a.entropy_sink_rate, b.entropy_sink_rate);
        assert_eq!(a.param_spread, b.param_spread);
    }

    #[test]
    fn test_sample_genome_respects_search_bounds() {
        for trial in 0..500u64 {
            let g = sample_genome(99, trial);
            assert!((0.005..=0.25).contains(&g.diffusion_rate), "diffusion {}", g.diffusion_rate);
            assert!((0.2..=3.0).contains(&g.entropy_coefficient), "entropy_coef {}", g.entropy_coefficient);
            assert!((0.0..=0.30).contains(&g.mutation_rate), "mutation {}", g.mutation_rate);
            assert!((0.0..=3.0).contains(&g.attractor_gravity), "gravity {}", g.attractor_gravity);
            assert!((0.0..=3.0).contains(&g.complexity_bonus), "complexity {}", g.complexity_bonus);
            assert!((0.0..=1.0).contains(&g.param_spread), "spread {}", g.param_spread);
            assert!((0.98..=0.9995).contains(&g.myth_decay_per_tick), "myth {}", g.myth_decay_per_tick);
            assert!((0.98..=0.9995).contains(&g.scar_decay_per_tick), "scar {}", g.scar_decay_per_tick);
        }
    }

    /// Bất biến cân bằng entropy: lambda_base PHẢI lớn hơn drift, nếu không
    /// H* = drift/lambda >= 1 và ta quay lại đúng chỗ P1 mắc kẹt.
    #[test]
    fn test_sampled_sink_rate_always_exceeds_drift() {
        const DRIFT: f64 = 0.003;
        for trial in 0..500u64 {
            let g = sample_genome(17, trial);
            assert!(
                g.entropy_sink_rate > DRIFT,
                "trial {}: lambda {} <= drift {}",
                trial,
                g.entropy_sink_rate,
                DRIFT
            );
        }
    }

    /// Bất biến ổn định số GHÉP ĐÔI.
    ///
    /// Plan P2 cũ kiểm `diffusion_rate * 1.5 * psi_max < 1` với 1.5 là hằng PARAM_SPREAD.
    /// Ở P2, param_spread là chiều search thứ 8, nên hệ số nhân lớn nhất là
    /// `1 + param_spread` chứ không còn cố định — hai chiều phải bị ràng buộc CÙNG NHAU.
    #[test]
    fn test_sampled_genomes_keep_the_diffusion_scheme_stable() {
        const PSI_MAX: f64 = 2.5;
        for trial in 0..500u64 {
            let g = sample_genome(5, trial);
            let spread_max = 1.0 + g.param_spread;
            let beta_psi = g.diffusion_rate * spread_max * PSI_MAX;
            assert!(
                beta_psi < 1.0,
                "trial {}: beta*psi = {} >= 1 (diffusion {}, spread {})",
                trial,
                beta_psi,
                g.diffusion_rate,
                g.param_spread
            );
        }
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core --bin calibrate 2>&1 | tail -20'
```

Expected: FAIL — chưa khai báo `[[bin]]`, hoặc `cannot find function sample_genome`.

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
//! Random search chứ không phải CMA-ES: 10 chiều còn dưới ngưỡng ~15 nơi random search
//! xuống cấp, và nó song song hoàn hảo, không siêu tham số nào phải chỉnh.

use worldos_core::quality::{measure, objective, ObjectiveWeights, TrajectoryQuality};
use worldos_core::rng::rng_unit;
use worldos_core::types::{KernelGenome, UniverseState, WorldConfig, ZoneState, ZoneStateSerial};

/// Stream riêng cho việc lấy mẫu genome — không đụng stream nào của mô phỏng.
const STREAM_SEARCH: u64 = 1_000;

/// Drift entropy, phải khớp `constants::ENTROPY_DRIFT_PER_TICK`.
const DRIFT: f64 = 0.003;

/// Cận trên/dưới của không gian tìm kiếm, theo thứ tự chiều.
///
/// `B_SINK` và `B_COUPLING` dưới đây là **dải quét của Task 4**, tức giá trị khởi điểm.
/// Trước khi chạy search thật ở Task 9, THU HẸP chúng về đúng cửa sổ nội đo được ở
/// docs/superpowers/specs/2026-08-06-entropy-equilibrium-grid.md. Để nguyên dải quét
/// nghĩa là ném một phần ngân sách search vào vùng đã biết là thoái hoá.
/// Cận dưới của `entropy_sink_rate` phải > DRIFT, nếu không H* rơi ra ngoài [0,1].
///
/// `diffusion_rate` cận trên 0.25 xuất phát từ bất biến ổn định Euler
/// `beta * (1 + param_spread) * psi_max < 1` với `psi_max = 2.5`. Vì `param_spread` giờ
/// cũng là chiều search, cặp này bị ràng buộc GHÉP ĐÔI trong `sample_genome`, không phải
/// bằng cận độc lập.
const B_DIFFUSION: (f64, f64) = (0.005, 0.25);
const B_ENTROPY_COEF: (f64, f64) = (0.2, 3.0);
const B_MUTATION: (f64, f64) = (0.0, 0.30);
const B_GRAVITY: (f64, f64) = (0.0, 3.0);
const B_COMPLEXITY: (f64, f64) = (0.0, 3.0);
const B_SINK: (f64, f64) = (0.004, 0.015);
const B_COUPLING: (f64, f64) = (0.0, 4.0);
const B_SPREAD: (f64, f64) = (0.0, 1.0);
const B_MYTH_DECAY: (f64, f64) = (0.98, 0.9995);
const B_SCAR_DECAY: (f64, f64) = (0.98, 0.9995);

const PSI_MAX: f64 = 2.5;

fn lerp(u: f64, lo: f64, hi: f64) -> f64 {
    lo + u * (hi - lo)
}

/// Lấy mẫu một genome tất định từ `(search_seed, trial)`.
pub fn sample_genome(search_seed: u64, trial: u64) -> KernelGenome {
    let u = |k: u64| rng_unit(search_seed, trial, k, STREAM_SEARCH);

    let param_spread = lerp(u(7), B_SPREAD.0, B_SPREAD.1);

    // Ràng buộc GHÉP ĐÔI: cận trên thật của diffusion_rate phụ thuộc param_spread vừa rút.
    // Lấy min của cận danh nghĩa và cận ổn định để bất đẳng thức luôn giữ, thay vì rút
    // rồi loại — loại mẫu sẽ làm phân bố lệch về phía spread nhỏ.
    let stability_cap = 1.0 / ((1.0 + param_spread) * PSI_MAX);
    let diffusion_hi = B_DIFFUSION.1.min(stability_cap * 0.99);

    KernelGenome {
        diffusion_rate: lerp(u(0), B_DIFFUSION.0, diffusion_hi),
        entropy_coefficient: lerp(u(1), B_ENTROPY_COEF.0, B_ENTROPY_COEF.1),
        mutation_rate: lerp(u(2), B_MUTATION.0, B_MUTATION.1),
        attractor_gravity: lerp(u(3), B_GRAVITY.0, B_GRAVITY.1),
        complexity_bonus: lerp(u(4), B_COMPLEXITY.0, B_COMPLEXITY.1),
        entropy_sink_rate: lerp(u(5), B_SINK.0.max(DRIFT * 1.34), B_SINK.1),
        entropy_order_coupling: lerp(u(6), B_COUPLING.0, B_COUPLING.1),
        param_spread,
        myth_decay_per_tick: lerp(u(8), B_MYTH_DECAY.0, B_MYTH_DECAY.1),
        scar_decay_per_tick: lerp(u(9), B_SCAR_DECAY.0, B_SCAR_DECAY.1),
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
        temporal_variance: 0.0,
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
        let j = objective(&q, &w);
        // Genome phân kỳ cho NaN/inf. Chấm -inf để nó không bao giờ thắng, và
        // không làm hỏng phép trung bình của các seed còn lại.
        total += if j.is_finite() { j } else { f64::NEG_INFINITY };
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
    let search_seed = arg_value("--search-seed", 20260806);

    let world_seeds: Vec<u64> = (1..=seed_count).collect();

    let mut rows: Vec<(f64, KernelGenome, TrajectoryQuality)> = Vec::new();

    // Genome mặc định hiện hành làm baseline, luôn ở hàng đầu bảng để so.
    let baseline = KernelGenome::default();
    let (baseline_j, baseline_q) = score_genome(&baseline, &world_seeds, ticks);

    for trial in 0..trials {
        let g = sample_genome(search_seed, trial);
        let (j, q) = score_genome(&g, &world_seeds, ticks);
        rows.push((j, g, q));
        eprintln!("trial {}/{}  J = {:.4}", trial + 1, trials, j);
    }

    rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    println!("{{");
    println!("  \"baseline\": {{ \"j\": {:.6}, \"zone_diversity\": {:.6}, \"temporal_variance\": {:.6}, \"event_density\": {:.3}, \"phase_entropy\": {:.4}, \"collapsed\": {} }},",
        baseline_j, baseline_q.zone_diversity, baseline_q.temporal_variance,
        baseline_q.event_density, baseline_q.phase_entropy, baseline_q.collapsed_to_uniform);
    println!("  \"trials\": [");
    for (i, (j, g, q)) in rows.iter().enumerate() {
        let comma = if i + 1 == rows.len() { "" } else { "," };
        println!("    {{ \"j\": {:.6}, \"genome\": {}, \"zone_diversity\": {:.6}, \"temporal_variance\": {:.6}, \"event_density\": {:.3}, \"phase_entropy\": {:.4}, \"collapsed\": {} }}{}",
            j, serde_json::to_string(g).unwrap(), q.zone_diversity, q.temporal_variance,
            q.event_density, q.phase_entropy, q.collapsed_to_uniform, comma);
    }
    println!("  ]");
    println!("}}");
}
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core --bin calibrate 2>&1 | tail -15'
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace 2>&1 | grep -E "^test result"'
```

Expected: 4 test PASS; golden master **KHÔNG đổi**.

Chạy thử một lượt nhỏ để chắc binary hoạt động:

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo run --release -p worldos-core --bin calibrate -- --trials 3 --ticks 200 --seeds 1 2>/dev/null | head -20'
```

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/bin/calibrate.rs engine/worldos-core/Cargo.toml
git commit -m "feat(engine): add the genome calibration search

Random search over ten dimensions, scored across several world seeds so a
genome cannot win by being lucky with one. Ten dimensions is still under the
~15 where random search degrades, and it parallelises perfectly with no
hyperparameters of its own to tune.

The Euler stability invariant changed shape and the test says so. It used to
read diffusion_rate * 1.5 * psi_max < 1, where 1.5 was the PARAM_SPREAD
constant. param_spread is now a search dimension, so the pair is constrained
jointly: the sampler caps diffusion_rate against the spread it just drew rather
than rejecting samples, which would have skewed the distribution toward small
spreads.

Divergent genomes score negative infinity rather than poisoning the mean of the
seeds that did converge."
```

---

## Task 9: Chạy hiệu chuẩn và chốt genome mặc định

**Files:**
- Modify: `engine/worldos-core/src/types.rs` (`impl Default for KernelGenome`)
- Modify: `engine/worldos-core/tests/golden_master.rs`
- Create: `docs/superpowers/specs/2026-08-06-genome-calibration-results.md`

**Interfaces:**
- Consumes: nhị phân `calibrate` từ Task 8
- Produces: `KernelGenome::default()` đã hiệu chuẩn

- [ ] **Step 1: Chạy search đầy đủ**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo run --release -p worldos-core --bin calibrate -- --trials 200 --ticks 2000 --seeds 3 2>/dev/null' > /tmp/calibration.json
head -5 /tmp/calibration.json
```

200 trial × 3 seed × 2000 tick. Ước tính 20–40 phút trong build `--release`. Chạy nền nếu cần.
Baseline nằm ngay trong output ở khoá `"baseline"` — không cần chạy riêng.

- [ ] **Step 2: Ghi kết quả**

Tạo `docs/superpowers/specs/2026-08-06-genome-calibration-results.md` với:
- Lệnh đã chạy, đầy đủ tham số
- Điểm `J` của baseline (genome mặc định trước hiệu chuẩn) và bộ `quality` của nó
- 5 genome tốt nhất kèm `J` và bộ `quality` từng cái
- Phần trăm cải thiện của genome thắng so với baseline
- Genome được chọn và **lý do** — nếu không chọn genome đứng đầu thì phải giải thích

- [ ] **Step 3: Cập nhật mặc định**

Sửa `impl Default for KernelGenome` trong `engine/worldos-core/src/types.rs` bằng genome thắng
cuộc, giữ nguyên các hàm `default_*()` (chúng chỉ phục vụ `serde`, và phải được cập nhật **cùng
giá trị** để state_vector cũ và genome mới không lệch nhau):

```rust
impl Default for KernelGenome {
    /// Hiệu chuẩn bằng `bin/calibrate` ngày 2026-08-06.
    /// Xem docs/superpowers/specs/2026-08-06-genome-calibration-results.md
    fn default() -> Self {
        Self {
            // … 10 giá trị từ calibration.json …
        }
    }
}
```

Cập nhật đồng thời:
- `backend/.../KernelMutationService::DEFAULT_GENOME` — 10 giá trị mới
- `GenomeDefaultParityTest::RUST_DEFAULTS` — 10 giá trị mới
- `genome_tests` trong `types.rs` — 3 test khẳng định mặc định cũ sẽ đỏ, cập nhật giá trị

- [ ] **Step 4: Xác nhận cải thiện và re-baseline #2**

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace 2>&1 | grep -E "^test result"'
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test -p worldos-core --test heterogeneity -- --nocapture 2>&1 | tail -20'
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test --filter=GenomeDefaultParityTest 2>&1 | tail -10'
```

Expected: toàn bộ test PASS; `test_zone_entropy_stays_heterogeneous_across_seeds` vẫn ≥8/10 (nên
**cao hơn** sau hiệu chuẩn); `test_zones_are_not_frozen_at_their_equilibrium` vẫn PASS.

Golden master ĐỎ vì genome mặc định đổi → cập nhật `EXPECTED_HASH`, ghi lý do.

**Điều kiện đạt (roadmap §3):** `J` của genome mới cao hơn baseline **≥20%**. Nếu chưa đạt, tăng
`--trials` lên 500 và chạy lại. Nếu vẫn không đạt, cận trong `BOUNDS` có thể quá hẹp — nới, rồi
**chạy lại `test_sampled_genomes_keep_the_diffusion_scheme_stable` và
`test_sampled_sink_rate_always_exceeds_drift`** trước khi tin kết quả.

- [ ] **Step 5: Commit**

```bash
git add engine/worldos-core/src/types.rs engine/worldos-core/tests/golden_master.rs \
        backend/app/Modules/Simulation/Services/Ecology/KernelMutationService.php \
        backend/tests/Unit/Simulation/GenomeDefaultParityTest.php \
        docs/superpowers/specs/2026-08-06-genome-calibration-results.md
git commit -m "feat(engine): adopt the calibrated default genome

Replaces hand-set KernelGenome defaults with the best of 200 random-search
trials scored across 3 world seeds over 2000 ticks. The objective, the baseline
score and the five best candidates are recorded in
docs/superpowers/specs/2026-08-06-genome-calibration-results.md.

constants.rs noted its own goal as 'tune for healthy band (variance
oscillates)' — a target with no way to tell whether a change met it. There is
now a number.

All four PHP/Rust copies of the default move together, held by the parity test
from Task 1. Golden master rebaselined: the default genome changed."
```

---

## Task 10: API và UI so sánh genome

**Files:**
- Create: `backend/app/Modules/Simulation/Actions/CompareGenomesAction.php`
- Create: `frontend/src/features/simulation/components/GenomeCompare.tsx`
- Create: `frontend/src/features/simulation/__tests__/genomeCompare.test.tsx`
- Modify: `backend/app/Modules/Simulation/routes/api.php`
- Modify: `frontend/src/features/simulation/index.ts`
- Modify: `frontend/src/shared/types/api.ts`

**Interfaces:**
- Consumes: `KernelGenome` (FE type từ Task 3)
- Produces:
  - `GenomeComparison` trong `shared/types/api.ts`
  - `export { GenomeCompare } from './components/GenomeCompare'`

- [ ] **Step 1: Viết test thất bại**

Tạo `frontend/src/features/simulation/__tests__/genomeCompare.test.tsx`:

```tsx
import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { GenomeCompare } from '@/features/simulation';
import type { KernelGenome } from '@/shared/types/api';

const baseline: KernelGenome = {
  diffusion_rate: 0.05,
  entropy_coefficient: 1.0,
  mutation_rate: 0.05,
  attractor_gravity: 1.0,
  complexity_bonus: 1.0,
  entropy_sink_rate: 0.008,
  entropy_order_coupling: 2.0,
  param_spread: 0.5,
  myth_decay_per_tick: 0.995,
  scar_decay_per_tick: 0.995,
};

const candidate: KernelGenome = { ...baseline, diffusion_rate: 0.12, entropy_sink_rate: 0.011 };

describe('GenomeCompare', () => {
  it('hiển thị cả mười chiều của genome', () => {
    render(<GenomeCompare left={baseline} right={candidate} leftLabel="Baseline" rightLabel="Ứng viên" />);
    for (const key of Object.keys(baseline)) {
      expect(screen.getByText(key)).toBeInTheDocument();
    }
  });

  it('đánh dấu những chiều khác nhau', () => {
    render(<GenomeCompare left={baseline} right={candidate} leftLabel="Baseline" rightLabel="Ứng viên" />);
    const changed = screen.getAllByTestId('genome-row-changed');
    expect(changed).toHaveLength(2);
  });

  it('không đánh dấu gì khi hai genome giống hệt', () => {
    render(<GenomeCompare left={baseline} right={baseline} leftLabel="A" rightLabel="B" />);
    expect(screen.queryAllByTestId('genome-row-changed')).toHaveLength(0);
  });

  it('hiển thị nhãn của hai cột', () => {
    render(<GenomeCompare left={baseline} right={candidate} leftLabel="Baseline" rightLabel="Ứng viên" />);
    expect(screen.getByText('Baseline')).toBeInTheDocument();
    expect(screen.getByText('Ứng viên')).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run test -- --pool=threads src/features/simulation/__tests__/genomeCompare.test.tsx 2>&1 | tail -20'
```

Expected: FAIL — `GenomeCompare` không được export từ `@/features/simulation`.

- [ ] **Step 3: Viết implementation tối thiểu**

**a.** `frontend/src/shared/types/api.ts` thêm:

```typescript
export interface GenomeComparison {
  left: KernelGenome;
  right: KernelGenome;
  left_label: string;
  right_label: string;
}
```

**b.** Tạo `frontend/src/features/simulation/components/GenomeCompare.tsx`:

```tsx
'use client';

import type { KernelGenome } from '@/shared/types/api';

interface GenomeCompareProps {
  left: KernelGenome;
  right: KernelGenome;
  leftLabel: string;
  rightLabel: string;
}

/**
 * So hai genome cạnh nhau, đánh dấu những chiều khác nhau.
 *
 * Mười chiều: năm chiều gốc, cộng năm chiều thêm ở P2 (hiệu chuẩn genome) —
 * xem docs/superpowers/plans/2026-08-06-worldos-math-p2-genome-calibration.md
 */
export function GenomeCompare({ left, right, leftLabel, rightLabel }: GenomeCompareProps) {
  const keys = Object.keys(left) as (keyof KernelGenome)[];

  return (
    <table className="w-full text-xs">
      <thead>
        <tr className="text-neutral-400">
          <th className="py-1 text-left font-medium">Chiều</th>
          <th className="py-1 text-right font-medium">{leftLabel}</th>
          <th className="py-1 text-right font-medium">{rightLabel}</th>
        </tr>
      </thead>
      <tbody>
        {keys.map((key) => {
          const a = left[key];
          const b = right[key];
          const changed = Math.abs(a - b) > 1e-9;
          return (
            <tr
              key={key}
              data-testid={changed ? 'genome-row-changed' : 'genome-row'}
              className={changed ? 'text-amber-400' : 'text-neutral-300'}
            >
              <td className="py-1 font-mono">{key}</td>
              <td className="py-1 text-right tabular-nums">{a.toFixed(4)}</td>
              <td className="py-1 text-right tabular-nums">{b.toFixed(4)}</td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}
```

**c.** `frontend/src/features/simulation/index.ts` thêm:

```typescript
export { GenomeCompare } from './components/GenomeCompare';
```

**d.** Tạo `backend/app/Modules/Simulation/Actions/CompareGenomesAction.php`:

```php
<?php

declare(strict_types=1);

namespace App\Modules\Simulation\Actions;

use App\Contracts\ActionInterface;
use App\Modules\Simulation\Services\Ecology\KernelMutationService;
use App\Modules\World\Models\Universe;

/**
 * So genome của hai vũ trụ, hoặc một vũ trụ với genome mặc định đã hiệu chuẩn.
 */
final class CompareGenomesAction implements ActionInterface
{
    /**
     * @param  array{left_universe_id:int, right_universe_id:?int}  $params
     * @return array{left:array<string,float>, right:array<string,float>, left_label:string, right_label:string}
     */
    public function execute(array $params = []): array
    {
        $left = Universe::findOrFail($params['left_universe_id']);
        $leftGenome = array_merge(KernelMutationService::DEFAULT_GENOME, $left->genome ?? []);

        if (! empty($params['right_universe_id'])) {
            $right = Universe::findOrFail($params['right_universe_id']);

            return [
                'left' => $leftGenome,
                'right' => array_merge(KernelMutationService::DEFAULT_GENOME, $right->genome ?? []),
                'left_label' => $left->name ?? "Universe {$left->id}",
                'right_label' => $right->name ?? "Universe {$right->id}",
            ];
        }

        return [
            'left' => $leftGenome,
            'right' => KernelMutationService::DEFAULT_GENOME,
            'left_label' => $left->name ?? "Universe {$left->id}",
            'right_label' => 'Mặc định đã hiệu chuẩn',
        ];
    }
}
```

**e.** `backend/app/Modules/Simulation/routes/api.php` — thêm route GET (public theo quy ước:
GET công khai, mutation cần `auth:sanctum`):

```php
Route::get('universes/{left}/genome-comparison', function (int $left) {
    return response()->json([
        'data' => app(\App\Modules\Simulation\Actions\CompareGenomesAction::class)->execute([
            'left_universe_id' => $left,
            'right_universe_id' => request()->integer('against') ?: null,
        ]),
    ]);
})->whereNumber('left');
```

`->whereNumber('left')` là bắt buộc — Session 19 Task 3 đã vá đúng lỗi route shadowing vì thiếu nó.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run test -- --pool=threads src/features/simulation/__tests__/genomeCompare.test.tsx 2>&1 | tail -15'
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run check 2>&1 | tail -10'
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run test -- --pool=threads 2>&1 | grep -E "Test Files|Tests "'
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test --testsuite=Unit 2>&1 | tail -5'
```

Expected: 4 test mới PASS; `npm run check` sạch; suite FE tăng đúng 1 file / 4 test; Unit suite PHP
không hồi quy.

- [ ] **Step 5: Lint và commit**

```bash
incus exec ipfactory -- sh -c 'cd /work/backend && vendor/bin/pint app/Modules/Simulation/Actions/CompareGenomesAction.php'

git add backend/app/Modules/Simulation/Actions/CompareGenomesAction.php \
        backend/app/Modules/Simulation/routes/api.php \
        frontend/src/features/simulation/components/GenomeCompare.tsx \
        frontend/src/features/simulation/__tests__/genomeCompare.test.tsx \
        frontend/src/features/simulation/index.ts \
        frontend/src/shared/types/api.ts
git commit -m "feat: compare two genomes side by side

Closes P2's second acceptance condition. The comparison highlights only the
dimensions that actually differ, which matters at ten dimensions where an
unmarked table of near-identical decimals tells you nothing.

Either compares two universes or one universe against the calibrated default.
The route carries whereNumber on its id segment — Session 19 fixed a real
shadowing bug caused by omitting exactly that."
```

---

## Nghiệm thu P2

```bash
incus exec ipfactory -- sh -c 'export PATH=$PATH:/root/.cargo/bin; cd /work/engine && cargo test --workspace 2>&1 | grep -E "^test result"'
incus exec ipfactory -- sh -c 'cd /work/backend && php artisan test 2>&1 | tail -5'
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run test -- --pool=threads 2>&1 | grep -E "Test Files|Tests "'
incus exec ipfactory -- sh -c 'cd /work/frontend && npm run check 2>&1 | tail -5'
```

**Điều kiện đạt:**

- [ ] Ba test P1 gỡ `#[ignore]` và **xanh**; `test_zones_are_not_frozen_at_their_equilibrium` xanh;
      workspace Rust **0 ignored**
- [ ] `J` của genome mới cao hơn baseline **≥20%**, ghi trong
      `docs/superpowers/specs/2026-08-06-genome-calibration-results.md`
- [ ] UI so được ≥2 genome cạnh nhau
- [ ] PHP: **không hồi quy** so với mốc đầu phiên (333 pass / 25 fail / 94 skip — 25 fail là nợ có
      sẵn từ Session 15; `IntelligenceExplosionTest` là flake ~1/5, được phép)
- [ ] FE: `npm run check` sạch, suite tăng đúng số test mới
- [ ] Golden master re-baseline **đúng 4 lần**, mỗi lần có lý do trong commit
      — **SỬA ĐỔI của vòng review cuối** (cùng kiểu với dòng "workspace 0 ignored" đã sửa ở
      Task 5). Kế hoạch viết "đúng 2 lần (Task 5 và Task 9)" vì nó giả định hiệu chuẩn chạy
      MỘT vòng. Thực tế chạy ba, mỗi lần vì một khiếm khuyết ĐO ĐƯỢC của vòng trước:

      | Commit | Hash sau rebaseline | Lý do |
      |---|---|---|
      | `743d870` (Task 5) | `11869452112373297537` | bật sink entropy — thay đổi động lực học đầu tiên, đúng như kế hoạch dự kiến |
      | `4decc41` (Task 9) | `13556804797699116348` | nhận genome đã hiệu chuẩn vòng 1, đúng như kế hoạch dự kiến |
      | `b79cc9a` (Task 9b) | `18441526644796869125` | `target_event_density = 20.0` nằm DƯỚI toàn bộ dải khả dĩ `[31, 3881]`, nên "phạt hai đầu" thực chất đơn điệu một đầu trên toàn miền — hàm mục tiêu sai thì genome vòng 1 sai |
      | `6452109` (Task 9b fix round 1) | `3536483372854442860` | cận lấy mẫu của hai chiều tiêu tán vi phạm bất biến sổ scar; suy lại từ MỌI assertion đổi genome thắng ở đúng hai chiều đó |

      Con số 4 là ĐÚNG, không phải trượt kỷ luật: quy tắc thật là "mọi thay đổi động lực học
      phải rebaseline trong cùng commit kèm lý do" (§Global Constraints), và cả bốn đều làm
      thế. Task 9c đổi hàm mục tiêu nhưng genome thắng KHÔNG đổi, nên nó KHÔNG rebaseline —
      bằng chứng con số này theo dõi thay đổi thật chứ không đếm số commit chạm vào file.
- [ ] `SnapshotManager::SCHEMA_VERSION = 3` và FE cảnh báo được ranh giới 2→3 (Task 5b)
- [ ] `.dev_status.md` đã cập nhật

**Nếu Task 4 dừng plan:** ghi lại bảng lưới và chế độ hỏng quan sát được vào `.dev_status.md`, báo
lại. Không đi tiếp Task 5 với dạng hàm chưa chứng minh được.
