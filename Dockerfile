FROM rust:1.75-slim AS builder

WORKDIR /app
COPY . .
RUN cargo build --release --bin vecinfra-server

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/vecinfra-server /usr/local/bin/vecinfra-server
COPY config/default.toml /app/config/default.toml

ENV RUST_LOG=info
EXPOSE 8080

ENTRYPOINT ["vecinfra-server"]
