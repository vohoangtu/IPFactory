# WorldOS Math Model Overhaul — Roadmap

> **For agentic workers:** Đây là **roadmap**, không phải plan thực thi. Mỗi mục P0–P4 có
> file plan riêng trong cùng thư mục. Dùng `superpowers:subagent-driven-development` hoặc
> `superpowers:executing-plans` trên từng plan con, theo đúng thứ tự ở §3.

**Goal:** Sửa các sai lệch toán học trong kernel mô phỏng WorldOS V6, làm hệ sinh ra thế
giới đa dạng và tái lập được, rồi lan toả nhất quán ra gRPC contract, Laravel API và
frontend.

**Architecture:** Kernel Rust là nguồn chân lý duy nhất của động lực học. Mọi thay đổi
ngữ nghĩa bắt đầu từ `worldos-core`, đi qua `simulation.proto`, tới DTO Laravel, rồi tới
type frontend — trong **cùng một PR** cho mỗi plan (quyết định: breaking in place).

**Tech Stack:** Rust 1.7x (workspace `engine/`), PHP 8.3 + Laravel 13, Next.js 16 +
React 19 + TypeScript, PostgreSQL 18 + TimescaleDB, Redis, Redpanda.

**Cơ sở phân tích:** `WORLDOS_MATHEMATICAL_MODEL.md` tại gốc repo (§8 phần kiểm chứng số,
§11 bảng 14 sai lệch). Mọi tham chiếu "phát hiện #N" dưới đây trỏ về bảng đó.

---

## 1. Global Constraints

Áp cho **mọi** plan con. Mỗi task ngầm định kế thừa mục này.

- **KHÔNG BAO GIỜ** chạy `composer`, `npm`, `cargo` trên máy host. Mọi lệnh chạy trong
  container. Shorthand: `DC` = `docker compose -f deployment/docker-compose.prod.yml`
- PHP giữ ở `^8.3` trong `composer.json` — không nâng cấp
- PHP: PSR-12, `declare(strict_types=1)`, lint bằng `DC exec backend vendor/bin/pint`
- TypeScript: strict mode, functional components
- Import feature chỉ qua public API `@/features/<name>`, không chạm internals
- Đặt tên: Action `{Verb}{Noun}Action`, Service `{Noun}Service`, Repository `{Noun}Repository`
- Rust: trait index **luôn** dùng hằng trong `engine/worldos-core/src/agent.rs`
  (`TRAIT_FEAR`, `TRAIT_VENGEANCE`, …), không hard-code số
- Rust: test đặt inline trong `#[cfg(test)] mod tests` cuối file — theo pattern sẵn có
- Kết thúc mỗi phiên: cập nhật `.dev_status.md` ở gốc repo
- Commit message tiếng Anh, thân bài tiếng Việt được
- **Không** thêm trailer `Claude-Session:` vào commit; giữ `Co-Authored-By:`

### Quy tắc riêng cho đợt này

- **Determinism là bất biến.** Sau P0, mọi code mới trong đường chạy mô phỏng bị **cấm**
  dùng `rand::random`, `thread_rng`, `SystemTime`, `Instant` để sinh giá trị ảnh hưởng
  state. Chỉ dùng `worldos_core::rng`. P0 Task 6 dựng lưới chắn CI cho việc này.
- **Mọi thay đổi động lực học phải re-baseline golden master** trong cùng commit, kèm
  một dòng giải thích *vì sao* hash đổi. Golden master đổi mà không giải thích = reject.
- **Breaking API in place**: Rust → proto → Laravel DTO → FE types phải đi cùng một PR.
  Không để một tick nào tồn tại trạng thái proto và FE lệch nhau.

---

## 2. Bản đồ lan toả API và frontend

Đây là phần bạn cần nắm trước khi bắt đầu: thay đổi nào chạm tới đâu.

### 2.1 Chuỗi hợp đồng

```
engine/worldos-core/src/types.rs        ← nguồn chân lý (serde)
  ↓ serialize thành state_vector JSON
engine/proto/worldos/simulation.proto   ← contract gRPC
  ↓ tonic/prost sinh code
engine/worldos-grpc/src/transport_grpc.rs
  ↓ gRPC :50051
backend/app/Modules/Simulation/Core/Supervisor/EngineDriver.php
  ↓ mảng PHP
backend/app/Modules/Simulation/Core/Supervisor/SnapshotManager.php
  ↓ bảng universe_snapshots (cột state_vector JSON, metrics JSON)
backend/app/Modules/{WorldOS,Simulation,Intelligence}/routes/api.php + Controllers
  ↓ JSON envelope
frontend/src/shared/types/api.ts        ← type contract FE
  ↓ takeData() + React Query
frontend/src/features/*/
```

### 2.2 Ma trận ảnh hưởng theo plan

| Plan | Rust kernel | proto | Laravel | FE types | FE components |
|---|---|---|---|---|---|
| **P0** RNG | ✅ nặng | ✅ +1 field | ⬜ không | ⬜ không | ⬜ không |
| **P3** Ngữ nghĩa | ✅ nặng | ⬜ không | ✅ DTO | ✅ **breaking** | ✅ ~8 file |
| **P1** Đa dạng hoá | ✅ nặng | ✅ +genome | ✅ config | ✅ additive | ✅ ~4 file |
| **P2** Hiệu chuẩn | ✅ mới | ✅ +RPC | ✅ mới | ✅ mới | ✅ màn hình mới |
| **P4** Hạ tầng | ⬜ không | ⬜ không | ✅ migration+job | ⬜ không | ⬜ không |

### 2.3 Các file frontend bị chạm (khảo sát thực tế)

33 file có tham chiếu `entropy|sci|civ_fields|pressures|instability`. Nhóm theo mức độ:

**Hợp đồng (bắt buộc sửa cùng PR):**
- `shared/types/api.ts` — `Snapshot`, `SnapshotDetail`, `WavefunctionData.wavefunction.{fields,pressures}`, `BranchComparisonSide`, `MultiverseWorld.sci`, `MultiverseUniverse.sci`
- `shared/types/domain.ts` — `entropy`, `stability`
- `shared/store/simStore.ts` + test kèm theo
- `shared/realtime/__tests__/useUniverseChannels.test.ts` — payload envelope

**Hiển thị (sửa theo P3):**
- `features/wavefunction/components/{WavefunctionGauges,WavefunctionLens,EntropyChart,AutopoiesisStatus}.tsx`
- `features/wavefunction/{api/queries.ts,hooks/index.ts,index.ts}` + 1 test
- `features/civilization/{types.ts,components/CivilizationLens.tsx}` + 2 test
- `features/chronicle/components/MetricsSparkline.tsx`
- `features/multiverse/components/ConstellationView.tsx` + test

**Hiển thị (sửa theo P1 — pressures lần đầu có giá trị khác 0):**
- `features/wavefunction/components/WavefunctionLens.tsx` (mục `pressures`)
- `features/simulation/components/{UniverseStatusPanel,SnapshotPanel,ForkPanel}.tsx`
- `features/simulation/components/CreateUniverseForm.tsx` (nhập genome)

**Chỉ đọc, không cần sửa:** `features/cinema/components/CameraRenderer.tsx`,
`features/narrative-runtime/*`, `features/admin/*` — dùng `Record<string, unknown>`
nên không vỡ kiểu. Vẫn phải kiểm tra bằng mắt sau P3.

### 2.4 Rủi ro dữ liệu cũ

`universe_snapshots` chứa `state_vector` của **ngữ nghĩa cũ**. Sau P3, giá trị
`civ_fields` trong snapshot cũ thấp hơn ~60% so với snapshot mới → biểu đồ lịch sử sẽ có
một bậc nhảy tại tick chuyển đổi.

Quyết định: **không backfill**. Thay vào đó P3 Task 8 thêm cột
`universe_snapshots.schema_version` (mặc định 1, giá trị mới 2) và FE hiển thị dải cảnh
báo khi biểu đồ bắc qua ranh giới version. Backfill 10k+ hàng JSON đắt hơn giá trị nhận
được, và dữ liệu cũ dù sao cũng sinh từ RNG không tái lập.

---

## 3. Thứ tự thực thi

```
P0 (kernel, 1-2 ngày)
 └─→ P3 (ngữ nghĩa + API/FE breaking, 3-4 ngày)
      └─→ P1 (đa dạng hoá, 3-4 ngày)
           └─→ P2 (hiệu chuẩn genome, 5-7 ngày)

P4 (hạ tầng, 2 ngày) ── độc lập, chạy song song bất cứ lúc nào
```

**Vì sao thứ tự này:**

- **P0 trước tất cả.** Không có tái lập thì không viết được golden-master test, và mọi
  so sánh "trước/sau" ở P1/P3 chỉ là nhiễu RNG. P0 cũng là plan duy nhất không chạm
  API — làm xong là có nền vững mà không phải điều phối FE.
- **P3 trước P1.** Cả hai chạm `shared/types/api.ts`. Làm P3 trước để đợt breaking change
  xảy ra **một lần**; P1 sau đó chỉ thêm field (additive), không phải sửa lại chỗ vừa sửa.
- **P1 trước P2.** Hàm mục tiêu của P2 đo *đa dạng giữa các zone*. Chạy P2 khi hệ vẫn
  đang đồng nhất hoá thì search sẽ tối ưu vào một không gian tham số cụt.
- **P4 độc lập.** Không chạm động lực học. Giao cho người khác làm song song.

### Định nghĩa "xong" cho từng plan

| Plan | Điều kiện nghiệm thu |
|---|---|
| P0 | 2 lần chạy 1000 tick cùng seed → hash state giống hệt; test thống kê xác nhận khoảng cách black-swan không còn hằng số; CI chặn `rand::random` |
| P3 | `civ_fields` xuất ra API khớp đúng công thức §3.4 của tài liệu toán học; `DC exec frontend npm run check` sạch; không còn mã chết đã liệt kê |
| P1 | Phương sai không gian của `entropy` giữa các zone tại tick 2000 > 0.05 trên ≥8/10 seed; 5 trường `pressures` khác 0 tại tick 500 |
| P2 | Search 200 genome cho ra genome có `J` cao hơn baseline ≥20%; UI so sánh được 2 genome cạnh nhau |
| P4 | Dung lượng `universe_snapshots` giảm ≥70% sau nén; sinh narrative không còn chặn vòng tick |

---

## 4. Danh mục plan con

| File | Nội dung |
|---|---|
| `2026-08-04-worldos-math-p0-deterministic-rng.md` | Counter-based RNG, xoá `rand::random`, golden master, lưới chắn CI |
| `2026-08-04-worldos-math-p3-semantics.md` | Φ phái sinh, attractor dùng BFS, nối lây lan niềm tin theo `O(\|E\|)`, xoá mã chết, cập nhật DTO + FE |
| `2026-08-04-worldos-math-p1-heterogeneity.md` | Genome theo vùng, số hạng nguồn cho pressure/emotion, làm mềm ngưỡng |
| `2026-08-04-worldos-math-p2-genome-calibration.md` | Bộ đo chất lượng quỹ đạo, hàm mục tiêu J, vòng search, UI so genome |
| `2026-08-04-worldos-math-p4-infra.md` | Timescale hypertable + compression, narrative chuyển sang queue |

---

## 5. Chiến lược rollback

Mỗi plan con là một nhánh riêng, merge bằng squash. Nếu một plan gây hồi quy sau khi
merge:

1. Revert commit squash — kernel về trạng thái trước, proto về trước
2. Golden-master test của plan trước đó phải pass lại **ngay** — đây là tín hiệu xác
   nhận revert sạch
3. Snapshot đã sinh với `schema_version` mới không cần xoá; FE đã revert sẽ đọc chúng
   theo ngữ nghĩa cũ và hiển thị sai — chấp nhận được trong cửa sổ rollback, vì
   `schema_version` cho phép phát hiện

**Không revert P0.** Nếu P0 có vấn đề thì sửa tiến lên, vì mọi plan sau đều dựng trên nó
và golden master của chúng sẽ vô hiệu nếu tính tái lập biến mất.
