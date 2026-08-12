# Stage 1: Build
FROM rust:1.86-slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
RUN cargo build --release
RUN mkdir -p /out && cp target/release/demo-v1 /out/demo

# Stage 2: Runtime
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /out/demo /usr/local/bin/demo
EXPOSE 8080
CMD ["demo"]
