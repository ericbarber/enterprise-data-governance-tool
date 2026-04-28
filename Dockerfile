FROM rust:1.92-bookworm AS builder

WORKDIR /workspace

COPY Cargo.toml Cargo.toml
COPY crates crates
COPY migrations migrations

RUN cargo build --release -p digc-api

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN useradd --create-home --shell /usr/sbin/nologin digc

WORKDIR /app
COPY --from=builder /workspace/target/release/digc-api /usr/local/bin/digc-api
COPY web web

USER digc
EXPOSE 8080

ENTRYPOINT ["/usr/local/bin/digc-api"]
