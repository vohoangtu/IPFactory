# Kế hoạch nâng cấp WorldOS / IPFactory

Ngày khảo sát: **2026-12-03**. Phạm vi: đọc mã, lockfile, Docker, CI, OpenSpec, và các file ngữ cảnh (`AGENTS.md`, `CLAUDE.md`, `AI_CONTEXT.md`, `DEVELOPER_GUIDE.md`, `.dev_status.md`, `WORLDOS_*`).

**Quyết định chủ dự án, 2026-12-03:** chuyển orchestrator PHP sang Laravel Rust **ngay**, chấp nhận rủi ro beta. Lý do: orchestrator Rust gọi `worldos-grpc` bằng Tonic/protobuf, thay đường HTTP `50052`. Auth, Centrifugo, và các module khác được làm lại sau. Lát cắt đầu nằm ở `backend-rs/` (PR riêng, không chờ bản 1.0). Khuyến nghị "chờ stable" ở mục 5 bên dưới là đánh giá kỹ thuật lúc khảo sát; lộ trình thực thi theo quyết định này.

Thang effort dùng trong roadmap (không phải lịch ngày):

| Mức | Ý nghĩa |
|---|---|
| S | Một PR hẹp, hành vi sản phẩm giữ nguyên |
| M | Một cụm PR trong một subsystem, có bộ test đi kèm |
| L | Đụng nhiều module, hợp đồng API, hoặc golden master của engine |
| XL | Viết lại orchestrator hoặc đổi ranh giới service |

---

## 1. Tóm tắt sản phẩm

WorldOS V6 là nền mô phỏng thế giới nhiều tầng. Một vũ trụ có actor, đồ thị xã hội, tâm lý, thể chế, hệ sinh thái và biên niên sử diễn tiến theo epoch. Sản phẩm tách thành năm tiến trình chính, cộng hạ tầng:

| Phần | Vai trò thực tế trong repo |
|---|---|
| **Backend** `backend/` | Orchestrator. Laravel nhận lệnh, giữ PostgreSQL, gọi engine mỗi tick, phát sự kiện, phục vụ API cho UI. ~1158 file PHP trong `app/`, 156 migration, 10 module. |
| **Engine** `engine/` | Kernel mô phỏng tất định, viết bằng Rust. Workspace `worldos-core` (state, systems), `worldos-rules` (DSL + Wasmtime), `worldos-grpc` (server Tonic + HTTP Axum). gRPC `50051`, HTTP `50052`. |
| **Frontend** `frontend/` | Next.js App Router. Đài quan sát vũ trụ (`(observatory)`), rạp biên niên sử (`(cinema)`), màn vận hành (`(ops)`), login. 3D (React Three Fiber), đồ thị (React Flow), biểu đồ (Recharts), realtime (Centrifuge). |
| **Narrative Loom** `narrative-loom/` | FastAPI + LangGraph + Celery. Sinh narrative. API `:8001`, worker queue `narrative`. |
| **Social engine** `sim/social-engine/` | FastAPI bọc **MiroFish** (CAMEL / OASIS, Zep). Mô phỏng đám đông mạng xã hội. Nghe `:5001`. |
| **Deploy** `deployment/` | Docker Compose production: Postgres/Timescale, Redis Stack, Neo4j, Redpanda, Centrifugo, Nginx. Host chỉ publish Nginx `:80` và Centrifugo `:8000`. |

Luồng tick phía PHP vẫn mô tả năm pha (global, local, cascade, post-process, broadcast). Kernel Rust trong `engine/worldos-core/src/systems/mod.rs` chạy theo thứ tự khác: layer behavior → local update → global update → diffusion → post-process → history. Hai mô tả này cùng tồn tại và không khớp từng bước.

Ranh giới authority đã được chốt từ các spec trong `openspec/specs/` (Rust là nơi tính toán mô phỏng; PHP điều phối và lưu). Đó là quyết định đúng và nên giữ khi nâng cấp.

---

## 2. Stack và phiên bản đang khóa

Số liệu lấy từ lockfile ngày 2026-12-03, không phải từ con số trong tài liệu.

### Backend

| Thành phần | Khóa trong repo | Ghi chú 2026-12-03 |
|---|---|---|
| PHP constraint | `composer.json`: `^8.3` | Active support của 8.3 đã hết 2025-12-31. Security support đến 2027-12-31 ([php.net](https://www.php.net/supported-versions.php)). |
| Image runtime | `deployment/backend.prod.Dockerfile`: `php:8.4-fpm` **không pin patch** | 8.4 hết active support 2026-12-31. Image không cài `ext-grpc` (chỉ redis, pdo_pgsql, zip, opcache, pcntl, bcmath, sockets). |
| Laravel | `laravel/framework` **v13.5.0** | Dòng 13 vẫn là dòng hiện hành. Bản vá sau 13.5 đã có (advisory ghi mốc sửa 13.10–13.43). |
| Sanctum | v4.3.1 | Mutation route dùng `auth:sanctum`. |
| PHPUnit | 12.5.23 | Test SQLite `:memory:` (`backend/phpunit.xml`). |
| gRPC / protobuf PHP | `grpc/grpc` 1.80.0, `google/protobuf` v4.33.6 | Đường production đang cấu hình HTTP, xem mục health. |
| Neo4j client | `laudis/neo4j-php-client` 3.4.3 | |
| Redis | `predis/predis` v2.4.1 | |
| JWT | `firebase/php-jwt` v7.0.5 | |

`backend/package.json` là scaffold Vite + Tailwind 4 + `laravel-vite-plugin` + Vite 8. UI thật nằm ở `frontend/`. Không có `package-lock.json` nên `npm audit` trong `backend/` báo `ENOLOCK`.

### Frontend

| Thành phần | Lock | Latest xem ngày khảo sát |
|---|---|---|
| Next.js | **16.1.6** | 16.5.0. Dòng 16 là Active LTS (phát hành 2025-10-21). |
| React | 19.2.3 | 19 vẫn là dòng được hỗ trợ. |
| TypeScript | 5.9.3 | 5.x |
| Tailwind | 4.2.1 | v4 |
| TanStack Query | 5.91.2 | |
| Vitest | **2.1.9** | 5.1.2 |
| ESLint | 9.39.3 | 10.16.0 |
| Axios | **1.14.0** | cần ≥ 1.20.0 để ra khỏi dải advisory đang mở |
| three | 0.183.2 | |
| Node trong image | `node:20-bookworm-slim` | Node 20 EOL 2026-04-30. Node 26 là LTS active (đến 2027-10). Node 22 (máy dev từng dùng) còn security đến 2027-04-30. |
| `@types/node` | ^20 | Lệch với Node 22/26. |

`npm run dev` nghe cổng **5000**. Image production đặt `PORT=3000`. Nginx proxy `frontend:3000`.

### Engine

| Crate | Lock | Latest crates.io ngày khảo sát |
|---|---|---|
| Edition | 2021, không khai `rust-version` | Laravel Rust đòi Rust **1.99**. Máy audit có rustc **1.83.0** (2024-11-26). |
| tokio | 1.50.0 | |
| tonic / tonic-build | 0.12.3 | 0.14.9 |
| axum | 0.7.9 | 0.8.9 |
| prost | 0.13.5 | |
| wasmtime | **26.0.1** | **51.0.0** |
| rand | 0.8.5 | 0.10.4 |
| bincode | 1.3.3 | RUSTSEC đánh dấu unmaintained |
| serde | 1.0.228 | |
| Cargo.lock | version **4** | `cargo metadata --locked --no-deps` với cargo 1.83 thoát mã 0 (chỉ đọc metadata, không biên dịch). |
| Image | `lukemathwalker/cargo-chef:latest-rust-slim-bookworm` | Tag `latest` làm bản Rust của image trôi theo thời gian. |

`engine/Cargo.toml` còn `[patch.crates-io] tempfile` trỏ git rev `v3.15.0`.

`sim/Cargo.toml` khai workspace member `worldos-sim`, nhưng `sim/worldos-sim/` chỉ có `proto/simulation.proto`, không có `Cargo.toml`. Workspace này không build được.

### Narrative Loom

Python image `python:3.11-slim` (3.11 còn security đến tháng 10/2027; 3.13/3.14 là dòng mới hơn). Pin đáng chú ý:

| Gói | Pin | Latest PyPI |
|---|---|---|
| fastapi | 0.115.12 | 0.165.0 |
| langchain | 0.3.28 | 1.5.2 |
| langchain-core | 0.3.84 | (cùng dòng 1.x) |
| langgraph | **0.3.21** | **1.2.25** |
| pydantic | 2.11.3 | 2.14.4 |
| celery | 5.5.0 | 5.7.0 |
| chromadb | 1.5.7 | 1.5.9 |
| fastembed | 0.8.0 | |
| uvicorn | 0.34.0 | 0.55.0 |
| pytest | **không pin** | |

### Social engine

`pyproject.toml` đặt tên `mirofish-backend`, license **AGPL-3.0**, mô tả MiroFish. `requirements.txt` dùng khoảng phiên bản (`fastapi>=0.100`, `camel-oasis==0.2.5`, `camel-ai==0.2.78`, `fastembed==0.2.7`). `fastembed` 0.2.7 ở social engine và 0.8.0 ở Loom không chung một virtualenv. Repo gốc **không có file LICENSE**. Có `uv.lock` nhưng Docker cài từ `requirements.txt`.

### Hạ tầng

| Service | Image trong compose |
|---|---|
| Postgres | `timescale/timescaledb-ha:pg18` (tag major, không pin patch) |
| Redis | `redis/redis-stack-server:7.4.0-v3` |
| Redpanda | `redpandadata/redpanda:v25.3.10` |
| Neo4j | `neo4j:2026.02.3-community` |
| Centrifugo | `centrifugo/centrifugo:v6` |
| Nginx | `nginx:1.27-alpine` |
| Frontend image | Node 20, cổng 3000 |
| Bloom | `deployment/bloom.prod.Dockerfile` cũng Node 20, **không được compose tham chiếu** |

Secret mặc định ngay trong compose khi biến môi trường trống: Postgres `secret`, Redis `changeme_redis`, Neo4j `worldos_secret`, Centrifugo key/secret có chuỗi mặc định, `LOOM_SHARED_SECRET` mặc định `worldos-loom-shared-secret-change-me`. Nginx listen 80, không TLS.

---

## 3. Sức khỏe hiện tại

### 3.1 Môi trường audit này chạy được gì

Lệnh kiểm tra toolchain trên máy audit (không phải máy Incus mà `.dev_status.md` từng dùng):

```text
docker: không có
php, composer: không có
node v22.23.5, npm 10.9.9
rustc 1.83.0 (2024-11-26), cargo 1.83.0
python 3.12.3
```

Vì không có Docker, và quy ước repo cấm `composer` / `npm` / `cargo` trên host để build app, phiên này **không** chạy `php artisan test`, `npm run test`, `cargo test`, `pytest`, hay `docker compose up`. Kết quả pass/fail cuối cùng vẫn là số đã ghi ngày 2026-08-07 trong `.dev_status.md`. Bốn tháng không có lần đo lại.

Đã chạy được, dạng đọc lockfile / metadata:

| Lệnh | Kết quả |
|---|---|
| `cargo metadata --locked --no-deps` trong `engine/` | Exit 0. Cargo 1.83 đọc được lockfile v4. Không biên dịch, không chạy test. |
| `npm audit --json` trong `frontend/` | Exit 1. **6 critical, 15 high, 17 moderate, 1 low** (39 gói). |
| `npm audit` trong `backend/` | `ENOLOCK` — không có lockfile. |
| OSV `querybatch` cho 117 gói Packagist | 11 gói có advisory, trong đó `laravel/framework` 13.5.0 khớp 8 ID. |
| OSV cho 321 crate trong `engine/Cargo.lock` | 18 crate, nổi bật `wasmtime` 26.0.1 với 39 advisory. |
| OSV cho 26 pin `==` trong hai `requirements.txt` | 7 gói, tập trung langchain/langgraph/chromadb. |
| `gh api repos/laravel/rust-framework` | Xem mục 5. |

### 3.2 Lần đo cuối trên stack thật (2026-08-07, `.dev_status.md`)

Nguồn: session deploy Incus `worldos-prod` và session rescale entropy. Đây là ghi chép của phiên làm việc, không phải lần chạy lại hôm nay.

| Suite | Số đã ghi | Ý nghĩa |
|---|---|---|
| Frontend `npm run test` | 51 file / **228 pass** | `npm run check` sạch |
| PHP `php artisan test` | **357 pass / 24 fail / 94 skip** | 24 fail được mô tả là nợ từ Session 15, không tăng trong các phiên P1–P3 và entropy |
| Rust `cargo test --workspace` (engine) | **188 pass / 0 fail / 2 ignored** | Hai test ignored đụng động lực học, cần rebaseline nếu sửa |
| Pint toàn repo | Phiên 2026-08-05 ghi **~1157 file** lệch PSR-12 | Pint chỉ được chạy trên file vừa chạm |
| Narrative Loom pytest | Một session cũ hơn ghi 36 pass / 8 skip | Không được đo lại tháng 8 |

24 Feature fail được gom theo subsystem trong ghi chú: AiKeyPool, CollectiveUnconscious, CultureEngine, KernelTelemetry, GrandNarrative, MultiverseConvergence, SimulationReplay, và các assertion riêng từng module. Chưa có danh sách class test máy đọc được trong CI vì CI không chạy PHPUnit.

94 skip: `rg markTestSkipped backend/tests` ra **47 chỗ gọi**. Nhiều test Unit cũ (`Economics`, `Geography`, integration loop) chủ động bỏ qua. Skip không có một catalog lý do ở một chỗ.

### 3.3 Coverage và CI

- Frontend: 51 file `*.test.ts(x)` trên ~250 file `ts/tsx` trong `src/`. Có script `test:coverage` (`@vitest/coverage-v8`) nhưng phiên này không chạy coverage.
- PHP: 87 file Unit + 54 file Feature trên ~1158 file `app/`. `phpunit.xml` có khối `<source>` nhưng không thấy báo cáo coverage được lưu.
- Engine: khoảng 190 attribute `#[test]` / `#[tokio::test]` trong `engine/**/*.rs` (62 file Rust, test nằm cùng crate). Hai test `#[ignore]` còn treo từ P1/P2 vì muốn đổi công thức entropy / organisation.
- Loom: 11 file `test_*.py`. Social engine: 5 file test (IPC, manager, runner, swarm profile). `AGENTS.md` vẫn viết social engine **không có test**.
- CI: chỉ `.github/workflows/no-nondeterminism.yml`. Job grep `rand::random|thread_rng|SystemTime::now|Instant::now|from_entropy` trong `engine/**/src` khi PR đụng `engine/**`. **Không có** PHPUnit, Pint, Vitest, `tsc`, `cargo test`, pytest, hay audit dependency. Một PR chỉ đụng PHP có thể merge khi suite đang đỏ.

### 3.4 Bảo mật dependency

`npm audit` đánh Next **16.1.6** là critical vì nhiều advisory chồng lên dải `>=16.0.0 <=16.4.4`, gồm RCE không cần đăng nhập ở Image Optimization (SVG/AVIF) và `use cache` trả typed array, cộng SSRF và middleware bypass. `fixAvailable` là **next 16.5.0**, cùng major. Axios 1.14.0 nằm trong dải có SSRF qua `NO_PROXY`, rò credential proxy, và prototype pollution; các mốc sửa lần lượt 1.15, 1.16, 1.18, 1.20. Vitest ≤ 4.1.10 có advisory đọc file / RCE khi UI server lắng nghe (dev dependency, vẫn nên nâng vì máy dev và CI).

OSV trên `laravel/framework` 13.5.0 trả 8 advisory. Những ID có sự kiện `introduced=13.0.0` và `fixed` **sau** 13.5.0 là việc bump trong dòng 13 xử lý được:

| ID | Tóm tắt | Mốc sửa ghi trên advisory |
|---|---|---|
| GHSA-5vg9-5847-vvmq | CRLF injection trong rule email mặc định | 13.10.0 |
| GHSA-crmm-hgp2-wgrp | Temporary signed URL nhầm path | 13.12.0 |
| GHSA-f9x3-7vq9-cph6 | TokenGuard bỏ qua auth khi credential không phải string | 13.27.0 |
| GHSA-8h64-cpq2-9h2g | DoS bằng body JSON được chế | 13.38.0 |
| GHSA-cq3g-fj94-c8p3 | Validation bypass với array key rỗng | 13.43.0 |

Ba ID khác OSV vẫn khớp 13.5.0 dù text range ghi fixed ở nhánh 12 (`GHSA-63hm-g96r-2m2q`, `GHSA-jh5r-qr3c-85q8` XSS trang debug, `GHSA-5wcm-3v2w-8362`). Cần đọc diff advisory trước khi coi chúng còn mở trên 13.5. Trang debug XSS chỉ có lực khi `APP_DEBUG=true`; compose production đặt `APP_DEBUG=false`.

Engine: `wasmtime` 26.0.1 lệch 25 major so với 51.0.0 và OSV liệt kê 39 advisory (panic WASI, miscompile Cranelift, resource exhaustion). Mức khai thác phụ thuộc chỗ DSL có biên dịch WASM từ luật do người dùng hoặc autopoiesis đưa vào. `bincode` 1.3.3 bị đánh unmaintained; gRPC dùng bincode khi payload không bắt đầu bằng `{`. `rand` 0.8.5 có advisory unsound nếu một custom logger gọi lại vào `rand::rng()` — rủi ro thực tế thấp với cách engine đang gọi RNG, vẫn nên rời 0.8 khi bump có kiểm soát. `tokio` 1.50.0 khớp `RUSTSEC-2026-0386` (`AsyncFd::new` vi phạm I/O safety).

Python: OSV khớp langchain 0.3.28 (4), langchain-core 0.3.84 (6), langgraph 0.3.21 (2), langchain-openai, langchain-anthropic, python-dotenv 1.0.1, chromadb 1.5.7 (8). Social engine phần lớn không pin `==` nên OSV không phủ các gói dạng `>=`.

Secret mặc định trong compose là rủi ro vận hành: file này là đường deploy thật, Nginx publish ra host. Một lần `up` quên `.env` là chạy với mật khẩu đã nằm trong git.

### 3.5 Tài liệu lệch mã

| Tài liệu nói | Mã đang làm |
|---|---|
| `.cursorrules`: Laravel 12, `docker-compose.dev.yml` | Laravel **13.5.0**. Không có file compose dev. |
| `AI_CONTEXT.md`: Laravel 12, giữ PHP `^8.3` vì image Docker | Image là **PHP 8.4**. Constraint `^8.3` cho phép 8.4/8.5/8.6. |
| `CLAUDE.md` / `DEVELOPER_GUIDE.md`: first run auto-seed | `.dev_status.md` 2026-08-07 đã đo: DB trống, phải `migrate --force` rồi `db:seed --force` rồi `worldos:demo-scenario`. Sai thứ tự thì demo vỡ foreign key. |
| `DEVELOPER_GUIDE.md`: mở UI tại `localhost:5000`, engine `localhost:50051`, Neo4j `localhost:7474`, social engine cổng **8002** | Compose chỉ publish **80** và **8000**. Frontend trong compose là cổng 3000. Social engine là **5001**. |
| `AGENTS.md` / `CLAUDE.md`: 9 module | `backend/app/Modules/` có **10**: Achievement, Institutions, Intelligence, Knowledge, Narrative, Psychology, Simulation, SocialGraph, World, WorldOS. |
| `AGENTS.md`: social engine không có test | `sim/social-engine/tests/` có 5 file, khoảng 34 hàm test. |
| `AGENTS.md`: Vitest environment `node` | `frontend/vitest.config.ts` đặt `environment: 'jsdom'`. |
| `DOCKER_GUIDE.md`: Nginx host cổng **8080** | Compose map **`80:80`**. |
| `deployment/README.md`: image `neo4j:5-community` | Compose dùng `neo4j:2026.02.3-community`. |
| OpenSpec `vaf-phase-2-frontend-engine/tasks.md` (toàn bộ `[x]`) trỏ `frontend/src/lib/vaf`, `src/components`, route `narrative-cinema` | Code VAF nằm ở `frontend/src/features/cinema/`. Route chiếu là `(cinema)/chronicle/[chronicleId]`. Legacy `src/components`, `src/hooks`, `src/lib` đã bị xóa ở P4. |
| `openspec/changes/narrative-loom-hardening/` | Chỉ có `.openspec.yaml` (`status: proposed`). Không proposal, không tasks. |
| `.dev_status.md` mục nợ 2026-08-07: `config/worldos.php` không có khóa `autopoiesis` | `worldos.php` `array_merge` `worldos_simulation.php`, file đó có `autopoiesis.enabled` / `tick_interval` / `entropy_threshold`. Nợ này đã được giải trên `main`. File status dài ~1500 dòng và không gạch nợ đã xong. |

`SIMULATION_ENGINE_GRPC_URL` mặc định `http://engine:50052`. `AppServiceProvider` chỉ dựng `GrpcSimulationEngineClient` khi URL là `grpc://` **và** có `Grpc\ChannelCredentials`. Compose đặt URL `http://`, image không cài extension grpc, nên đường đang chạy là `HttpSimulationEngineClient`. Tên biến nói gRPC; hành vi mặc định là HTTP. Nginx `/api/sim/` cũng proxy engine HTTP 50052. Đây là hai client song song, không phải một URL trỏ nhầm cổng một cách đơn giản.

Ba lệch cấu hình giữa process PHP trong cùng một compose:

- `WORLDOS_GRAPH_ENABLED`: `backend` mặc định `true`, `scheduler` và `worker` mặc định `false`.
- `WORLDOS_EVENT_BUS_DRIVER`: `backend` mặc định `redis_stream`, `scheduler` và `worker` mặc định `database`. Event phát từ request có thể không tới worker.
- `backend` chỉ `depends_on` postgres và redis healthy. Engine, Neo4j, Redpanda không nằm trong điều kiện đó, nên tick đầu có thể chạy khi engine chưa nghe cổng.

`deployment/centrifugo/config.json` đặt `client.insecure: true` và `allowed_origins: ["*"]`. Comment trong chính file đó ghi `auth()` phía Laravel chưa được gọi lúc runtime, và chỉ được tắt `insecure` sau khi bật `subscribe_proxy` rồi kiểm trên stack đang chạy. HMAC và API key trong file trùng chuỗi mặc định của compose. Cổng 8000 được publish ra host.

`GET /worldos/config/keys` nằm trong nhóm route public (`backend/app/Modules/WorldOS/routes/api.php`). `AiConfigController::listKeys` decrypt từng khóa trong pool và trả 4 ký tự cuối (`key_preview`). UI admin không gọi path này; nó gọi `/ai-key-pool`. `POST /worldos/centrifugo/token` cũng public và cấp token ẩn danh theo IP. Ba `GET /loom/v1/narrative/*` không có `auth:sanctum` lẫn `loom.secret` (webhook POST thì đã có shared secret).

### 3.6 Nợ kỹ thuật còn thật

Đã đối chiếu lại trên cây `main` (commit đầu `9b5d5f3`, 2026-08-07):

1. **Entropy toàn cục lệch pha.** `systems/mod.rs` gọi `global_update` (trung bình entropy zone) **trước** `diffusion` và `post_process`, hai bước này vẫn sửa entropy zone. Ghi chú tháng 8 đo được `zone_min > global`. Sửa đụng động lực học và golden master.
2. **`useStateDelta` không còn người gọi.** Hàm, query key và type `StateDelta` vẫn export ở `@/features/wavefunction`. Endpoint `/apex/v10/universes/{id}/delta` không được UI gọi. Gỡ là đổi public API của feature.
3. **`rule_engine.enabled` đã được nối** (commit `4959c1e`, default `true` trong `worldos_simulation.php`). Nợ "cờ vô hiệu" trong session P3 đã được xử lý; default đảo từ `false` sang `true` để giữ hành vi cũ.
4. **`GenomeAdaptationService` là injection chết.** `MetaCosmicStage` nhận service ở constructor (dòng 71) và không gọi `adapt()`. Đó là nguồn genome thứ tư nằm chờ, cạnh `KernelGenome::default`, sàn mutation, và cột `kernel_genome`.
5. **Pint ~1157 file** nếu con số tháng 8 vẫn đúng. Chưa đo lại.
6. **84 file `__pycache__` / `.pyc` đang được git theo dõi** (Python 3.13, pytest 9). `.gitignore` chỉ ignore `narrative-loom/__pycache__/`.
7. **`deployment/bloom.prod.Dockerfile`** không có service tương ứng.
8. **Workspace `sim/` vỡ** vì thiếu crate `worldos-sim`.
9. Hai test Rust `#[ignore]` (`test_zone_entropy_stays_heterogeneous_across_seeds`, `test_equilibrium_depends_on_organisation`) cố ý không chạy vì muốn đổi công thức.
10. `.dev_status.md` là nhật ký phiên, không phải trạng thái. Quy ước "cuối session phải cập nhật file này" đang làm file này thành nguồn sự thật bị trễ.

---

## 4. Rủi ro

| Rủi ro | Mức | Vì sao |
|---|---|---|
| CI xanh trong khi PHPUnit đỏ | Cao | 24 test fail đã nằm trên `main` từ trước tháng 8. Workflow không chạy chúng. |
| Next 16.1.6 trên image self-host | Cao | Nhiều advisory critical/high đã được sửa ở 16.5.0 cùng dòng major. |
| Laravel 13.5.0 thấp hơn các bản vá 13.10–13.43 | Cao | Năm advisory dòng 13 có mốc sửa tường minh. |
| Secret mặc định + Nginx :80 | Cao | Deploy quên env là chạy mật khẩu đã commit. |
| Centrifugo `client.insecure: true`, origin `*` | Cao | Subscribe không đi qua `auth()` của Laravel. Cổng 8000 publish ra host. Tắt cờ một mình sẽ làm realtime gãy cho đến khi có `subscribe_proxy`. |
| Event bus lệch backend / worker | Cao | Backend `redis_stream`, scheduler và worker `database`. Job và event có thể không gặp nhau. |
| `GET /worldos/config/keys` public | Vừa | Decrypt mọi khóa AI và trả 4 ký tự cuối cho client không đăng nhập. UI không dùng path này. |
| Wasmtime 26 khi luật DSL có thể biến đổi (autopoiesis) | Cao | 25 major phía sau, 39 advisory. Chưa chứng minh hết đều khai thác được trong VM hiện tại. |
| Viết lại orchestrator sang Laravel Rust ngay | Cao | Framework beta 0.1, hàng đợi không tương thích PHP, schema migration khác, Timescale/Centrifugo/gRPC/Neo4j không nằm trong framework. Chi tiết mục 5. |
| Golden master engine | Cao | Mọi sửa thứ tự system hoặc wasmtime/rand có thể đổi tick và buộc rebaseline. |
| AGPL trong `sim/social-engine` | Cao về pháp lý | `pyproject.toml` khai AGPL-3.0, tên gói MiroFish, trong khi repo không có LICENSE gốc. Cần chủ dự án xác nhận với người giữ bản quyền trước khi đầu tư thêm vào service này. |
| LangGraph 0.3 → 1.x | Vừa–cao | Đúng hướng, nhưng là đổi API graph, không phải bump patch. |
| SQLite test / Postgres production | Vừa | Đã từng mất `default(0)` vì `->change()` khác nhau giữa hai engine. Laravel Rust còn khuyên test trên đúng Postgres. |
| Tài liệu mâu thuẫn | Vừa | Agent và người mới làm theo `AI_CONTEXT.md` hoặc "auto-seed" sẽ cấu hình sai. |
| Node 20 trong Dockerfile | Vừa | Đã EOL từ 2026-04-30. |
| PHP 8.4 hết active support cuối tháng 12/2026 | Vừa | Image đang không pin. 8.3 trong constraint còn security đến hết 2027 nhưng không còn bugfix. |

---

## 5. Laravel Rust — đánh giá khả năng thay PHP

Nguồn đọc ngày 2026-12-03:

- Trang sản phẩm: [laravel.com/rust](https://laravel.com/rust)
- Cài đặt (có cảnh báo beta): [laravel.com/rust/docs/0.x/installation](https://laravel.com/rust/docs/0.x/installation.md)
- Migration forward-only: [docs 0.x migrations](https://laravel.com/rust/docs/0.x/migrations.md)
- Bài Taylor Otwell, 2026-12-01: [Introducing Laravel Rust](https://laravel.com/blog/introducing-laravel-for-rust)
- Bài Aaron Francis, 2026-12-01: [Laravel Rust is here](https://laravel.com/blog/laravel-rust-and-laravel-cloud-for-every-framework)
- Crate: `laravel-rust` **0.1.5**, MSRV **1.99**, MIT, downloads cộng dồn ~28k kể từ 2026-11-29 ([crates.io](https://crates.io/crates/laravel-rust))
- Repo: `laravel/rust-framework`, tạo 2026-10-05, push 2026-12-03 01:46 UTC, 717 star, 145 fork, **39 issue mở, 196 PR mở**
- Issue còn mở về việc PHP dispatch job sang worker Rust: [laravel/rust-framework#424](https://github.com/laravel/rust-framework/issues/424) (2026-12-02)
- Issue Postgres `timestamp` vs `timestamptz` làm index không dùng được: [#557](https://github.com/laravel/rust-framework/issues/557)

### 5.1 Nó là gì

Laravel Rust là một **framework web full-stack mới**, viết bằng Rust trên Tokio và Axum, lấy quy ước của Laravel (route, model, validation, queue, auth, migration, test). Nó **không phải** một chế độ biên dịch của ứng dụng Laravel PHP, không đọc `artisan`, không chạy file PHP, không dùng chung bảng `migrations` hay payload queue với Laravel PHP.

CLI: `laravel new example-app --rust`. App mới đi kèm Inertia + React + TypeScript + Tailwind + Vite, tài liệu Markdown gắn với version trong `Cargo.lock`, và skill cho coding agent.

Tính năng họ công bố đã có trong beta: routing, middleware, validation gắn vào struct, session, auth, social login, ORM kiểm tra cột lúc biên dịch, query builder, pagination, migration, seed, Redis, queue (database / Redis / SQS), scheduler, workflow bền nhiều ngày, mail, notification, storage, broadcasting qua Reverb (giao thức Pusher), Inertia (React/Vue/Svelte) hoặc template kiểu Jinja, OpenTelemetry, test `#[laravel::test]` chạy song song.

Database driver là feature Cargo: Postgres, MySQL/MariaDB, SQLite. Không có Neo4j. Không có tài liệu gRPC/protobuf. Không có TimescaleDB như một khái niệm của schema builder.

### 5.2 Độ chín — nói thẳng

Framework này **chưa đủ chín để mang orchestrator WorldOS sang**. Bằng chứng:

1. Tài liệu cài đặt gắn cảnh báo: trước 1.0, API và cấu hình có thể gãy. Crate đang **0.1.5**. Bản 0.1.0 đăng 2026-11-29, 0.1.5 đăng **2026-12-03** (đúng ngày khảo sát). Toàn bộ lịch sử phát hành công khai là bốn ngày.
2. Bài launch 2026-12-01 nói sẽ gọi là stable sau khoảng **sáu đến tám tuần** phản hồi, và các khoảng trống còn lại sẽ được lấp "trong vài tuần tới". Đó là kế hoạch của Laravel, chưa phải một bản 1.0 đã phát hành. Tính đến hôm nay chưa có tag stable.
3. 196 PR mở trên một repo mới là tín hiệu API đang chuyển động mạnh. MSRV 1.99: máy audit (rustc 1.83) và bất kỳ image engine nào chưa pin toolchain đều **không biên dịch được** một app Laravel Rust.
4. Migration **chỉ đi tới**. Không có `down()`, không có lệnh rollback. Trên Postgres thì một migration lỗi được rollback trong transaction; đổi ý trên production là viết migration mới. WorldOS có 156 migration PHP đã áp vào DB thật. Laravel Rust không replay được chúng.
5. Hàng đợi **không tương thích dây** với Laravel PHP. Issue #424 (còn mở) nêu ba lệch cụ thể: payload JSON version 1 là chi tiết nội bộ; Redis key của PHP có prefix, Rust đọc `queues:{name}` không prefix; cột thời gian của bảng `jobs` bên Rust là `timestamp`, bên PHP là số giây Unix. Một prototype cộng đồng (`sandermuller/laravel-rust-bridge`) chứng minh hướng đi, không phải tính năng của framework. Không thể tách một job sang worker Rust trong khi PHP vẫn là orchestrator mà không tự viết bridge và chấp nhận nó vỡ khi 0.1 đổi payload.
6. Issue #557: cột `timestamp()` không timezone trong khi kiểu `Timestamp` bind thành `timestamptz`, index bị bỏ qua dưới RLS. WorldOS dùng TimescaleDB, hypertable và cột thời gian là lõi snapshot. Đây là đúng lớp bug mà một ORM mới hay đụng.
7. Benchmark 18× (1 774 req/s so với 97 req/s) là số của Laravel, trên Laravel Cloud, cùng một app nhỏ. Bài phân tích độc lập ngày 2026-12-02 ([DEV](https://dev.to/khalidelgazzar/laravel-rust-what-the-benchmark-and-the-github-numbers-say-i29)) nhắc app đó nhỏ và DB khoảng 200 dòng. WorldOS không nghẽn ở "request Laravel thuần". Nghẽn là tick mô phỏng, ghi snapshot, fan-out Centrifugo, và gọi engine. Kernel đó **đã là Rust**.
8. Inertia là lối frontend họ tối ưu. WorldOS đã có Next.js App Router với R3F, React Flow, Recharts, Centrifuge. Đổi sang Inertia là viết lại UI, không phải đổi ngôn ngữ backend.
9. Realtime của họ là Reverb / Laravel Echo (Pusher protocol). Frontend đang dùng client Centrifugo. Hai giao thức không thay nhau bằng một biến môi trường.
10. Auth họ mô tả là session, email verification, OAuth, policy. WorldOS dùng **Sanctum token** cho POST/PATCH/DELETE. Không thấy tài liệu personal access token tương thích Sanctum. Đổi auth là đổi hợp đồng với frontend.

Kết luận độ chín: **beta sớm, có chủ đích sản phẩm rõ, chưa phải nền để chuyển một monolith 10 module đang giữ dữ liệu production.** Giữ Laravel PHP là quyết định kỹ thuật đúng cho đến khi có bản 1.0 và một spike đọc được schema Postgres hiện có.

### 5.3 Phần nào đang ở Laravel PHP

Toàn bộ orchestrator. Module và việc chúng sở hữu:

| Module | Việc đang nằm trong PHP |
|---|---|
| Simulation | Vòng tick, pipeline, client engine (HTTP và gRPC), snapshot, relic, trajectory, rule VM phía orchestrator, lệnh artisan (`worldos:sim`, benchmark, replay, demo) |
| World | Universe, world, epoch, zone |
| SocialGraph | Quan hệ actor; `AppServiceProvider` bind `GraphProviderInterface` tới `RelationalGraphProvider` |
| Intelligence | Archetype, cổng LLM, bộ nhớ |
| Psychology | GOAP, hành vi |
| Narrative | Chronicle, mythology, gọi Narrative Loom |
| Knowledge | Wiki, đồ thị tri thức |
| Institutions | Thể chế, hợp đồng xã hội |
| WorldOS | Cross-cutting, status service, broadcaster |
| Achievement | Provider riêng, không có trong tài liệu "9 module" |

Ngoài module: `app/Models`, Actions, Events, Jobs, scheduler (`schedule:work`), worker queue, Sanctum, `CentrifugoBroadcaster`, Protogen (stub PHP sinh từ protobuf), config `worldos*.php`.

**Không** nằm ở Laravel, và không nên kéo vào Laravel Rust:

- `engine/worldos-core` và `worldos-rules` — kernel tất định.
- `narrative-loom` — đồ thị LLM.
- `sim/social-engine` — đám đông OASIS.
- Frontend Next.js.

### 5.4 Chiến lược: thắt cổ chai dần, sau 1.0, không viết lại một lần

Viết lại một lần (big bang) loại bỏ PHPUnit, 156 migration, Sanctum và Centrifugo trong cùng một nhịp. Với 24 test đang đỏ và không có CI, không có lưới an toàn để biết bản Rust giữ nguyên hành vi tick.

Lộ trình đề xuất:

**Cổng 0 — chờ bản tuyên bố stable.** Không viết feature mới trên `laravel-rust` 0.1. Theo dõi 1.0, changelog breaking, và issue #424 / #557. Spike sớm hơn cửa này chỉ để học API, trong một thư mục thí nghiệm không nối vào compose production.

**Cổng 1 — spike đọc schema thật (sau 1.0).** Một binary Laravel Rust nối vào **bản sao** Postgres, map vài bảng đã có (`universes`, `worlds`, một hypertable snapshot) bằng `#[model]` hoặc `db::query!`. Tiêu chí đạt:

- Đọc được hàng snapshot Timescale mà không đòi tạo lại bảng bằng migration Rust.
- Không ghi vào bảng `migrations` của PHP.
- Một request HTTP trả JSON cùng hình với một endpoint GET hiện có.
- Gọi engine qua HTTP `50052` (client `reqwest`) và, nếu cần, tonic — bằng crate riêng, không phải tính năng Laravel Rust.
- Giữ Centrifugo: publish HTTP sang Centrifugo như `CentrifugoBroadcaster` đang làm. Không bật Reverb song song trừ khi frontend đổi client.

**Cổng 2 — strangler cho endpoint đọc.** Rust phục vụ một nhóm route GET mới dưới prefix riêng. Nginx tách prefix đó. PHP vẫn là nơi duy nhất ghi tick, queue, và auth Sanctum. Hai tiến trình **không** dùng chung bảng `jobs`.

**Cổng 3 — chuyển ghi khi hợp đồng đã khóa.** Auth token (thay Sanctum hoặc một bảng token tự quản), worker tick, và scheduler chỉ chuyển khi characterization test trên DB đã xanh ở cả hai phía. Queue PHP và queue Rust chạy hai kết nối Redis khác nhau cho đến ngày cắt.

**Không làm:** gộp `worldos-core` vào app Laravel Rust. Hai crate có vòng đời khác nhau (kernel tất định so với framework web đổi theo 0.x/1.x). Engine tiếp tục là process riêng, đúng spec authority hiện tại.

### 5.5 Ánh xạ thành phần

| PHP hôm nay | Tương đương Laravel Rust | Khớp đến đâu |
|---|---|---|
| Route module + controller | `src/routes/api.rs` + handler async | Khá. WorldOS là JSON API, dùng nhóm route API, không dùng Inertia. |
| Form Request / validation | `#[laravel::input]` + `#[validate]` | Khá, và bắt buộc khai báo ai được gửi request — chặt hơn PHP hiện tại. |
| Eloquent model | `#[model]` struct, quan hệ khai bằng attribute | Phải viết lại tay. Quan hệ không lazy-load. JSON column có kiểu `db::Json`. |
| Migration PHP | Migration Rust biên dịch vào binary, chỉ đi tới | **Không** replay lịch sử cũ. Schema hiện tại là nguồn sự thật. Migration Rust chỉ cho bảng mới sau ngày cắt. |
| Timescale hypertable | `db::query!` SQL thủ công | Schema builder không biết hypertable, continuous aggregate, retention. |
| Action class | Hàm async trong module Rust | Mất convention `ActionInterface`. Cần quy ước crate nội bộ. |
| Domain event + listener | Event framework + broadcast attribute | Khác kiểu đăng ký. Không phát được lên Centrifugo nếu không tự viết publisher. |
| Job / queue Redis | `#[derive(Queueable)]` + `#[job]` | API giống ý tưởng, **payload không tương thích**. |
| `schedule:work` | Scheduler trong framework | Được, sau khi process PHP scheduler tắt để khỏi chạy trùng. |
| Sanctum | Session / policy / thứ tự tự viết cho API token | **Hụt.** Phải thiết kế lại auth. |
| Centrifugo broadcaster | Reverb + Echo | **Không tương thích** client hiện tại. Giữ publisher HTTP sang Centrifugo. |
| `grpc/grpc` + Protogen PHP | Tonic, proto đã có trong `engine/proto` | Làm ở crate engine client, ngoài Laravel Rust. |
| Neo4j PHP client | Không có | `neo4rs` hoặc bỏ graph nếu `WORLDOS_GRAPH_ENABLED` vẫn là tùy chọn. |
| PHPUnit + SQLite memory | `#[laravel::test]`, họ khuyên Postgres thật | Bộ test phải viết lại. SQLite memory không còn là lưới an toàn. |
| Pint | `rustfmt` + `clippy` | Được. |
| Config `worldos.php` | `src/config` + env | Viết lại bảng tham số. Sai một default là đổi động lực học. |

### 5.6 Dữ liệu

Postgres 18 + Timescale là tài sản cần giữ. Laravel Rust nói chuyện Postgres chuẩn. Hypertable, compression policy, và `schema_version` của snapshot phải được Rust đọc đúng kiểu cột đang có, không được "migrate lại từ đầu".

Bảng framework (`jobs`, `sessions`, `cache`, `migrations`) của hai Laravel **không trộn**. Ngày chạy song song: PHP giữ các bảng đó; Rust dùng prefix hoặc database phụ cho bảng framework của nó (`laravel::queue::tables!()` tạo schema riêng).

Seed và demo (`worldos:demo-scenario`) ở lại PHP cho đến khi cổng 3. Rust không nên có seeder thứ hai ghi cùng bảng.

### 5.7 Cách kiểm thử

1. Trước cổng 1: PHPUnit phải xanh hoặc các fail còn lại phải được ghi thành allowlist có issue, để còn biết bản Rust có làm lệch thêm không.
2. Characterization: với một universe fixture, ghi lại JSON của các GET chính và vài cột snapshot sau N tick. Spike Rust phải khớp các GET đó.
3. Contract test nằm ở Nginx (cùng path, cùng status, cùng hình JSON) trước khi đổi upstream.
4. Kernel Rust giữ `cargo test` và golden master riêng. Laravel Rust không được link thẳng vào `worldos-core` theo kiểu gọi hàm trong process, vì sẽ phá ranh giới process và làm bản web framework kéo theo MSRV của kernel.
5. Test Laravel Rust chạy trên Postgres (container), không trên SQLite, vì lệch kiểu thời gian là đúng bug #557.

### 5.8 Effort và rủi ro của riêng hướng này

| Bước | Effort | Rủi ro |
|---|---|---|
| Theo dõi 1.0, không code | S | Thấp |
| Spike đọc Postgres + một GET + gọi engine HTTP | M | Vừa. Có thể chết ở kiểu Timescale / timestamp. |
| Strangler route đọc | L | Vừa. Auth và cache dễ lệch. |
| Cắt tick, queue, scheduler, Sanctum | XL | Cao. Một lệch default trong `worldos.php` đổi cả vũ trụ đã lưu. |
| Đổi UI sang Inertia | XL | Cao và không cần cho mục tiêu "bỏ PHP". |

**Quyết định đã chốt:** làm ngay, không chờ 1.0. Kernel `worldos-core` vẫn là process riêng. Orchestrator mới là `backend-rs/`, crate `laravel-rust` **=0.1.5**, toolchain **1.100.1** (trên MSRV 1.99). Proto dùng chung `engine/proto/worldos/simulation.proto`. Schema Postgres không bị replay; chi tiết bảng `migrations` và issue #557 nằm ở `backend-rs/SCHEMA.md`.

### 5.9 Thứ tự module còn lại

Lát cắt đã chuyển (Nginx đưa các path này sang `backend_rs`, PHP giữ route cũ nhưng không còn được proxy):

1. `GET /api/worldos/universes` và `GET /api/worldos/universes/{id}`
2. `GET /api/worldos/worlds`
3. `POST /api/worldos/simulation/advance` — đọc state, `Advance` gRPC, ghi `universes` + `universe_snapshots`, rồi publish `universe.pulsed`. Token Sanctum phải còn hạn, đúng hash, và có ability `*` hoặc `simulation:advance`.
4. `POST /api/auth/login`, `POST /api/auth/register`, `POST /api/auth/logout`, `GET /api/auth/me` — cùng hình JSON với `AuthController` PHP (`access_token`, `token_type`, `user` không có `password`).

Thứ tự đề xuất cho các lát sau:

| Thứ tự | Module | Vì sao sau |
|---|---|---|
| 1 | Simulation còn lại | Snapshot list, fork, toggle, metrics, dossier. Pipeline PHP sau engine (rule VM, state sync đủ field, broadcast). |
| 2 | World | Tạo universe/world, genre, axiom. Ghi, không chỉ đọc. |
| 3 | WorldOS đọc | Actor, chronicle, causal links, observatory feed. Giữ JSON resource hiện tại. |
| 4 | Auth | Login/register/logout/me và ability/expiry/`last_used_at` đã ở Rust. PHP Sanctum vẫn phát token cũ đọc được. Còn: ability theo từng route PHP khác khi route đó chuyển. |
| 5 | Intelligence | Settings, key pool, provider models và ai-logs đã ở Rust. Còn diagnostics, cache file, `loom-key`, archetype và cổng LLM. |
| 6 | Narrative | Chronicle và webhook Loom. Giữ shared secret. |
| 7 | Psychology, Institutions, Knowledge, Achievement, SocialGraph | Không có HTTP riêng hoặc chỉ được Simulation gọi. Chuyển khi pipeline tick cần chúng. |
| 8 | Scheduler và queue | Chỉ sau khi payload job không còn cần PHP. Issue #424 vẫn mở: hàng đợi hai framework không dùng chung. |

**Centrifugo `client.insecure` đã tắt.** Subscribe proxy trỏ `backend_rs`. Sau tick thành công, Rust publish envelope `universe.pulsed` lên `universes:{id}` nếu có `CENTRIFUGO_URL`. Rule VM chỉ chạy khi `WORLDOS_RULES_DSL` khác rỗng, qua gRPC `EvaluateRules`, và lỗi của nó không xóa snapshot.

`backend_rs_scheduler` chạy `schedule:work` mỗi phút cho world `is_autonomic`. PHP không còn lịch `worldos:pulse` để khỏi tick hai lần. Regulator, scheduler đa vũ trụ và EvolutionarySpark vẫn ở PHP. Bảng `jobs` serialize của PHP không được worker Rust đọc; container `worker` phải chạy đến khi bảng trống. Xem `backend-rs/QUEUE.md`.

Đã sang Rust thêm: tạo universe genesis, toggle, xóa, metrics, actors, chronicles. `culture_identity` lấy từ metrics của snapshot nếu có, chưa chạy `CultureIdentityProjector` của PHP.

Intelligence đã chuyển các route ops: `ai-settings` (list, drivers, loom-agents, update, import, import-loom-agents, sync), `ai-key-pool`, `ai-provider-models`, `ai-logs`, diagnostics và `loom-key`. Secret bị mask. Key mới mã hóa bằng `APP_KEY`. `sync` trả cùng câu thành công; cache file của PHP không còn được ghi vì Rust đọc thẳng bảng. Diagnostics gọi nhà cung cấp chỉ khi pool có key, timeout 3 giây. `loom-key` đòi `X-Loom-Secret`. JWT kết nối Centrifugo (`POST /worldos/centrifugo/token`, HS256, `sub`/`exp`/`iat`) và `GET /apex/settings` cùng update/reset đã ở Rust. `GET /loom-status` và `GET /worldos/service-status` cũng ở Rust. Webhook Loom ghi chronicle và narrative khi có `X-Loom-Secret`. Proxy `/loom/*` chỉ đi tiếp khi đã đăng nhập. `GET /loom-tasks/{id}/status` hỏi Narrative Loom, timeout 5 giây. Achievements list, claim, evaluate và progression đã ở Rust. Evaluate bỏ qua bảng phụ không tồn tại thay vì làm hỏng request. Knowledge wiki, hồ sơ actor, và route đọc của Loom đã ở Rust. Regulator, scheduler đa vũ trụ và EvolutionarySpark chạy quanh `Advance` trong `backend-rs` (`sim/orchestration.rs`), không đưa vào kernel: openspec xếp toán mô phỏng là OVERLAP của engine, còn ba bước này là điều phối. Sau advance, Rust áp kéo trait bằng SimulationRng, InstitutionalEntity::tick và ma sát ngoại giao ghi vào state_vector. Nhánh mt_rand không chạy. Cạnh xã hội nằm ở Postgres; Neo4j chỉ khi có NEO4J_URL. `POST /api/ai/archetype` chọn archetype theo pool PHP. `POST /api/ai/chat` gọi provider từ key pool. Nginx production không còn `fastcgi_pass backend:9000`. Service PHP nằm trong profile `legacy-php` và không khởi động mặc định. Observatory, fork, wavefunction và bloom do Rust trả.

Job `images` dựng image production của orchestrator và engine, rồi `docker-compose.e2e.yml` bật Timescale (`timescaledb-ha:pg18`), Redis, engine, Centrifugo v6, Nginx và `backend_rs`. Không có social engine. Nginx của job này dùng `deployment/nginx/e2e.conf`: cùng các location đã chuyển, không có upstream PHP/frontend vì `default.conf` phân giải tên `backend` và `frontend` lúc khởi động. Smoke (`deployment/smoke-e2e.sh`) đăng ký user, tạo universe, liệt kê, advance một tick qua gRPC, rồi đọc history Centrifugo kênh `universes:{id}` và bắt `universe.pulsed`. Run `47033541966` trên `e2a1cc2` xanh cả bốn job, log smoke in `e2e smoke ok`. Social engine không đụng.

---

## 6. Stack nào hợp với từng phần vào cuối 2026

"Cũ" ở repo này chủ yếu là **bản bị đóng băng từ 2026-08 và vài runtime đã hết hạn**, không phải việc chọn nhầm họ framework. Laravel 13, Next 16, React 19, Tailwind 4, Postgres 18, Neo4j 2026.02 đều thuộc thế hệ đang được bảo trì. Thay framework vì nó "không phải bản mới nhất" sẽ đốt lưới an toàn đang yếu.

### Frontend — giữ Next.js 16 + React 19

Lựa chọn khác đã cân nhắc: Inertia trên Laravel Rust, TanStack Start, giữ Pages Router. UI này là đài quan sát (canvas 3D, đồ thị, realtime nhiều kênh), đã cắt theo feature (`src/features/*` với `index.ts` public). Inertia kéo routing và data loading về server Rust, đúng thứ kiến trúc P4 vừa tách ra. TanStack Start là một lần viết lại App Router không đổi năng lực sản phẩm.

Việc nên làm: ở lại Next 16 Active LTS, lên **16.5.0** (cùng major, vá advisory), React 19, Tailwind 4. Đổi image sang **Node 26 LTS**. Vitest 2.1.9 lên **5.x** (bản audit chỉ ra 5.1.2 là bản vá; đây là major của test runner, làm trong Phase 1 với `npm run test`). Axios lên bản đã ra khỏi dải 1.20. `@types/node` khớp Node 26. ESLint 10 chỉ khi `eslint-config-next` tương ứng đã sẵn.

### Backend — giữ Laravel PHP 13, chuẩn bị Rust ở rìa

Lựa chọn khác: Laravel Rust ngay, Axum trần, Symfony.

Axum trần là thứ `worldos-grpc` đã dùng cho data plane. Thêm một Axum thứ hai cho control plane nghĩa là tự ráp auth, queue, migration, validation — đúng việc Laravel Rust muốn gói, nhưng gói đó đang beta. Symfony không giải quyết được vấn đề gì mà Laravel 13 đang gây ra.

Việc nên làm: **ở lại Laravel 13**, bump lên bản 13 mới nhất đã vá (ít nhất qua 13.43). Runtime image chuyển sang **PHP 8.5** (active support đến 2027-12-31) hoặc **8.6** (phát hành 2026-11-19, active đến 2028-12-31) sau khi xác nhận extension pecl `redis` và bộ test xanh. Giữ constraint `php: ^8.3` cho đến khi image mới chứng minh được, rồi siết sàn lên `^8.5` nếu 8.6 là đích. Sửa tài liệu đang bảo "đừng rời 8.3". Đích Laravel Rust nằm ở Phase 4, có cổng.

`backend/package.json` (Vite) nên bỏ khỏi luồng build nếu không còn view Blade nào dùng. Nó tạo cảm giác có hai frontend.

### Engine — giữ Rust, nâng toolchain có khóa

Ngôn ngữ này đã đúng. Đừng viết lại kernel bằng Go hay bằng Laravel Rust.

Việc nên làm, theo từng lớp rủi ro:

- Pin toolchain (file `rust-toolchain.toml`) thay cho `cargo-chef:latest`. Chọn bản stable hiện tại sau khi `cargo test` xanh, không nhảy thẳng lên 1.99 chỉ vì Laravel Rust.
- tonic 0.12 → 0.14, axum 0.7 → 0.8: đổi API server, không đổi toán học tick nếu xử lý cẩn thận. Effort L, rủi ro vừa.
- rand 0.8 → 0.9/0.10 và wasmtime 26 → dòng 51: **có thể đổi số**. Tách riêng, có golden master trong CI trước. Effort L, rủi ro cao.
- Bỏ `[patch] tempfile` git nếu crates.io đã có bản tương đương.
- Sửa hoặc xóa workspace `sim/` đang gãy để `cargo test` không bị gọi nhầm.

Hai test `#[ignore]` chỉ bỏ ignore khi có chủ đích đổi công thức, kèm rebaseline.

### Narrative Loom — giữ Python + FastAPI, nâng LangGraph 1

Hệ sinh thái LLM (LangGraph, provider SDK, eval) vẫn ở Python. Viết lại bằng Rust không có thư viện tương đương đủ chín và không làm narrative đúng hơn.

Việc nên làm: Python **3.13** trong image, pin pytest, FastAPI/uvicorn/pydantic/celery lên dòng đang bảo trì trong một PR có pytest xanh, rồi một PR riêng **LangGraph 0.3 → 1.2** và LangChain 0.3 → 1.x. Đó là đổi API đồ thị. Giữ Celery + Redis; kéo job này về queue Laravel sẽ dính coupling vừa bị bác ở mục 5.

### Social engine — quyết định sản phẩm trước, đừng "nâng framework"

FastAPI vẫn hợp một sidecar nhỏ. Phần lệch là nguồn gốc MiroFish, license AGPL ghi trong `pyproject.toml`, phụ thuộc camel-oasis/zep-cloud, và fastembed pin khác Loom.

Phương án:

- Nếu sản phẩm còn cần mô phỏng mạng xã hội: cô lập thư mục, thêm LICENSE/NOTICE đúng nguồn, pin `uv.lock` thành nguồn cài Docker, đưa 5 test vào CI, rồi mới bump Python và FastAPI.
- Nếu không còn nằm trên lộ trình: gỡ khỏi compose mặc định, giữ `SOCIAL_ENGINE_MOCK` (biến này đã có trên backend) để orchestrator không phụ thuộc service.

Không nhập service này vào Laravel Rust.

### Deploy và CI

Compose một host là đủ cho cách đang chạy (Incus + Docker). Kubernetes và "chuyển hết lên Laravel Cloud" không giải quyết 24 test đỏ hay secret mặc định. Laravel Cloud hữu ích sau này nếu orchestrator thành Laravel Rust và muốn managed queue; hôm nay nó không build được image engine tùy biến, Timescale, Neo4j, Centrifugo, Redpanda như một đơn vị.

Việc nên làm:

- Pin mọi `FROM` và tag major (`php`, `node`, `python`, `cargo-chef`, `timescaledb-ha:pg18`, `nginx`).
- Node 26, PHP 8.5 hoặc 8.6, Python 3.13.
- Compose từ chối boot khi `APP_ENV=production` mà vẫn dùng secret mặc định.
- TLS ở Nginx hoặc một proxy phía trước. Centrifugo đang `client.insecure: true` (cuối mục 3.5); tắt cờ chỉ sau khi `subscribe_proxy` đã được kiểm trên stack chạy.
- Sửa tài liệu boot: migrate, seed, demo-scenario. Healthcheck hiện tại không làm việc đó.
- CI GitHub Actions (xem Phase 0). Một workflow nondeterminism là chưa đủ.

---

## 7. Lộ trình đề xuất

Thứ tự là thứ tự phê duyệt. Phase sau không mở khi phase trước chưa có CI xanh, trừ các mục bảo mật patch được đánh dấu "làm ngay trong Phase 0".

### Phase 0 — Xanh test, vá lỗ đã biết, nói đúng trong tài liệu

Mục tiêu: một người clone repo chạy được đúng lệnh, CI bắt được suite đỏ, các advisory có bản vá **cùng major** được đóng.

| # | Việc | Effort | Rủi ro |
|---|---|---|---|
| 0.1 | Thêm workflow CI: Pint (hoặc Pint chỉ trên diff nếu 1157 file chưa dọn), `php artisan test`, `npm run check` + `npm run test` trong frontend, `cargo test --workspace` trong engine, pytest Loom và social engine. Giữ workflow cấm API phi tất định. | M | Thấp với CI; **cao với kỳ vọng xanh ngay** vì 24 test PHP đang fail. Bước này được phép kết thúc ở trạng thái "CI chạy và báo đỏ đúng số đã biết", rồi 0.4 mới làm xanh. |
| 0.2 | Next 16.1.6 → 16.5.0, axios ≥ 1.20.0, khóa lại lockfile, chạy `npm run check` và vitest. | S | Vừa. Cùng major nhưng image optimization và cache của Next đổi hành vi giữa các minor; phải xem UI chronicle và ops. |
| 0.3 | `composer update` trong dòng Laravel 13 lên bản ≥ 13.43 (và các bản vá Symfony/Guzzle mà lock kéo theo). Chạy PHPUnit. | M | Vừa. Có thể làm đổi thêm số test đỏ. |
| 0.4 | Phân loại 24 Feature fail và 47 chỗ `markTestSkipped`. Sửa cái nào là assertion lệch hợp đồng đã chốt. Cái nào là sản phẩm chưa làm thì đánh dấu skip kèm lý do một dòng, hoặc xóa test chết. Mục tiêu CI xanh mà không xóa im lặng. | L | Vừa. |
| 0.5 | Sửa `AI_CONTEXT.md`, `DEVELOPER_GUIDE.md`, `DOCKER_GUIDE.md`, `deployment/README.md`, `.cursorrules`, `AGENTS.md`, `CLAUDE.md`: Laravel 13, không còn compose dev, cổng thật (Nginx **80**, không phải 8080; frontend container 3000; dev server 5000; social 5001), Neo4j `2026.02`, Vitest `jsdom`, 10 module, boot ba bước, social engine có test. | S | Thấp. |
| 0.6 | Gỡ 84 file bytecode khỏi git, ignore `__pycache__` toàn repo. Xóa hoặc sửa `sim/Cargo.toml` để không trỏ crate không tồn tại. Ghi chú `bloom.prod.Dockerfile` là thừa hoặc xóa nếu xác nhận không ai build. | S | Thấp. |
| 0.7 | Pin image Node sang 26 và xác nhận `next build` standalone. Pin `php` patch tạm thời (8.4.x mới nhất) cho đến Phase 1. Pin `cargo-chef` theo digest hoặc tag Rust cụ thể. | M | Vừa. Node 20 → 26 có thể lộ API đã bỏ. |
| 0.8 | Production boot fail-fast khi secret còn giá trị mặc định trong compose. Không đổi default của môi trường dev cục bộ nếu developer cần `up` nhanh, nhưng tách rõ file env mẫu. | S | Thấp. |
| 0.9 | Một trang boot ngắn thay cho câu "auto-seed": `migrate --force`, `db:seed --force`, `worldos:demo-scenario`, đúng thứ tự. | S | Thấp. |
| 0.10 | Đo lại Pint và ghi số thật. Chưa format 1157 file trong phase này. | S | Thấp. |
| 0.11 | Cùng một `WORLDOS_EVENT_BUS_DRIVER` cho backend, scheduler, worker (đích `redis_stream` nếu đó là đường backend đang phát). Thêm `depends_on` engine trước khi scheduler chạy tick. | S | Vừa. Đổi driver của worker khi queue database đang có job tồn sẽ bỏ sót job cũ. |
| 0.12 | Đưa `GET /worldos/config/keys` và `GET /worldos/config/settings` vào nhóm `auth:sanctum`, hoặc xóa nếu không còn client. Giữ `POST centrifugo/token` public cho đến khi Phase 3 bật subscribe proxy. | S | Thấp với UI hiện tại (admin gọi `/ai-key-pool`). |

Phase 0 cố ý không bump wasmtime, rand, LangGraph, hay PHP 8.6. Những thứ đó đổi hành vi hoặc đổi major.

### Phase 1 — Nâng dependency và runtime, giữ framework

| # | Việc | Effort | Rủi ro |
|---|---|---|---|
| 1.1 | Image PHP 8.5 hoặc 8.6, pecl redis xây lại, PHPUnit xanh, rồi siết `composer.json` nếu muốn bỏ 8.3. | M | Vừa. `grpc/grpc` PHP có thể đòi extension; hôm nay image không dùng đường đó. |
| 1.2 | Vitest 5, `@types/node` khớp Node 26, ESLint khi config Next cho phép. | M | Vừa. API test runner đổi từ v2. |
| 1.3 | Engine: `rust-toolchain.toml`, tonic 0.14, axum 0.8, bỏ patch tempfile nếu không còn cần. `cargo test` phải 188+ pass, 2 ignore giữ nguyên. | L | Vừa. |
| 1.4 | wasmtime và rand, sau khi CI đã chạy golden master. Một PR mỗi crate. | L | Cao. |
| 1.5 | bincode 1 (unmaintained) → chiến lược thay (bincode 2 hoặc chỉ JSON trên HTTP). Giữ tương thích client PHP đang gửi. | M | Vừa. |
| 1.6 | Loom: Python 3.13, FastAPI/pydantic/celery/uvicorn, pin pytest, vá chromadb và python-dotenv. | M | Vừa. |
| 1.7 | Loom: LangGraph 1.2 + LangChain 1.x, sửa graph và test mock LLM. | L | Cao. |
| 1.8 | Social engine: chỉ làm sau quyết định license ở Phase 3. Nếu giữ, pin lock và đưa test vào CI. | M | Cao về pháp lý nếu làm trước quyết định. |
| 1.9 | Bỏ scaffold Vite trong `backend/` nếu xác nhận không còn asset Blade. | S | Thấp. |

### Phase 2 — Chất lượng cấu trúc

| # | Việc | Effort | Rủi ro |
|---|---|---|---|
| 2.1 | Pint theo thư mục, nhiều PR, không trộn với đổi logic. | L | Thấp nếu diff chỉ là format. |
| 2.2 | Một quyết định cho entropy lệch pha (`global_update` trước diffusion). Có chủ đích thì rebaseline golden master và nói rõ trong spec. | L | Cao. |
| 2.3 | Gỡ hoặc dùng lại `useStateDelta`. Nếu gỡ, xóa export public và route nếu không còn client. | S | Thấp. |
| 2.4 | Một client engine. Giữ HTTP 50052 làm đường mặc định (đúng image hiện tại) hoặc cài `ext-grpc` và dùng `grpc://engine:50051`. Đổi tên biến cho khớp. | M | Vừa. |
| 2.5 | `WORLDOS_GRAPH_ENABLED` cùng một default trên backend, scheduler và worker. | S | Thấp. |
| 2.6 | Hạ baseline trong `tests/Unit/Architecture/ModuleBoundaryTest.php`. Test ratchet này đã đo 2026-06-13: 119 import Service/Action/Repository chéo module ở tầng domain, cặp lớn nhất Simulation→Narrative = 44. Test fail nếu số tăng. Mỗi PR chỉ giảm một cặp, không viết lại ranh giới một lần. | L | Vừa. |
| 2.7 | Archive OpenSpec đã xong (`vaf-phase-2`) và xóa change rỗng `narrative-loom-hardening` hoặc viết proposal thật. | S | Thấp. |
| 2.8 | Thay `.dev_status.md` bằng một trang trạng thái ngắn (suite nào xanh, nợ nào mở). Chuyển nhật ký cũ sang `docs/sessions/`. | S | Thấp. |
| 2.9 | Coverage tối thiểu cho frontend `features/wavefunction` và PHP Simulation, không đặt ngưỡng ảo cho toàn repo. | M | Thấp. |

### Phase 3 — Vận hành và phạm vi sản phẩm

| # | Việc | Effort | Rủi ro |
|---|---|---|---|
| 3.1 | TLS, secret nằm ngoài git. Centrifugo: bật `client.subscribe_proxy` tới route auth đã có, đặt `client.insecure` thành false, siết `allowed_origins`, bỏ publish `:8000` nếu proxy qua Nginx là đủ. Làm trên stack đang chạy, vì comment trong config nói auth hiện chưa được gọi. | M | Vừa. Realtime gãy nếu tắt `insecure` trước khi proxy subscribe hoạt động. |
| 3.2 | Quyết định social engine: giữ (kèm LICENSE/NOTICE và ranh giới AGPL) hoặc tắt mặc định. | S để quyết, M để gỡ khỏi compose | Cao nếu phân phối mà chưa rõ license. |
| 3.3 | Trace OpenTelemetry cho PHP, engine, Loom. Laravel Rust có sẵn OTel nhưng chưa cần nó để có trace. | M | Thấp. |
| 3.4 | Golden master engine trong CI, artifact số hash, PR đụng `engine/worldos-core/src/systems` phải cập nhật có chủ đích. | M | Vừa. |
| 3.5 | Neo4j: hoặc nối thật và test, hoặc mặc định tắt ở mọi service cho khớp `Null`/relational provider đang được bind. | M | Vừa. |
| 3.6 | Trang runbook deploy Incus đúng với những gì session 2026-08-07 đã học (thứ tự migrate/seed, repo mount read-only). | S | Thấp. |

### Phase 4 — Laravel Rust, đang chạy (quyết định 2026-12-03)

Cổng "chờ 1.0" không còn. Việc đang làm là lát cắt ở mục 5.9. Rủi ro beta (API gãy trước 1.0, issue #557, hàng đợi không tương thích) vẫn đúng và được chấp nhận.

| # | Việc | Effort | Rủi ro |
|---|---|---|---|
| 4.1 | Khi upstream gắn nhãn stable, đọc changelog so với 0.1.5. | S | Thấp. |
| 4.2 | Spike cổng 1 trên bản sao DB. Dừng nếu Timescale hoặc timestamp không đọc được an toàn. | M | Vừa–cao. |
| 4.3 | Strangler GET. PHP vẫn ghi. | L | Vừa. |
| 4.4 | Cắt ghi, auth, queue, scheduler. | XL | Cao. |
| 4.5 | Giữ Next.js. Không chuyển Observatory sang Inertia trong cùng phase. | — | — |

---

## 8. Việc chủ dự án cần chốt

1. Phase 0 được làm trước, gồm bump Next 16.5.0 và Laravel 13 mới nhất, dù tên phase là "quick win". Đây là vá bảo mật cùng dòng, không phải đổi framework.
2. Laravel Rust là đích của orchestrator **sau 1.0**, không phải việc của quý này. Kernel Rust không nhập vào framework đó.
3. Social engine AGPL: giữ và cô lập, hay tắt mặc định.
4. Entropy lệch pha: chấp nhận và ghi vào spec, hay lên lịch sửa kèm rebaseline.
5. 24 Feature fail: sửa cho xanh, hay bỏ test không còn mô tả sản phẩm.

PR này chỉ thêm tài liệu. Không chỉnh dependency, không sửa test, không đụng `.dev_status.md`.
