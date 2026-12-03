# Schema đã có — không migrate lại

`backend-rs` đọc Postgres/Timescale mà Laravel PHP đã tạo bằng 156 file trong `backend/database/migrations`. Process Rust **không** đăng ký `with_migrations` và **không** được chạy lệnh migrate.

## Bảng `migrations`

Laravel PHP ghi lịch sử vào bảng `migrations` với cột `id`, `migration`, `batch`.

Laravel Rust 0.1.5 ghi vào **cùng tên bảng** và cùng hai cột `migration`, `batch` (xem `laravel-rust-database` `migrations.rs`: `INSERT INTO migrations (migration, batch)`). Nếu ai đó chạy migrate của framework trên database WorldOS, các hàng PHP và hàng Rust sẽ trộn vào một lịch sử, và framework có thể tạo bảng `users` / `jobs` của skeleton.

Vì vậy:

- File này không chứa migration Rust.
- `src/app.rs` không gọi `with_migrations`.
- Compose không có bước migrate cho `backend_rs`.
- Bảng `migrations` hiện tại vẫn là sổ của PHP.

## Timestamp và issue #557

[laravel/rust-framework#557](https://github.com/laravel/rust-framework/issues/557) (đang mở ngày 2026-12-02): cột `timestamp()` của framework không có timezone, nhưng kiểu `Timestamp` bind thành `timestamptz`, nên index có thể không được dùng.

Cột `created_at` / `updated_at` do `$table->timestamps()` của Laravel PHP trên PostgreSQL là `timestamp without time zone`. Lát cắt này không bind kiểu `Timestamp`. Mọi cột thời gian đọc bằng `::text`. Mọi ghi dùng `CURRENT_TIMESTAMP` trong SQL, không bind một giá trị thời gian từ Rust.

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
