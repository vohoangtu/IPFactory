# WorldOS 2.0.0

Bản này chuyển orchestrator từ Laravel PHP sang Laravel Rust (`backend-rs`). Kernel mô phỏng Rust (`worldos-grpc`) vẫn là process riêng. Mã PHP còn trong repo nhưng không chạy ở profile mặc định.

## Migration / Di chuyển

- API đi qua Nginx vào `backend_rs` (cổng 8088). Engine vẫn nhận gRPC `Advance` ở `50051`.
- Auth Sanctum giữ dạng `{id}|{plain}`, SHA-256, ability, hạn token.
- Nhịp `worldos:pulse` chạy trong container `backend_rs_scheduler`. PHP không còn lịch pulse.
- Sau tick, Rust điều chỉnh axiom khi universe trì trệ (cùng ngưỡng `StagnationDetector` và cú sốc `CorrectionAction`). Regulator, scheduler đa vũ trụ và EvolutionarySpark chạy quanh `Advance`.
- Wavefunction, informational mass, topology, consciousness và ascension dùng công thức projector PHP trên `state_vector`.

## Breaking changes / Thay đổi không tương thích

- `docker compose -f deployment/docker-compose.prod.yml up` không khởi động `backend`, `scheduler`, `worker`. Ba service đó thuộc profile `legacy-php`.
- Route chưa có handler Rust trả 404 của orchestrator, không còn vào PHP-FPM.
- Hàng đợi `jobs` của PHP không được worker Rust thực thi. Payload serialize của PHP không đọc được.
- `POST /api/ai/chat` cần một key trong `ai_key_pool`. Không có key thì 503.
- Social engine, Neo4j và Narrative Loom không bị sửa. Social engine vẫn AGPL và không nằm trên đường smoke.

## Ops

1. Drain hàng PHP trước khi tắt profile cũ: để `worker` chạy đến khi `SELECT COUNT(*) FROM jobs` bằng 0. Đừng xóa hàng đang chờ.
2. Bật lại PHP chỉ khi cần: `docker compose -f deployment/docker-compose.prod.yml --profile legacy-php up -d backend scheduler worker`.
3. Biến môi trường orchestrator: `DATABASE_URL`, `ENGINE_GRPC_URL`, `CENTRIFUGO_URL`, `CENTRIFUGO_API_KEY`, `CENTRIFUGO_SECRET`, `APP_KEY`, `LOOM_SHARED_SECRET`, `LOOM_URL`, `WORLDOS_RULES_DSL`, `WORLDOS_TICK_BUDGET`.
4. `APP_KEY` phải là key Laravel (`base64:...`) nếu cần giải mã key AI cũ.
5. `CENTRIFUGO_SECRET` phải trùng `hmac_secret_key` của Centrifugo.

## Known limitations / Giới hạn đã biết

- Sau advance, Rust kéo trait, tick tổ chức và ghi ma sát ngoại giao. `SimulationRng::nextFloat` của PHP 8 trả 0 (hằng SplitMix không vừa `PHP_INT_MAX`), nên nhiễu trait là -0.01. Các nhánh PHP gọi `mt_rand` (tên tự phát, cult, rebel, life event) không được chạy lại.
- Neo4j chỉ được đồng bộ khi có `NEO4J_URL`. Không có biến này thì cạnh nằm ở Postgres `graph_outbox`.
- `mutation_history_size` đếm thư mục con của `WORLDOS_MUTATION_DIR` cộng số hàng `rule_mutations`.
- Chưa gắn tag và chưa merge PR.

---

# WorldOS 2.0.0 (English)

This release moves the orchestrator from Laravel PHP to Laravel Rust (`backend-rs`). The Rust simulation kernel stays a separate `worldos-grpc` process. The PHP tree remains in the repository and does not start on the default Compose profile.

## Migration

- Nginx sends `/api` to `backend_rs` on port 8088. The engine still accepts gRPC `Advance` on `50051`.
- Sanctum tokens stay `{id}|{plain}` with SHA-256, abilities, and expiry.
- `worldos:pulse` runs in `backend_rs_scheduler`. The PHP pulse schedule is gone.
- After a tick, Rust applies the PHP stagnation shock when entropy and stability barely move for 10 ticks. The regulator, multiverse scheduler, and evolutionary spark run around `Advance`.
- Wavefunction, informational mass, topology, consciousness, and ascension use the PHP projector formulas on `state_vector`.

## Breaking changes

- `docker compose -f deployment/docker-compose.prod.yml up` does not start `backend`, `scheduler`, or `worker`. Those services belong to the `legacy-php` profile.
- Routes without a Rust handler return the orchestrator's 404. They no longer reach PHP-FPM.
- Rust does not execute the PHP `jobs` table. Those payloads are PHP-serialized.
- `POST /api/ai/chat` needs a row in `ai_key_pool`. An empty pool returns 503.
- The social engine, Neo4j, and Narrative Loom are unchanged. The social engine stays AGPL and is off the smoke path.

## Ops

1. Drain PHP jobs before leaving the legacy profile: keep `worker` running until `SELECT COUNT(*) FROM jobs` is 0. Do not delete pending rows.
2. Start PHP only when needed: `docker compose -f deployment/docker-compose.prod.yml --profile legacy-php up -d backend scheduler worker`.
3. Orchestrator environment: `DATABASE_URL`, `ENGINE_GRPC_URL`, `CENTRIFUGO_URL`, `CENTRIFUGO_API_KEY`, `CENTRIFUGO_SECRET`, `APP_KEY`, `LOOM_SHARED_SECRET`, `LOOM_URL`, `WORLDOS_RULES_DSL`, `WORLDOS_TICK_BUDGET`.
4. `APP_KEY` must be the Laravel key (`base64:...`) to decrypt existing AI keys.
5. `CENTRIFUGO_SECRET` must match Centrifugo's `hmac_secret_key`.

## Known limitations

- Psychology, SocialGraph, and Institutions now apply the cognitive pull, institution tick, and diplomacy friction after advance. PHP 8 `SimulationRng::nextFloat` returns 0 because the SplitMix constants exceed `PHP_INT_MAX`, so trait noise is -0.01. Paths that call `mt_rand` (spontaneous names, cults, rebels, life-event rolls) are not replayed.
- Neo4j sync runs only when `NEO4J_URL` is set. Otherwise relationship rows stay in Postgres `graph_outbox`.
- Some observatory screens (psyche, civilization) return the documented shape from the main tables, not every PHP relation.
- `mutation_history_size` counts subdirectories of `WORLDOS_MUTATION_DIR` (default `storage/app/simulation/mutated_rules`) plus rows in `rule_mutations`.
- This revision is not tagged and the pull request is not merged.
