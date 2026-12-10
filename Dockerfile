FROM rust:bookworm AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY templates ./templates
COPY static ./static
COPY migrations ./migrations
COPY fixtures ./fixtures
RUN cargo build --locked --release

FROM debian:bookworm-slim
RUN groupadd --gid 10001 testpilot && useradd --uid 10001 --gid 10001 --no-create-home testpilot \
    && mkdir -p /app/data && chown -R testpilot:testpilot /app
COPY --from=builder /build/target/release/testpilot /usr/local/bin/testpilot
USER testpilot
WORKDIR /app
ENV TESTPILOT_ADDR=0.0.0.0:8080 TESTPILOT_DB=/app/data/testpilot.db
EXPOSE 8080
STOPSIGNAL SIGINT
ENTRYPOINT ["/usr/local/bin/testpilot"]
