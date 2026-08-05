# WorldOS P4 — Snapshot & Narrative Infrastructure Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Xoá một lượt ghi blob thừa mỗi tick, xác nhận chính sách nén TimescaleDB thực sự
đang chạy trên môi trường triển khai, và sửa tài liệu kiến trúc đang mô tả sai hiện trạng.

**Architecture:** Không đổi kiến trúc. Đây là plan dọn dẹp, độc lập hoàn toàn với P0–P2 và
có thể chạy song song bởi người khác.

**Tech Stack:** PHP 8.3 + Laravel 13, PostgreSQL 18 + TimescaleDB, Redis Queue.

**Phụ thuộc:** không có.

## Global Constraints

Kế thừa toàn bộ "Global Constraints" của `2026-08-04-worldos-math-roadmap.md`. Nhắc lại:

- **KHÔNG** chạy `composer`/`npm`/`cargo` trên host. Dùng `DC exec <service> ...`
- PHP: PSR-12, `declare(strict_types=1)`, lint bằng `DC exec backend vendor/bin/pint`
- Plan này **không** chạm kernel Rust nên `EXPECTED_HASH` của golden master không được đổi

---

## Phạm vi đã được thu hẹp sau khảo sát

Đề xuất ban đầu cho P4 gồm bốn việc. Khảo sát mã nguồn cho thấy **hai việc đã được làm rồi** —
`WORLDOS_ARCHITECTURE_OVERVIEW.md` mô tả một hiện trạng không còn đúng:

| Đề xuất ban đầu | Hiện trạng thực tế |
|---|---|
| Chuyển `universe_snapshots` sang hypertable | **Đã có.** `database/migrations/2025_02_27_000000_enable_timescaledb.php:43` — `create_hypertable(..., chunk_time_interval => 1000)` |
| Thêm chính sách nén | **Đã có.** Cùng file, dòng 44-45 — `compress_segmentby = 'universe_id'` + `add_compression_policy(..., 5000)` |
| Chuyển sinh narrative sang queue | **Đã có.** `app/Modules/Simulation/Core/Runtime/SimulationTickPipeline.php:77-88` — `PulseNarrativeJob::dispatch(...)` trên queue `narrative`, kèm chú thích "C2 fix" |
| Giảm chi phí ghi snapshot | **Còn tồn tại** — xem Task 1 |

Vì vậy plan này còn ba việc: một sửa lỗi hiệu năng thật, một xác minh, một sửa tài liệu.

---

## File Structure

**Sửa:**
- `backend/app/Modules/Simulation/Core/Runtime/SimulationTickPipeline.php:70-75`
- `WORLDOS_ARCHITECTURE_OVERVIEW.md` (gốc repo) — mục "Performance Bottlenecks" và "Expected Performance"

**Tạo mới:**
- `backend/tests/Feature/Simulation/SnapshotWriteEfficiencyTest.php`
- `backend/app/Console/Commands/VerifyTimescaleCompressionCommand.php`

---

## Task 1: Xoá lượt ghi `state_vector` thừa mỗi tick

**Files:**
- Modify: `backend/app/Modules/Simulation/Core/Runtime/SimulationTickPipeline.php:70-75`
- Test: `backend/tests/Feature/Simulation/SnapshotWriteEfficiencyTest.php`

**Interfaces:**
- Consumes: `UniverseSnapshot` model, `SnapshotManager`
- Produces: không có API mới

`SnapshotManager::saveSnapshot()` đã ghi `state_vector` một lần. Ngay sau đó
`SimulationTickPipeline` ghi **lại toàn bộ blob lần thứ hai**:

```php
        if ($savedSnapshot) {
            $savedSnapshot->state_vector = $state->toArray();
            $savedSnapshot->save();
        }
```

Với `state_vector` là JSON lớn (mỗi zone ~30 số + mảng `agents`, `active_materials`,
`scars`), đây là một `UPDATE` toàn blob mỗi tick. Trên hypertable đã nén, ghi đè hàng
trong chunk cũ còn buộc TimescaleDB giải nén lại chunk đó.

Cách sửa: gộp sửa đổi của Kernel vào **trước** khi `SnapshotManager` ghi, thay vì ghi rồi
ghi đè. Nếu không gộp được vì thứ tự phụ thuộc, chỉ ghi lại khi dữ liệu **thực sự khác**.

- [ ] **Step 1: Viết test thất bại**

Tạo `backend/tests/Feature/Simulation/SnapshotWriteEfficiencyTest.php`:

```php
<?php

declare(strict_types=1);

namespace Tests\Feature\Simulation;

use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;
use Tests\TestCase;

final class SnapshotWriteEfficiencyTest extends TestCase
{
    use RefreshDatabase;

    /**
     * Mỗi tick chỉ được ghi state_vector một lần. Trước đây SnapshotManager ghi,
     * rồi SimulationTickPipeline ghi đè toàn bộ blob lần thứ hai.
     */
    public function test_single_tick_issues_at_most_one_snapshot_write(): void
    {
        $universe = $this->seedRunnableUniverse();

        $writes = 0;
        DB::listen(function ($query) use (&$writes): void {
            $sql = strtolower($query->sql);
            $touchesSnapshots = str_contains($sql, 'universe_snapshots');
            $isWrite = str_starts_with($sql, 'insert') || str_starts_with($sql, 'update');
            if ($touchesSnapshots && $isWrite) {
                $writes++;
            }
        });

        app(\App\Modules\Simulation\Actions\AdvanceSimulationAction::class)
            ->execute($universe->id, 1);

        $this->assertLessThanOrEqual(
            1,
            $writes,
            "Một tick sinh ra {$writes} lượt ghi universe_snapshots, cần tối đa 1",
        );
    }

    private function seedRunnableUniverse(): \App\Modules\World\Models\Universe
    {
        // Dùng seeder demo sẵn có để không phải dựng tay toàn bộ quan hệ.
        $this->artisan('worldos:demo-scenario')->assertSuccessful();

        return \App\Modules\World\Models\Universe::query()->firstOrFail();
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec backend php artisan test --filter=SnapshotWriteEfficiencyTest 2>&1 | tail -20
```

Expected: FAIL — "Một tick sinh ra 2 lượt ghi universe_snapshots, cần tối đa 1"

Nếu test lỗi vì thiếu quan hệ hoặc engine không chạy được trong môi trường test, ghi lại
lỗi thật rồi điều chỉnh `seedRunnableUniverse` cho khớp — **không** nới lỏng khẳng định.

- [ ] **Step 3: Viết implementation tối thiểu**

Trong `backend/app/Modules/Simulation/Core/Runtime/SimulationTickPipeline.php`, thay khối
dòng 70-75:

```php
        // Sync back to snapshot if persisted, so the snapshot contains Kernel modifications
        if ($savedSnapshot) {
            $savedSnapshot->state_vector = $state->toArray();
            $savedSnapshot->save();
        }
```

bằng:

```php
        // Chỉ ghi lại khi Kernel thực sự đổi state_vector. SnapshotManager đã ghi một
        // lần; ghi đè vô điều kiện tạo thêm một UPDATE toàn blob mỗi tick, và trên
        // hypertable đã nén còn buộc TimescaleDB giải nén lại chunk.
        if ($savedSnapshot) {
            $kernelState = $state->toArray();
            if ($savedSnapshot->state_vector !== $kernelState) {
                $savedSnapshot->state_vector = $kernelState;
                $savedSnapshot->save();
            }
        }
```

**Nếu test vẫn cho 2 lượt ghi** — nghĩa là Kernel *luôn* đổi state, và so sánh không giúp
gì. Khi đó sửa theo hướng gộp: truyền `$state->toArray()` vào `SnapshotManager::persistOrVirtual`
để nó ghi một lần với dữ liệu đã hoàn chỉnh. Cụ thể, thêm tham số tuỳ chọn:

```php
    public function persistOrVirtual(
        Universe $universe,
        array $snapshotData,
        float $tickDurationMsPerTick,
        ?array $engineManifest = null,
        ?array $kernelStateOverride = null,
    ): UniverseSnapshot {
```

và trong `saveSnapshot`, dùng `$kernelStateOverride ?? $stateVector` khi dựng payload.
Rồi ở `SimulationTickPipeline`, chuyển lời gọi sang truyền `$state->toArray()` và xoá
hẳn khối ghi lần hai.

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec backend php artisan test --filter=SnapshotWriteEfficiencyTest 2>&1 | tail -15
DC exec backend php artisan test 2>&1 | tail -20
DC exec backend vendor/bin/pint --test 2>&1 | tail -5
```

Expected: test mới PASS; suite đầy đủ không hồi quy; pint sạch.

- [ ] **Step 5: Commit**

```bash
git add backend/app/Modules/Simulation backend/tests/Feature/Simulation/SnapshotWriteEfficiencyTest.php
git commit -m "perf(backend): stop rewriting the snapshot state_vector every tick

SnapshotManager already persists state_vector; SimulationTickPipeline then
overwrote the entire blob a second time unconditionally. On a compressed
hypertable that also forces TimescaleDB to decompress the chunk."
```

---

## Task 2: Lệnh xác minh nén TimescaleDB

**Files:**
- Create: `backend/app/Console/Commands/VerifyTimescaleCompressionCommand.php`

**Interfaces:**
- Consumes: kết nối PostgreSQL
- Produces: lệnh artisan `worldos:verify-compression`, exit code 1 khi chưa nén

Migration `2025_02_27_000000_enable_timescaledb.php` có nhánh **bỏ qua im lặng** khi
extension không tồn tại:

```php
            // TimescaleDB extension not available on this host; skip hypertable conversion.
```

Nghĩa là trên một môi trường dùng image PostgreSQL thường, snapshot vẫn ghi bình thường
nhưng không có hypertable và không có nén — và không ai biết. Lệnh này biến tình trạng
đó thành tín hiệu rõ ràng.

- [ ] **Step 1: Viết test thất bại**

Tạo `backend/tests/Feature/Simulation/VerifyCompressionCommandTest.php`:

```php
<?php

declare(strict_types=1);

namespace Tests\Feature\Simulation;

use Tests\TestCase;

final class VerifyCompressionCommandTest extends TestCase
{
    public function test_command_is_registered_and_reports_status(): void
    {
        // Suite test chạy trên SQLite :memory: (backend/phpunit.xml) nên không có
        // TimescaleDB — lệnh phải báo rõ điều đó thay vì nổ.
        $this->artisan('worldos:verify-compression')
            ->expectsOutputToContain('TimescaleDB')
            ->assertExitCode(1);
    }
}
```

- [ ] **Step 2: Chạy test để xác nhận nó thất bại**

```bash
DC exec backend php artisan test --filter=VerifyCompressionCommandTest 2>&1 | tail -20
```

Expected: FAIL — `Command "worldos:verify-compression" is not defined.`

- [ ] **Step 3: Viết implementation tối thiểu**

Tạo `backend/app/Console/Commands/VerifyTimescaleCompressionCommand.php`:

```php
<?php

declare(strict_types=1);

namespace App\Console\Commands;

use Illuminate\Console\Command;
use Illuminate\Support\Facades\DB;
use Throwable;

/**
 * Xác minh universe_snapshots thực sự là hypertable và chính sách nén đang chạy.
 *
 * Migration bật TimescaleDB có nhánh bỏ qua im lặng khi extension vắng mặt, nên một
 * môi trường dùng PostgreSQL thường vẫn chạy được nhưng không có nén — và không ai biết.
 */
final class VerifyTimescaleCompressionCommand extends Command
{
    protected $signature = 'worldos:verify-compression';

    protected $description = 'Kiểm tra hypertable và chính sách nén TimescaleDB trên universe_snapshots';

    public function handle(): int
    {
        if (DB::connection()->getDriverName() !== 'pgsql') {
            $this->error('TimescaleDB cần PostgreSQL; kết nối hiện tại là '.DB::connection()->getDriverName().'.');

            return self::FAILURE;
        }

        try {
            $extension = DB::select("SELECT extversion FROM pg_extension WHERE extname = 'timescaledb'");
            if ($extension === []) {
                $this->error('TimescaleDB chưa được cài trên database này — snapshot đang lưu không nén.');

                return self::FAILURE;
            }
            $this->info('TimescaleDB '.$extension[0]->extversion.' đã cài.');

            $hypertable = DB::select(
                "SELECT hypertable_name FROM timescaledb_information.hypertables
                 WHERE hypertable_name = 'universe_snapshots'"
            );
            if ($hypertable === []) {
                $this->error('universe_snapshots KHÔNG phải hypertable.');

                return self::FAILURE;
            }
            $this->info('universe_snapshots là hypertable.');

            $jobs = DB::select(
                "SELECT job_id, schedule_interval FROM timescaledb_information.jobs
                 WHERE hypertable_name = 'universe_snapshots' AND proc_name = 'policy_compression'"
            );
            if ($jobs === []) {
                $this->error('Không có chính sách nén nào đang chạy.');

                return self::FAILURE;
            }
            $this->info('Chính sách nén đang hoạt động (job '.$jobs[0]->job_id.').');

            $stats = DB::select(
                "SELECT
                    count(*) FILTER (WHERE is_compressed) AS compressed,
                    count(*) AS total
                 FROM timescaledb_information.chunks
                 WHERE hypertable_name = 'universe_snapshots'"
            );
            $compressed = (int) ($stats[0]->compressed ?? 0);
            $total = (int) ($stats[0]->total ?? 0);
            $this->line("Chunk đã nén: {$compressed}/{$total}");

            return self::SUCCESS;
        } catch (Throwable $e) {
            $this->error('Không truy vấn được thông tin TimescaleDB: '.$e->getMessage());

            return self::FAILURE;
        }
    }
}
```

- [ ] **Step 4: Chạy test để xác nhận pass**

```bash
DC exec backend php artisan test --filter=VerifyCompressionCommandTest 2>&1 | tail -15
DC exec backend vendor/bin/pint --test 2>&1 | tail -5
```

Expected: test PASS.

Chạy lệnh thật trên database triển khai:

```bash
DC exec backend php artisan worldos:verify-compression
```

Expected trên môi trường đúng: bốn dòng `info`/`line` và exit 0. Nếu exit 1, đó là phát
hiện thật — ghi vào `.dev_status.md` và xử lý riêng, **không** sửa lệnh để nó im lặng.

- [ ] **Step 5: Commit**

```bash
git add backend/app/Console/Commands/VerifyTimescaleCompressionCommand.php backend/tests/Feature/Simulation/VerifyCompressionCommandTest.php
git commit -m "feat(backend): add worldos:verify-compression

The TimescaleDB migration silently skips hypertable conversion when the
extension is absent, so an environment can run uncompressed without anyone
noticing. This command turns that into a non-zero exit code."
```

---

## Task 3: Sửa tài liệu kiến trúc đang mô tả sai hiện trạng

**Files:**
- Modify: `WORLDOS_ARCHITECTURE_OVERVIEW.md` (gốc repo), mục "Performance Bottlenecks" (dòng ~142-166) và "Expected Performance" (dòng ~170-184)

**Interfaces:**
- Consumes: không có
- Produces: không có

Tài liệu hiện viết:

> **Narrative Generation (WORST)** — Triggered every tick (if enabled). Each call: ~30
> seconds (LLM API call). For 10,000 ticks: +5+ hours! Solution: Disable with
> `WORLDOS_NARRATIVE_MIN_TICK_INTERVAL=999999`

Điều này **không còn đúng**: `SimulationTickPipeline.php:77-88` đã dispatch
`PulseNarrativeJob` lên queue `narrative` từ đợt "C2 fix", nên sinh narrative không chặn
vòng tick. Tài liệu đang hướng dẫn người dùng tắt một tính năng vì một vấn đề đã được sửa.

- [ ] **Step 1: Xác nhận hiện trạng bằng chứng cứ**

```bash
sed -n '70,90p' backend/app/Modules/Simulation/Core/Runtime/SimulationTickPipeline.php
grep -rn "PulseNarrativeJob" backend/app --include=*.php
grep -n "narrative" backend/config/queue.php
```

Expected: thấy `PulseNarrativeJob::dispatch(...)` và tên queue `narrative`. Ghi lại số
dòng để trích dẫn trong tài liệu.

- [ ] **Step 2: Sửa mục "Performance Bottlenecks"**

Thay mục 1 trong `WORLDOS_ARCHITECTURE_OVERVIEW.md` bằng:

```markdown
1. **Narrative Generation** — ĐÃ XỬ LÝ (async)
   - `SimulationTickPipeline` dispatch `PulseNarrativeJob` lên queue `narrative`
     thay vì gọi đồng bộ (xem `SimulationTickPipeline.php:77-88`)
   - Vòng tick không còn bị chặn bởi LLM call
   - Cần chạy `worker` container để job được xử lý; nếu không, chronicle sẽ dồn
     trong queue chứ không làm chậm mô phỏng
   - `WORLDOS_NARRATIVE_MIN_TICK_INTERVAL` giờ chỉ điều tiết tần suất chronicle,
     KHÔNG còn cần đặt 999999 để chạy batch nhanh
```

Thay mục 2 bằng:

```markdown
2. **Database I/O** — ĐÃ GIẢM
   - `universe_snapshots` là TimescaleDB hypertable, `chunk_time_interval = 1000`,
     nén theo `universe_id` sau 5000 tick
     (xem `database/migrations/2025_02_27_000000_enable_timescaledb.php:43-45`)
   - Migration BỎ QUA IM LẶNG khi extension vắng mặt — chạy
     `php artisan worldos:verify-compression` để xác nhận môi trường thực sự có nén
   - `world.snapshot_interval` cho phép ghi thưa hơn 1 hàng/tick
```

- [ ] **Step 3: Sửa mục "Expected Performance"**

Thay toàn bộ mục bằng:

```markdown
## Expected Performance

- Mỗi tick: 50–100ms (chi phối bởi gRPC round-trip tới Rust engine)
- 10 000 tick: ~8–16 phút
- Sinh narrative chạy bất đồng bộ trên queue `narrative`, không cộng vào thời gian trên

**Điều kiện để đạt con số này:**
- Container `worker` đang chạy (xử lý queue)
- `WORLDOS_STATE_CACHE_DRIVER=redis`
- TimescaleDB thực sự đang nén — xác nhận bằng `php artisan worldos:verify-compression`
```

- [ ] **Step 4: Xác nhận tài liệu khớp mã nguồn**

```bash
grep -n "999999" WORLDOS_ARCHITECTURE_OVERVIEW.md || echo "SACH: khong con huong dan tat narrative"
grep -n "5+ hours\|30 seconds" WORLDOS_ARCHITECTURE_OVERVIEW.md || echo "SACH: khong con con so cu"
```

Expected: cả hai in `SACH`.

Kiểm tra các tài liệu khác có lặp lại thông tin cũ không:

```bash
grep -rn "WORLDOS_NARRATIVE_MIN_TICK_INTERVAL" --include='*.md' . | grep -v docs/superpowers/plans
```

Sửa mọi chỗ còn mô tả nó như cách chữa cháy hiệu năng.

- [ ] **Step 5: Commit**

```bash
git add WORLDOS_ARCHITECTURE_OVERVIEW.md
git commit -m "docs: correct stale performance claims in the architecture overview

The document described narrative generation as blocking the tick loop for
30s per pulse and told readers to disable it, but SimulationTickPipeline has
dispatched PulseNarrativeJob to a queue since the C2 fix. It also omitted
that universe_snapshots is already a compressed hypertable, and that the
enabling migration skips silently when the extension is absent."
```

---

## Nghiệm thu P4

```bash
DC exec backend php artisan test 2>&1 | tail -20
DC exec backend vendor/bin/pint --test 2>&1 | tail -5
DC exec backend php artisan worldos:verify-compression
DC exec engine cargo test -p worldos-core --test golden_master 2>&1 | tail -5
```

**Điều kiện đạt:**

- [ ] Một tick sinh tối đa 1 lượt ghi `universe_snapshots`
- [ ] `worldos:verify-compression` exit 0 trên môi trường triển khai (hoặc phát hiện được
      ghi lại trong `.dev_status.md` nếu exit 1)
- [ ] `WORLDOS_ARCHITECTURE_OVERVIEW.md` không còn hướng dẫn đặt
      `WORLDOS_NARRATIVE_MIN_TICK_INTERVAL=999999`
- [ ] Golden master **không đổi** — plan này không chạm kernel
- [ ] `.dev_status.md` đã cập nhật

**Đo hiệu quả thực tế** — trước và sau Task 1:

```bash
DC exec backend php artisan tinker --execute="
\$t = microtime(true);
app(\App\Modules\Simulation\Actions\AdvanceSimulationAction::class)->execute(1, 200);
echo 'ms/tick: ' . round((microtime(true) - \$t) * 1000 / 200, 2) . PHP_EOL;
"
```
