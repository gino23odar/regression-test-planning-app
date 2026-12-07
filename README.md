# TestPilot

A lightweight web application for tracing requirements to tests and planning regression testing in small development teams.

## Status

The initial foundation contains a local HTTP server, server-rendered HTML and SQLite initialization. Requirements management, test case management and analysis are planned. The foundation is not intended for public deployment.

## Local development

Requirements: stable Rust with Cargo, rustfmt and Clippy, Git and a C compiler. On Ubuntu, `build-essential` and `pkg-config` provide the native build tools. SQLite is bundled with rusqlite.

```sh
cargo run --locked
```

Default address: http://127.0.0.1:8080/. The `/health` route reports process liveness. The server terminates on Ctrl+C.

| Environment variable | Default |
|---|---|
| `TESTPILOT_ADDR` | `127.0.0.1:8080` |
| `TESTPILOT_DB` | `data/testpilot.db` |

Relative database paths resolve from the working directory. Settings are read from the process environment; `.env.example` documents them. Local databases are excluded from version control.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
```

Dependency versions are resolved in `Cargo.lock`.

## Documentation

- [Project profile](docs/project-management/project-profile.md), [plan](docs/project-management/project-plan.md) and [methodology](docs/project-management/methodology.md)
- [Functional requirements](docs/requirements/functional.md), [quality requirements](docs/requirements/non-functional.md) and [traceability](docs/requirements/traceability.md)
- [Architecture](docs/architecture/overview.md), [components](docs/architecture/components.md) and [technology selection](docs/architecture/technology-selection.md)
- [Testing strategy](docs/testing/strategy.md) and [test catalogue](docs/testing/test-cases.md)
- [Foundation specification](docs/specifications/001-foundation.md) and [development record](docs/development-log/001-foundation.md)
