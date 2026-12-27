# syntax=docker/dockerfile:1

FROM rust:1.85-slim-bookworm AS builder
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked --bin testwash

FROM gcr.io/distroless/cc-debian12:nonroot
LABEL org.opencontainers.image.title="testwash" \
      org.opencontainers.image.description="Fast, zero-LLM, cross-language test-weakening CI gate using tree-sitter" \
      org.opencontainers.image.source="https://github.com/Echolonius/testwash" \
      org.opencontainers.image.licenses="MIT"
COPY --from=builder /src/target/release/testwash /usr/local/bin/testwash
WORKDIR /workspace
ENTRYPOINT ["/usr/local/bin/testwash"]
