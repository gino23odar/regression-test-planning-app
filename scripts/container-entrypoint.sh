#!/bin/sh

set -eu

if [ -n "${RAILWAY_ENVIRONMENT_ID:-}" ]; then
    if [ "${RAILWAY_VOLUME_MOUNT_PATH:-}" != "/app/data" ]; then
        echo "Railway persistent volume must be mounted at /app/data" >&2
        exit 1
    fi

    if [ "${TESTPILOT_DB:-}" != "/app/data/testpilot.db" ]; then
        echo "Invalid hosted database path" >&2
        exit 1
    fi
fi

if [ "$(id -u)" = "0" ]; then
    mkdir -p /app/data
    chown -R testpilot:testpilot /app/data

    exec gosu testpilot "$0" "$@"
fi

if [ "$(id -u)" != "10001" ]; then
    echo "Unexpected application user" >&2
    exit 1
fi

umask 077

echo "TestPilot process UID: $(id -u)"

case "${TESTPILOT_SEED_DEMO:-0}" in
    0)
        ;;
    1)
        if [ "$#" -eq 0 ]; then
            /usr/local/bin/testpilot --seed-demo
        fi
        ;;
    *)
        echo "TESTPILOT_SEED_DEMO must be 0 or 1" >&2
        exit 1
        ;;
esac

exec /usr/local/bin/testpilot "$@"