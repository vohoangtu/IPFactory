# Vận hành WorldOS

## Secret

`deployment/gen-secrets.sh` in ra các biến bắt buộc. Compose production không có mật khẩu mặc định. Chỉ Nginx lắng nghe cổng 80.

## Sao lưu

`deployment/backup.sh <thư mục>` ghi `postgres-<utc>.dump` bằng `pg_dump --format=custom`.

Khi chạy trong stack, đặt `BACKUP_VIA_COMPOSE=1` và `COMPOSE_FILE`. Script dùng `docker compose exec postgres`. Khi `DATABASE_URL` có sẵn và không đặt `BACKUP_VIA_COMPOSE`, script gọi `pg_dump` trên máy đó.

Neo4j: cùng script xuất một bản cypher các cạnh nếu `NEO4J_PASSWORD` có giá trị và stack compose đang chạy. Đây là bản logic của đồ thị, không phải bản offline `neo4j-admin database dump`. Bản offline cần dừng database.

WAL: bật trên Postgres của compose bằng

```
archive_mode = on
archive_command = 'test ! -f /backup/wal/%f && cp %p /backup/wal/%f'
```

và một volume gắn vào `/backup/wal`. `pg_basebackup` lấy full backup; WAL trong thư mục đó phục hồi tới một thời điểm. `pg_dump` ở trên là bản logic, chạy được khi server đang mở.

## Khôi phục

`deployment/restore.sh <file.dump>` chạy `pg_restore --clean --if-exists` vào `DATABASE_URL` hoặc database `worldos` của compose.

Kiểm tra: sau restore, một hàng đã biết (ví dụ user smoke hoặc bảng `keep`) phải còn. CI của orchestrator tạo database tạm, dump, xóa, restore, rồi đọc lại giá trị `7`.

## Bộ nhớ vector

ChromaDB không được cài từ v2.2.1. v2.3.0 lưu ký ức trong bảng `loom_memories` (pgvector, 32 chiều) bằng `narrative-loom/sql/001_pgvector_memory.sql`. `LOOM_DATABASE_URL` trỏ tới Postgres hiện có. Extension `vector` nằm trong image Timescale dùng ở CI; nếu image tự dựng không có extension thì câu `CREATE EXTENSION vector` fail và bộ nhớ tắt.

## Metrics và log

- `GET /api/metrics` trên backend-rs, `GET /metrics` trên engine HTTP (`50052`) và trên Loom.
- Loom ghi log JSON khi `APP_ENV=production` (structlog).
- `OTEL_EXPORTER_OTLP_ENDPOINT` là địa chỉ gRPC (thường `http://otel-collector:4317`). backend-rs, engine và Loom export span qua OTLP khi biến này có giá trị. Gauge `worldos_otel_configured` thành 1.

## Schema mới không cần PHP

Bảng mới của Rust và Loom nằm trong SQL chủ động (`narrative-loom/sql/`). So sánh hai cách cài, khi máy có `psql`:

```
deployment/schema/compare-schema.sh
```

Script áp `deployment/schema/baseline.sql` vào hai database trống và so `pg_dump --schema-only`. Baseline hiện là schema pgvector. Bản tương đương đủ 156 migration PHP vẫn cần `php artisan migrate` trên một database rồi dump; script sẽ diff tiếp khi `PHP_SCHEMA_SQL` trỏ tới dump đó.
