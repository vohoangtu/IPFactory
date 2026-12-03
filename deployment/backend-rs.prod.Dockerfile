# syntax=docker/dockerfile:1

FROM rust:1.100.1-bookworm AS builder
RUN apt-get update && apt-get install -y --no-install-recommends protobuf-compiler \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY engine/proto /src/engine/proto
COPY backend-rs /src/backend-rs
WORKDIR /src/backend-rs
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --no-create-home --shell /usr/sbin/nologin orchestrator
WORKDIR /app
COPY --from=builder /src/backend-rs/target/release/worldos-orchestrator /app/worldos-orchestrator
USER orchestrator
EXPOSE 8088
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8088
CMD ["/app/worldos-orchestrator"]
