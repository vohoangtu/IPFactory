# Nâng lên WorldOS 2.4.0

Bản này gỡ ứng dụng Laravel PHP và profile `legacy-php`. Orchestrator còn lại là `backend-rs`.

## Trước khi nâng

1. Trên bản đang chạy (2.3.0 hoặc cũ hơn), để container `worker` của profile `legacy-php` chạy đến khi hàng đợi trống. Đừng xóa hàng đang chờ.
2. Kiểm tra:

```
DATABASE_URL=postgres://... sh deployment/check-jobs-empty.sh
```

Lệnh in `jobs empty` và thoát 0 khi bảng không còn hoặc không tồn tại. Thoát 1 khi `COUNT(*)` lớn hơn 0. Khi đó chưa nâng.

3. Sau khi lệnh trả 0, dừng stack cũ rồi lên 2.4.0. `docker compose -f deployment/docker-compose.prod.yml up` không còn service `backend`, `scheduler`, `worker`.

`laravel-rust` giữ `0.1.5`. [Issue #557](https://github.com/laravel/rust-framework/issues/557) và [issue #424](https://github.com/laravel/rust-framework/issues/424) còn mở, nên chưa có bản mới để nâng.

Schema Postgres của 156 migration cũ nằm ở `deployment/schema/baseline.sql`. Cài mới áp file đó, không cần PHP.
