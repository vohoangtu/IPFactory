# Phase xã hội native

Mô phỏng ý kiến nằm trong `worldos-core::opinion` và được gọi qua gRPC `RunSocialPhase`. `Advance` của kernel không gọi phase này, nên các golden tick cũ không đổi. Phase chỉ chạy khi `universes.axioms` có `social.model`, hoặc khi gọi API.

Mô hình, viết lại từ bài báo (không dùng mã NDlib hay MiroFish):

- `degroot` — DeGroot 1974, một bước `x ← W x`.
- `hegselmann_krause` — trung bình các ý kiến trong khoảng `epsilon`.
- `independent_cascade` — mỗi cạnh thử một lần với xác suất `probability * weight`, RNG `splitmix64(seed, tick, cạnh)`.

Đồ thị là bảng `actor_relationships`. Ý kiến nằm ở `actor_opinions` (nhiều chủ đề). Cascade ghi `graph_outbox` rồi đẩy Neo4j, và publish `social.cascaded` lên `universes:{id}`.

API, sau prefix `/api`:

- `POST /v1/social/cascade` — một bước, cần `simulation:advance`.
- `GET /v1/social/universes/{id}/opinions` — ý kiến và phương sai (polarization).
- `POST /v1/social/posts` — xếp hàng nội dung cho Narrative Loom, trả 202. Mô phỏng không gọi LLM.

Frontend v2.0.0 không có màn social để nối lại.

# Native social phase

Opinion dynamics live in `worldos-core::opinion` and run through the `RunSocialPhase` gRPC method. Kernel `Advance` does not call it, so existing tick goldens stay put. The phase runs when `universes.axioms` contains `social.model`, or when the API is called.

The models are reimplemented from the papers, not from NDlib or MiroFish: DeGroot 1974, Hegselmann–Krause 2002, and Independent Cascade (Kempe, Kleinberg, Tardos 2003). The graph is `actor_relationships`. Opinions are rows in `actor_opinions`. A cascade writes `graph_outbox`, flushes Neo4j, and publishes `social.cascaded`.

`POST /api/v1/social/posts` queues a Loom brief and returns 202. The scheduler job `worldos:social-posts` sends queued rows to `LOOM_URL/social/posts` and backs off on failure. The existing webhook stores `final_prose` when `social_post_id` is set, then publishes `social.post_written`. `max_steps` and `convergence` repeat DeGroot or Hegselmann–Krause until the cap or the largest change is under the threshold. Independent Cascade still runs once. The screen is `/ops/social`.
