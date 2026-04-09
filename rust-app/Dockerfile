# Многоэтапная сборка: сначала фиктивный main — кэш слоя с зависимостями (deps пустые, но шаблон универсален)
FROM rust:1.75-bookworm AS builder
WORKDIR /app

COPY Cargo.toml ./
RUN mkdir -p src && echo "fn main() {}" > src/main.rs
RUN cargo build --release

COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates wget \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/lab11-rust /usr/local/bin/server
ENV DATA_DIR=/data \
    PORT=3000
EXPOSE 3000
CMD ["/usr/local/bin/server"]
