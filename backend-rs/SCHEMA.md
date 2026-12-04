# Schema đã có — không migrate lại

`backend-rs` đọc schema trong `deployment/schema/baseline.sql` (dump của 156 migration PHP). Process Rust **không** gọi `laravel::db::migrations!` của laravel-rust 0.2 và **không** được chạy migrate. Macro đó từ 0.2 phải khai báo ở mức module (`migrations!(fn migrations = "...")`); WorldOS không dùng vì sẽ ghi vào cùng bảng `migrations`.

## Bảng `migrations`

Laravel PHP ghi lịch sử vào bảng `migrations` với cột `id`, `migration`, `batch`.

Laravel Rust 0.2 vẫn ghi vào **cùng tên bảng** và cùng hai cột `migration`, `batch`. Nếu ai đó chạy migrate của framework trên database WorldOS, các hàng cũ và hàng Rust sẽ trộn, và framework có thể tạo bảng `users` / `jobs` theo schema của nó.

Vì vậy:

- File này không chứa migration Rust.
- `src/app.rs` không gọi `with_migrations`.
- Compose không có bước migrate cho `backend_rs`.
- Bảng `migrations` hiện tại vẫn là sổ của PHP.

## Timestamp và issue #557

[laravel/rust-framework#557](https://github.com/laravel/rust-framework/issues/557) vẫn mở (PR #567 chưa merge, kiểm tra 2026-12-04): cột `timestamp()` không có timezone, nhưng kiểu `Timestamp` bind thành `timestamptz`.

Workaround giữ nguyên trên 0.2: mọi cột thời gian đọc bằng `::text`. Mọi ghi dùng `CURRENT_TIMESTAMP` trong SQL, không bind một giá trị thời gian từ Rust.

[Issue #424](https://github.com/laravel/rust-framework/issues/424) vẫn mở. Bảng `jobs` trong baseline là schema PHP: `reserved_at`, `available_at`, `created_at` là số giây Unix, không phải `timestamp`. `laravel-rust` 0.2 tạo bảng mới với `timestamp` và index `(queue, id)`. WorldOS không đổi kiểu cột. Baseline thêm `jobs_queue_id_index` trên `(queue, id)` cạnh `jobs_queue_index`. Hàng đợi đang dùng là `QUEUE_CONNECTION=sync`, không đọc bảng này.

## Bảng lát cắt này đụng

| Bảng | Việc |
|---|---|
| `universes` | Đọc danh sách/chi tiết. Advance cập nhật `current_tick`, `entropy`, `structural_coherence`, `state_vector`, `updated_at`. |
| `worlds` | Đọc, kể cả `axiom` và `world_seed` để nhét vào `WorldConfig` protobuf. |
| `universe_snapshots` | Đọc snapshot mới nhất. Advance `INSERT ... ON CONFLICT (universe_id, tick)`. |
| `myth_scars` | Đếm `anomaly_count` (`resolved_at_tick IS NULL`). |
| `users` | `POST /api/auth/login` và `register`. Mật khẩu là bcrypt, cùng thuật toán `Hash::make` của PHP. |
| `personal_access_tokens` | Token `{id}\|{plain}`, cột `token` là SHA-256 hex. `abilities` JSON (`["*"]` khi đăng nhập). `expires_at` null hoặc tương lai. `last_used_at` cập nhật khi cũ hơn một phút. `tokenable_type` là `App\Modules\WorldOS\Models\User`. |

Không tạo hypertable mới. Không đổi compression policy của Timescale.
