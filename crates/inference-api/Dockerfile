FROM rust:1.85-bookworm AS builder
WORKDIR /app

COPY Cargo.toml ./
COPY crates/shared-core ./crates/shared-core
COPY crates/inference-api ./crates/inference-api
COPY crates/edge-agent ./crates/edge-agent

RUN cargo build --release --package inference-api

FROM gcr.io/distroless/cc-debian12
WORKDIR /app

COPY --from=builder /app/target/release/inference-api /app/inference-api
COPY crates/inference-api/artifacts/deceptigraph.onnx /app/artifacts/deceptigraph.onnx

ENV PORT=8080
ENV MODEL_PATH=/app/artifacts/deceptigraph.onnx
ENV RUST_LOG=info

EXPOSE 8080
ENTRYPOINT ["/app/inference-api"]
