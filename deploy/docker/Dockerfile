FROM rust:1.80-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release -p loom-cli || true

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/loom /usr/local/bin/loom || true
CMD ["loom", "version"]
