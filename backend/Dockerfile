FROM rust:1.97-bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock build.rs ./
COPY migrations ./migrations
COPY src ./src
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/build/target,sharing=locked \
    cargo build --locked --release --bins && \
    mkdir /out && cp target/release/popcatscan target/release/indexer /out/

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /out/popcatscan /usr/local/bin/popcatscan
COPY --from=build /out/indexer /usr/local/bin/indexer
USER 65532:65532
EXPOSE 8080
CMD ["popcatscan"]
