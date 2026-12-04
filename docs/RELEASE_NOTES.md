# WorldOS 2.5.0

Nâng orchestrator lên laravel-rust 0.2. Một database, sticky giữ mặc định. Nginx được tin là proxy.

- `laravel-rust = "0.2"`. Không gọi `migrations!`: macro 0.2 khai báo ở mức module (`fn migrations = "..."`), và chạy migrate sẽ ghi vào bảng `migrations` đã có. `src/app.rs` vẫn không đăng ký migration.
- `DB_STICKY=true` trong `.env.example` và compose. Không có replica, nên mặc định của 0.2 không đổi đường đọc.
- `TRUSTED_PROXIES` mặc định `10.0.0.0/8,172.16.0.0/12,192.168.0.0/16`. Nginx gửi `X-Forwarded-For` và `X-Forwarded-Proto`.
- Workaround [#557](https://github.com/laravel/rust-framework/issues/557) giữ nguyên: đọc thời gian bằng `::text`, ghi bằng `CURRENT_TIMESTAMP`. PR #567 chưa merge.
- [#424](https://github.com/laravel/rust-framework/issues/424) vẫn mở. Bảng `jobs` giữ cột số giây của PHP. Baseline thêm index `jobs_queue_id_index` trên `(queue, id)` cho poll của 0.2, không thay index cũ.

# WorldOS 2.5.0 (English)

The orchestrator moves to laravel-rust 0.2. There is one database, so sticky stays at the default. Nginx is a trusted proxy.

- `laravel-rust = "0.2"`. The app does not call `migrations!`. In 0.2 that macro is a module-level declaration (`fn migrations = "..."`), and running it would write the existing `migrations` table. `src/app.rs` still registers none.
- `DB_STICKY=true` is in `.env.example` and compose. There is no replica, so the 0.2 default does not change which connection serves reads.
- `TRUSTED_PROXIES` defaults to `10.0.0.0/8,172.16.0.0/12,192.168.0.0/16`. Nginx sends `X-Forwarded-For` and `X-Forwarded-Proto`.
- The [#557](https://github.com/laravel/rust-framework/issues/557) workaround stays: timestamps are read with `::text` and written with `CURRENT_TIMESTAMP`. PR #567 is not merged.
- [#424](https://github.com/laravel/rust-framework/issues/424) is still open. The `jobs` table keeps the PHP integer time columns. The baseline adds `jobs_queue_id_index` on `(queue, id)` for 0.2's poll and leaves the old index in place.

---

# WorldOS 2.4.0

Gỡ ứng dụng PHP. Loom lên LangChain 1.x và LangGraph 1.x. Biến cố đời đi qua Loom mà không chặn tick.

- Trước khi nâng, `deployment/check-jobs-empty.sh` phải in `jobs empty`. Còn hàng thì thoát 1. Hướng dẫn ở `docs/UPGRADE_V2_4.md`. Profile `legacy-php` và cây `backend/` không còn trong compose.
- `laravel-rust` giữ `0.1.5`. [Issue #557](https://github.com/laravel/rust-framework/issues/557) (timestamptz) và [issue #424](https://github.com/laravel/rust-framework/issues/424) (hàng đợi dùng chung với PHP) còn mở, nên chưa nâng.
- LangChain 1.5.2, LangGraph 1.2.25 và các gói đi kèm. `narrative-loom/audit-deferred.txt` đã xóa. `pip-audit` không còn danh sách bỏ qua.
- Frontend: Vitest như cũ, thêm Playwright smoke trang chủ (`npm run test:e2e`).
- Tick ghi `T{tick}: biến cố đã ghi.` ngay. `worldos:life-events` gọi `POST /life-events` của Loom sau. Loom trả câu LLM, hoặc câu cố định nếu không có model. Tick không chờ.

## Giới hạn

- Fixture `fixtures/php` vẫn chạy trong CI để khóa số ngẫu nhiên. Đó không phải ứng dụng Laravel.
- Smoke Playwright chỉ mở trang chủ.

# WorldOS 2.4.0 (English)

The PHP application is gone. Loom moves to LangChain 1.x and LangGraph 1.x. Life events go through Loom without blocking the tick.

- Before upgrading, `deployment/check-jobs-empty.sh` must print `jobs empty`. A remaining row exits 1. See `docs/UPGRADE_V2_4.md`. The `legacy-php` profile and the `backend/` tree are no longer in compose.
- `laravel-rust` stays at `0.1.5`. [Issue #557](https://github.com/laravel/rust-framework/issues/557) (timestamptz) and [issue #424](https://github.com/laravel/rust-framework/issues/424) (a queue shared with PHP) are still open, so it is not upgraded.
- LangChain 1.5.2, LangGraph 1.2.25, and the packages that travel with them. `narrative-loom/audit-deferred.txt` is deleted. `pip-audit` has no ignore list.
- The frontend keeps Vitest and adds a Playwright smoke of the home page (`npm run test:e2e`).
- The tick writes `T{tick}: biến cố đã ghi.` immediately. `worldos:life-events` calls Loom `POST /life-events` afterwards. Loom returns model text, or the fixed sentence when no model is available. The tick does not wait.

## Limitations

- The `fixtures/php` scripts still run in CI to lock the random numbers. They are not the Laravel application.
- The Playwright smoke only opens the home page.

---

# WorldOS 2.3.0

Bản vận hành. Sao lưu Postgres khôi phục được, bộ nhớ vector của Loom nằm trên pgvector, và phase ý kiến 40.000 actor xong trong một giây.

- `deployment/backup.sh` ghi `pg_dump` custom. `deployment/restore.sh` chạy `pg_restore`. CI tạo database tạm, ghi hàng `7`, dump, xóa, restore, rồi đọc lại. WAL dùng `archive_command` như `docs/OPERATIONS.md`. Neo4j xuất bản cypher các cạnh khi stack đang chạy.
- HK một chiều dùng sort và cửa sổ trượt. HK trên đồ thị chỉ lấy hàng xóm trong epsilon. Independent Cascade đi theo danh sách kề, mỗi cạnh một lần. Kết quả test cũ giữ nguyên. Bench 40.000 actor nằm trong `engine/worldos-core/tests/opinion_bench.rs`.
- `GET /api/metrics`, `GET /metrics` của engine và của Loom là văn bản Prometheus. Log JSON khi `APP_ENV=production` hoặc `LOG_FORMAT=json`. `OTEL_EXPORTER_OTLP_ENDPOINT` (gRPC, cổng 4317) export span từ backend-rs, engine và Loom.
- Bảng `loom_memories` (pgvector, 32 chiều) thay ChromaDB. `memory_manager` lưu và truy hồi bằng cosine. Migration `narrative-loom/sql/001_pgvector_memory.sql`. Đây là bảng nền cho RAG chronicle và wiki.
- `deployment/schema/baseline.sql` là `pg_dump --schema-only` sau 156 migration PHP. Cài mới áp file này, không cần PHP. CI migrate lại rồi so dump mới với baseline, và áp baseline lên một database trống.

## Giới hạn

- Baseline gồm schema do migration PHP tạo. Bảng `loom_memories` là migration riêng, áp sau baseline.

# WorldOS 2.3.0 (English)

Operations release. A Postgres dump restores, Loom vector memory sits on pgvector, and a 40,000-actor opinion step finishes within a second.

- `deployment/backup.sh` writes a custom `pg_dump`. `deployment/restore.sh` runs `pg_restore`. CI creates a side database, writes the row `7`, dumps, drops, restores, and reads it back. WAL uses `archive_command` as `docs/OPERATIONS.md` describes. Neo4j exports a cypher edge listing while the stack is up.
- One-dimensional HK uses a sort and a sliding window. Graph HK averages only neighbors inside epsilon. Independent Cascade walks an adjacency list, each edge once. Existing test results stay. The 40,000-actor bench is `engine/worldos-core/tests/opinion_bench.rs`.
- `GET /api/metrics`, the engine `GET /metrics`, and Loom `GET /metrics` are Prometheus text. JSON logs are on when `APP_ENV=production` or `LOG_FORMAT=json`. `OTEL_EXPORTER_OTLP_ENDPOINT` (gRPC, port 4317) exports spans from backend-rs, the engine, and Loom.
- Table `loom_memories` (pgvector, 32 dimensions) replaces ChromaDB. `memory_manager` stores and retrieves by cosine. Migration: `narrative-loom/sql/001_pgvector_memory.sql`. That table is the base for chronicle and wiki RAG.
- `deployment/schema/baseline.sql` is the `pg_dump --schema-only` after the 156 PHP migrations. A fresh install applies that file and does not need PHP. CI migrates again, diffs the new dump with the baseline, and applies the baseline to an empty database.

## Limitations

- The baseline is the schema the PHP migrations create. The `loom_memories` table is a separate migration applied after the baseline.

---

# WorldOS 2.2.1

Bản vá bảo mật P0. Secret mặc định không còn trong repo. Route nhạy cảm yêu cầu token. Đăng nhập bị giới hạn tần suất.

- `deployment/gen-secrets.sh` sinh secret ngẫu nhiên. Compose production dùng `${VAR:?}` cho Postgres, Redis, Neo4j, Centrifugo, `APP_KEY`, Loom. `.env.example` chỉ là chỗ trống.
- `backend-rs` thoát mã 78 nếu `APP_KEY` hoặc `CENTRIFUGO_SECRET` trùng chuỗi cũ hoặc quá ngắn. Production còn bắt buộc API key Centrifugo và Loom.
- Cổng 8000 của Centrifugo không publish ra host. Chỉ Nginx `:80`.
- Vai trò: user đầu tiên hoặc email trong `ADMIN_EMAILS` là admin (`*`). `OPERATOR_EMAILS` là operator. Còn lại là viewer (`read`). `ai-key-pool`, xóa log, settings, regulator chỉ dành cho admin. `WORLDOS_REGULATOR_ENABLED` mặc định tắt. `REGISTRATION_ENABLED` tắt khi `APP_ENV=production` nếu không đặt tường minh.
- `GET /api/ai-logs` và mọi route ngoài allowlist công khai cần token. Test đọc bảng route.
- Login và register: 6 lần mỗi phút theo email + IP, cộng zone Nginx `login_limit` 6 lần/phút.
- Bỏ `wasmtime` vì không còn chỗ gọi. CI chạy `cargo audit`, `npm audit --omit=dev --audit-level=high`, `pip-audit`, và `docker compose -f deployment/docker-compose.prod.yml config` rồi bật Postgres.
- Next.js 16.5.0, FastAPI 0.165, Uvicorn 0.55, python-dotenv 1.2.2, Pillow 13, FastEmbed 0.9.1, và các crate Rust còn bản vá (`rustls`, `openssl`, `h2`, `url`). Advisory LangChain/LangGraph chỉ hết ở dòng 1.x được ghi trong `narrative-loom/audit-deferred.txt` và để sang v2.4.0. Narrative Loom phụ thuộc `backend_rs`, không phụ thuộc PHP.

## Giới hạn

- Bộ nhớ vector của Loom tạm tắt. `chromadb` và `langchain-chroma` không được cài vì bản 1.5.9 vẫn còn advisory critical và chưa có bản vá. `EpisodicMemoryManager` thấy thiếu gói thì ghi log rồi bỏ qua `store_memory` và `retrieve_memories`. v2.3.0 bật lại trên Postgres hiện có bằng pgvector (extension của image Timescale hoặc image pgvector). `memory_manager` dùng `langchain-postgres` PGVector hoặc truy vấn trực tiếp, có migration tạo bảng và index, và test lưu rồi truy hồi. Đó cũng là nền cho RAG chronicle và wiki.
- Smoke e2e vẫn publish Centrifugo `:8000` trên máy CI để đọc history. Production thì không.
- Regulator không có route HTTP. Công tắc là biến môi trường, không phải ability trên request.

# WorldOS 2.2.1 (English)

P0 security patch. Known default secrets are gone. Sensitive routes require a token. Login is rate limited.

- `deployment/gen-secrets.sh` prints random secrets. Production compose requires Postgres, Redis, Neo4j, Centrifugo, `APP_KEY`, and the Loom secret via `${VAR:?}`. `.env.example` is placeholders only.
- `backend-rs` exits 78 when `APP_KEY` or `CENTRIFUGO_SECRET` is a former default or too short. Production also requires the Centrifugo API key and the Loom secret.
- Centrifugo port 8000 is not published. Nginx `:80` is the host entry.
- The first user, or an address in `ADMIN_EMAILS`, is admin (`*`). `OPERATOR_EMAILS` is operator. Everyone else is a viewer (`read`). The key pool, log deletion, settings, and the regulator are admin-only. `WORLDOS_REGULATOR_ENABLED` defaults off. `REGISTRATION_ENABLED` is off in production unless set explicitly.
- `GET /api/ai-logs` and every route outside the public allowlist need a token. A test reads the route table.
- Login and register allow 6 attempts per minute per email and IP, plus an Nginx `login_limit` zone at 6 per minute.
- `wasmtime` is removed because nothing called it. CI runs `cargo audit`, `npm audit --omit=dev --audit-level=high`, `pip-audit`, and `docker compose -f deployment/docker-compose.prod.yml config` followed by a Postgres start.
- Next.js 16.5.0, FastAPI 0.165, Uvicorn 0.55, python-dotenv 1.2.2, Pillow 13, FastEmbed 0.9.1, and the patched Rust crates (`rustls`, `openssl`, `h2`, `url`). LangChain and LangGraph advisories that need the 1.x line are listed in `narrative-loom/audit-deferred.txt` and wait for v2.4.0. Narrative Loom depends on `backend_rs`, not PHP.

## Limitations

- Loom vector memory is temporarily off. `chromadb` and `langchain-chroma` are not installed because 1.5.9 still has unfixed critical advisories. When the package is missing, `EpisodicMemoryManager` logs and skips `store_memory` and `retrieve_memories`. v2.3.0 turns it back on with pgvector on the existing Postgres (the Timescale image extension, or a pgvector image). `memory_manager` will use `langchain-postgres` PGVector or direct queries, with a migration for the table and index and a test that stores and retrieves a memory. That store is also the base for chronicle and wiki RAG.
- The e2e smoke still publishes Centrifugo `:8000` on the CI host so it can read history. Production does not.
- The regulator has no HTTP route. The switch is an environment variable, not a request ability.

---

# WorldOS 2.2.0

Worker gửi hàng `social_posts` sang Narrative Loom, nhận nội dung qua webhook sẵn có, rồi publish `social.post_written`. Phase ý kiến có thể lặp nhiều bước mỗi tick. Frontend có màn `/ops/social`.

- `worldos:social-posts` lấy bài `queued`, gọi `LOOM_URL/social/posts`, lùi lần thử khi lỗi. `task_id` cố định `social-post-{id}` nên webhook ghi một lần.
- Webhook `pipeline_done` kèm `social_post_id` lưu `content` và bắn Centrifugo. Không có `social_post_id` thì vẫn là chronicle như trước.
- `social.max_steps` và `social.convergence` trong axiom, hoặc body của cascade. Ngưỡng `<= 0` không dừng sớm. Independent Cascade vẫn một lần.
- Màn Social: chọn universe, mô hình, epsilon, xác suất, số bước, ngưỡng; biểu đồ phân bố và polarization theo tick; feed bài realtime.

## Giới hạn

- Loom thật không được gọi trong smoke. Smoke dùng mock trả câu `Harbor remembers.`
- Hội tụ chỉ dừng DeGroot và Hegselmann–Krause.

# WorldOS 2.2.0 (English)

A worker sends queued `social_posts` to Narrative Loom, stores the copy that comes back through the existing webhook, and publishes `social.post_written`. The opinion phase can take several steps per tick. The frontend adds `/ops/social`.

- `worldos:social-posts` claims `queued` rows, calls `LOOM_URL/social/posts`, and backs off on failure. The task id `social-post-{id}` makes the webhook write once.
- A `pipeline_done` webhook with `social_post_id` stores `content` and publishes Centrifugo. Without that field the webhook still records a chronicle.
- `social.max_steps` and `social.convergence` live on the axiom or the cascade body. A threshold `<= 0` does not stop early. Independent Cascade still runs once.
- The Social screen picks a universe, model, epsilon, probability, step cap, and threshold, then charts the distribution and polarization by tick, with a live post feed.

## Limitations

- Smoke uses a Loom mock that returns `Harbor remembers.` It does not call a real model.
- Early stop applies to DeGroot and Hegselmann–Krause.

---

# WorldOS 2.1.0

Phase ý kiến native trong `worldos-core`, thay sidecar đám đông đã gỡ. Không có mã GPL/AGPL. `Advance` của kernel không gọi phase này.

- Mô hình `degroot`, `hegselmann_krause`, `independent_cascade`. Chọn bằng `universes.axioms.social.model` hoặc `POST /api/v1/social/cascade`.
- Đồ thị là `actor_relationships`. Ý kiến nhiều chủ đề ở `actor_opinions`. RNG là `splitmix64(seed vũ trụ, tick, cạnh)`.
- Cascade ghi `graph_outbox`, đẩy Neo4j, và publish `social.cascaded`.
- `POST /api/v1/social/posts` xếp hàng nội dung cho Narrative Loom và trả 202. Mô phỏng không gọi LLM.
- Frontend v2.0.0 không có màn social để nối lại.

## Giới hạn

- Một tick chỉ đi một bước DeGroot hoặc HK, không lặp đến hội tụ. Hội tụ được kiểm trong unit test.
- Bài đăng chỉ vào hàng `social_posts`. Loom không bị gọi tự động.

# WorldOS 2.1.0 (English)

Native opinion dynamics in `worldos-core` replace the removed crowd sidecar. No GPL/AGPL code. Kernel `Advance` does not call this phase.

- Models: `degroot`, `hegselmann_krause`, `independent_cascade`, selected by `universes.axioms.social.model` or `POST /api/v1/social/cascade`.
- The graph is `actor_relationships`. Multi-topic opinions live in `actor_opinions`. Draws use `splitmix64(universe seed, tick, edge)`.
- A cascade writes `graph_outbox`, flushes Neo4j, and publishes `social.cascaded`.
- `POST /api/v1/social/posts` queues Narrative Loom copy and returns 202. The simulation does not call an LLM.
- v2.0.0 had no social screen to reconnect.

## Limitations

- A tick takes one DeGroot or HK step. Convergence is covered by the unit test, not by the tick.
- Posts stay in `social_posts`. Loom is not called automatically.

---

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
- Sidecar đám đông đã bị xóa khỏi repo. Narrative Loom không đổi.
- Mã nguồn là proprietary. Xem `LICENSE`.

## Ops

1. Drain hàng PHP trước khi tắt profile cũ: để `worker` chạy đến khi `SELECT COUNT(*) FROM jobs` bằng 0. Đừng xóa hàng đang chờ.
2. Bật lại PHP chỉ khi cần: `docker compose -f deployment/docker-compose.prod.yml --profile legacy-php up -d backend scheduler worker`.
3. Biến môi trường orchestrator: `DATABASE_URL`, `ENGINE_GRPC_URL`, `CENTRIFUGO_URL`, `CENTRIFUGO_API_KEY`, `CENTRIFUGO_SECRET`, `APP_KEY`, `LOOM_SHARED_SECRET`, `LOOM_URL`, `WORLDOS_RULES_DSL`, `WORLDOS_TICK_BUDGET`, `NEO4J_URL`, `NEO4J_USER`, `NEO4J_PASSWORD`.
4. `APP_KEY` phải là key Laravel (`base64:...`) nếu cần giải mã key AI cũ.
5. `CENTRIFUGO_SECRET` phải trùng `hmac_secret_key` của Centrifugo.

## Known limitations / Giới hạn đã biết

- Sau advance, Rust kéo trait bằng SplitMix 64-bit. PHP `SimulationRng::nextFloat` trả 0 và `CognitiveDynamicsEngine` đọc `aggressionField` không tồn tại; Rust sửa hai lỗi đó (nhiễu trong [-0.01, 0.01], nhóm Dominance kéo về `powerField`).
- Tên tự phát, cult, rebel, life event và giai cấp dùng Mt19937 của PHP 8, seed từ universe seed + tick + actor. Câu chữ life event do LLM viết không được gọi lại; Rust ghi một câu cố định.
- Neo4j nằm trong compose mặc định. `NEO4J_URL` mặc định là `http://neo4j:7474`. Hàng `graph_outbox` được đẩy khi Neo4j sống; lỗi thì lùi lần thử tới 60 giây.
- `mutation_history_size` đếm thư mục con của `WORLDOS_MUTATION_DIR` cộng số hàng `rule_mutations`.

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
- The crowd sidecar has been removed from the repository. Narrative Loom is unchanged.
- The source is proprietary. See `LICENSE`.

## Ops

1. Drain PHP jobs before leaving the legacy profile: keep `worker` running until `SELECT COUNT(*) FROM jobs` is 0. Do not delete pending rows.
2. Start PHP only when needed: `docker compose -f deployment/docker-compose.prod.yml --profile legacy-php up -d backend scheduler worker`.
3. Orchestrator environment: `DATABASE_URL`, `ENGINE_GRPC_URL`, `CENTRIFUGO_URL`, `CENTRIFUGO_API_KEY`, `CENTRIFUGO_SECRET`, `APP_KEY`, `LOOM_SHARED_SECRET`, `LOOM_URL`, `WORLDOS_RULES_DSL`, `WORLDOS_TICK_BUDGET`, `NEO4J_URL`, `NEO4J_USER`, `NEO4J_PASSWORD`.
4. `APP_KEY` must be the Laravel key (`base64:...`) to decrypt existing AI keys.
5. `CENTRIFUGO_SECRET` must match Centrifugo's `hmac_secret_key`.

## Known limitations

- After advance, Rust pulls traits with 64-bit SplitMix. PHP `SimulationRng::nextFloat` returns 0 and `CognitiveDynamicsEngine` reads a missing `aggressionField`; Rust fixes both (noise in [-0.01, 0.01], Dominance maps to `powerField`).
- Spontaneous names, cults, rebels, life events, and social class use PHP 8's Mt19937, seeded from the universe seed, tick, and actor. The LLM life-event sentence is not replayed; Rust stores a fixed line.
- Neo4j is in the default compose file. `NEO4J_URL` defaults to `http://neo4j:7474`. `graph_outbox` rows flush when Neo4j is up and back off up to 60 seconds after a failure.
- Some observatory screens (psyche, civilization) return the documented shape from the main tables, not every PHP relation.
- `mutation_history_size` counts subdirectories of `WORLDOS_MUTATION_DIR` (default `storage/app/simulation/mutated_rules`) plus rows in `rule_mutations`.
