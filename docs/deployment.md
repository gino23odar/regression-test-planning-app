# Container deployment

TestPilot provides a local container configuration using a
multi-stage Rust build, a Debian runtime, an unprivileged
application process and a named volume for SQLite storage.

The host port is bound to loopback. This configuration supports
local development and demonstration without exposing the
application publicly.

## Prerequisites

- Git
- Docker Engine
- Docker Compose

## Installation

Clone the repository and execute the following commands from
the project directory:

```sh
docker compose build
docker compose run --rm testpilot --seed-demo
docker compose up -d
```