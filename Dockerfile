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

RUN apt-get update \
    && apt-get install -y --no-install-recommends gosu \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 testpilot \
    && useradd \
       --uid 10001 \
       --gid 10001 \
       --no-create-home \
       testpilot \
    && mkdir -p /app/data \
    && chown -R testpilot:testpilot /app

COPY --from=builder \
    /build/target/release/testpilot \
    /usr/local/bin/testpilot

COPY scripts/container-entrypoint.sh \
    /usr/local/bin/container-entrypoint

RUN chmod +x /usr/local/bin/container-entrypoint

USER testpilot

WORKDIR /app

ENV TESTPILOT_ADDR=0.0.0.0:8080 \
    TESTPILOT_DB=/app/data/testpilot.db \
    TESTPILOT_SEED_DEMO=0

EXPOSE 8080

STOPSIGNAL SIGINT

ENTRYPOINT ["/usr/local/bin/container-entrypoint"]