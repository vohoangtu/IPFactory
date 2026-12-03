# backend-rs

Orchestrator WorldOS viết bằng [Laravel Rust](https://laravel.com/rust) **0.1.5** (beta). Process này đứng cạnh Laravel PHP. Nginx chỉ đưa bốn path sang đây:

- `POST /api/auth/login`, `POST /api/auth/register`, `POST /api/auth/logout`, `GET /api/auth/me`
- `GET /api/worldos/universes`
- `GET /api/worldos/universes/{id}`
- `GET /api/worldos/universes/{id}/snapshots`
- `GET /api/worldos/universes/{id}/metrics`
- `GET /api/worldos/universes/{id}/actors`
- `GET /api/worldos/universes/{id}/chronicles`
- `GET /api/worldos/chronicles/{id}`
- `POST /api/worldos/universes`, `POST .../toggle-status`, `DELETE /api/worldos/universes/{id}` (cần token, ability `*` hoặc `world:write`)
- `GET /api/worldos/worlds`
- `POST /api/worldos/simulation/advance` (cần Bearer token Sanctum, ability `*` hoặc `simulation:advance`)

Path khác vẫn vào PHP. Advance gọi engine bằng gRPC (`ENGINE_GRPC_URL`, mặc định `http://engine:50051`) từ `engine/proto/worldos/simulation.proto`.

Không chạy migration. Đọc schema sẵn có. Xem `SCHEMA.md`.

```bash
cd backend-rs
cargo test
```

Toolchain khóa ở `rust-toolchain.toml` (1.100.1, trên MSRV 1.99 của `laravel-rust`). Cùng kênh được ghi ở `engine/rust-toolchain.toml`.

Biến môi trường: `.env.example`. Trong Compose, service tên `backend_rs`, nghe `0.0.0.0:8088`.
