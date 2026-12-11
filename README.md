# TestPilot

A lightweight web application for tracing requirements to tests and planning regression testing in small development teams.

**Development baseline:** v0.6.0

The workspace uses a shared dark theme and responsive navigation. The sidebar can be switched to a compact view; core pages remain server-rendered and usable without JavaScript.

## Status

Requirements and test cases can be created, edited, listed and deleted. Test cases store the latest manually recorded outcome. Requirement-to-test links and directed requirement dependencies can be managed in the workspace. Coverage shows linked requirements, gaps and latest test outcomes. Change impact analysis identifies selected requirements and their transitive dependents with explanatory paths. Regression planning ranks linked tests by affected criticality, outcome and code, with uncovered affected requirements shown separately. A CSV download captures the displayed plan, including ranking reasons, coverage gaps and impact paths. Fictional demo data can be loaded explicitly into an empty workspace. The application is intended for local development until hosted access protection is configured.

## Local development

Requirements: stable Rust with Cargo, rustfmt and Clippy, Git and a C compiler. On Ubuntu, `build-essential` and `pkg-config` provide the native build tools. SQLite is bundled with rusqlite.

```sh
cargo run --locked
```

Default address: http://127.0.0.1:8080/. The workspace pages are `/requirements`, `/test-cases`, `/relationships`, `/coverage`, `/impact` and `/regression`. The `/health` route reports process liveness. The server terminates on Ctrl+C.

| Environment variable | Default |
|---|---|
| `TESTPILOT_ADDR` | `127.0.0.1:8080` |
| `TESTPILOT_DB` | `data/testpilot.db` |

Relative database paths resolve from the working directory. Settings are read from the process environment; `.env.example` documents them. Local databases are excluded from version control.

## Demonstration workspace

The optional demo uses a separate database file and does not modify the default workspace:

```sh
TESTPILOT_DB=data/demo.db cargo run --locked -- --seed-demo
TESTPILOT_DB=data/demo.db cargo run --locked
```

The seed command exits after inserting the data. It skips any nonempty workspace; normal startup never reseeds records. Selecting R01 in the regression planner produces six ranked tests and two coverage gaps. The download is a snapshot of the displayed plan. Spreadsheet formula-like text is prefixed for safety. See [demonstration scenario](docs/demo-workflow.md) for expected results.

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
python scripts/verify_release_ui.py --browsers chromium firefox
```

Dependency versions are resolved in `Cargo.lock`.

## Documentation

- [Project profile](docs/project-management/project-profile.md), [plan](docs/project-management/project-plan.md) and [methodology](docs/project-management/methodology.md)
- [Functional requirements](docs/requirements/functional.md), [quality requirements](docs/requirements/non-functional.md) and [traceability](docs/requirements/traceability.md)
- [Architecture](docs/architecture/overview.md), [components](docs/architecture/components.md) and [technology selection](docs/architecture/technology-selection.md)
- [Testing strategy](docs/testing/strategy.md) and [test catalogue](docs/testing/test-cases.md)
- [Foundation specification](docs/specifications/001-foundation.md) and [development record](docs/development-log/001-foundation.md)

- [Requirements specification](docs/specifications/002-requirements.md) and [test case specification](docs/specifications/003-test-cases.md)
- [Data model](docs/architecture/data-model.md)

- [Relationship specification](docs/specifications/004-relationships.md)

- [Coverage specification](docs/specifications/005-coverage.md) and [analysis design](docs/architecture/algorithms.md)

- [Change impact specification](docs/specifications/006-impact.md)

- [Regression planning specification](docs/specifications/007-regression.md)

- [Integrated workflow and export specification](docs/specifications/008-integration.md)

- [Development baseline specification](docs/specifications/010-development-baseline.md)

- [Development milestone deliverables](docs/phase-2-submission.md)

- [Quality verification](docs/testing/quality-verification.md)

- [Known limitations and remaining work](docs/project-management/technical-debt.md)

- [Container deployment](docs/deployment.md)

- [UI foundation specification](docs/specifications/011-ui-foundation.md), [UI verification cases](docs/testing/ui-foundation.md) and [development record](docs/development-log/011-ui-foundation.md)

- [Release verification specification](docs/specifications/015-release-verification.md)
- [Release verification cases](docs/testing/release-verification.md)
- [Release verification record](docs/development-log/015-release-verification.md)
- [Development release evidence](docs/testing/evidence/v0.6.0/)

## Quality and container verification

```sh
cargo build --locked --release
python3 scripts/verify_quality.py
```

For actual Chrome and Firefox verification, create a Python virtual environment and install Selenium (`python -m pip install selenium`), then run `python scripts/verify_browsers.py`. Both scripts write local JSON evidence under `quality-results/`. See [quality verification](docs/testing/quality-verification.md), [browser procedure](docs/testing/browser-verification.md) and [container setup](docs/deployment.md). The Compose configuration is local-only until hosted access protection is verified.

## Relationship atlas

Open `/atlas` to explore the actual workspace as a graph. Solid arrows run from prerequisite to dependent; dashed lines show test associations. Hover or focus a node to reveal its title. Fit, zoom, pan and drag are local presentation operations. The text view provides an alternative and remains available above the interactive rendering limit. See [Atlas specification](docs/specifications/012-atlas-foundation.md) and [verification cases](docs/testing/atlas-foundation.md).

The interactive Atlas includes a record inspector, search by code or title, node and edge filters, neighbourhood focus and read-only change impact highlighting. Motion is optional. Reload the Atlas after editing the workspace. See [interactive Atlas specification](docs/specifications/013-interactive-atlas.md) and [verification](docs/testing/interactive-atlas.md).

## Workspace overview and management

The overview displays live structural coverage and test outcome statistics. Requirements and test cases can be searched and filtered locally; clearing filters restores all rendered rows. The core management and analysis workflows remain server-rendered. See [workspace presentation specification](docs/specifications/014-workspace-redesign.md) and [verification cases](docs/testing/workspace-redesign.md).
