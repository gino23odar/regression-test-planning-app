# TestPilot

A lightweight web application for tracing software requirements to tests and planning regression testing for small development teams. Course project: DLMCSPSE01, Task 1.

## Current status

Foundation (PR 01): HTTP server, HTML templates, local database initialization and automated checks. Requirements management, test cases and analysis are planned; they are not yet available. The server is intended only for local development until access protection and HTTPS are configured.

## Start locally

Install stable Rust with Cargo, rustfmt and Clippy, Git and a C compiler. On Ubuntu, `build-essential` and `pkg-config` are suitable. From the repository root:

```sh
cargo generate-lockfile # only if Cargo.lock does not exist yet
cargo run --locked
```

Open http://127.0.0.1:8080/. The liveness endpoint is `/health`. Stop with Ctrl+C. SQLite is bundled; no separate database server is needed. Default database path: `data/testpilot.db`. Override settings with exported `TESTPILOT_ADDR` and `TESTPILOT_DB` (see `.env.example`). Relative paths are relative to the working directory.

## Verify

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
```

Commit Cargo.lock for repeatability. Local database files and credentials must not be committed.

## Documentation

- [Project profile](docs/project-management/project-profile.md), [plan](docs/project-management/project-plan.md), [methodology](docs/project-management/methodology.md)
- [Functional requirements](docs/requirements/functional.md), [quality targets](docs/requirements/non-functional.md), [traceability](docs/requirements/traceability.md)
- [Architecture](docs/architecture/overview.md), [component mapping](docs/architecture/components.md), [technology selection](docs/architecture/technology-selection.md)
- [Testing strategy](docs/testing/strategy.md), [test catalogue](docs/testing/test-cases.md)
- [Foundation specification](docs/specifications/001-foundation.md), [development record](docs/development-log/001-foundation.md)
