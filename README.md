# TestPilot

A lightweight regression planning and requirements traceability application for QA engineers and software development teams.

![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust)
![Axum](https://img.shields.io/badge/Axum-Web%20framework-6956B8)
![SQLite](https://img.shields.io/badge/SQLite-Database-003B57?logo=sqlite)
![Development release](https://img.shields.io/badge/Version-0.6.0-8B5CF6)
![CI](https://github.com/gino23odar/regression-test-planning-app/actions/workflows/ci.yml/badge.svg)

## Overview

TestPilot connects business requirements, test cases and functional dependencies within a single workspace.

When requirements change, the application identifies directly and transitively affected functionality, determines the associated test cases, highlights coverage gaps and generates a prioritised regression plan.

The application combines a server-rendered workspace with an interactive relationship Atlas to support both structured management and visual exploration.

![TestPilot workspace dashboard](docs/images/dashboard.png)
![Interactive relationship Atlas](docs/images/atlas.png)

## Features

| Feature | Description |
|---|---|
| Requirements management | Create, edit and manage requirements and business criticality. |
| Test case management | Maintain test steps, expected results and latest recorded outcomes. |
| Traceability | Associate requirements with tests and define directed dependencies. |
| Coverage analysis | Identify covered and uncovered requirements independently of test outcomes. |
| Change impact analysis | Identify direct and transitive dependents with explanatory paths. |
| Regression planning | Rank affected tests according to business criticality and latest outcome. |
| CSV export | Export the displayed regression plan, coverage gaps and impact paths. |
| Workspace dashboard | Review live requirement, test and coverage statistics. |
| Relationship Atlas | Explore requirements, tests and dependencies through an interactive constellation graph. |

## Relationship Atlas

The Atlas provides a read-only visual representation of the current workspace.

- Automatic force-directed graph positioning.
- Connectivity-based node sizing and constellation styling.
- Short identifiers with full titles on hover or keyboard focus.
- Contextual record inspection and related-record navigation.
- Search by code or title.
- Requirement, test, relationship and outcome filters.
- Neighbourhood focus and depth controls.
- Transitive change impact highlighting.
- Zoom, pan, drag, fit and layout reset.
- Optional animation with reduced-motion support.
- Textual representation of records and relationships.

Dependency arrows follow the direction of potential impact, from prerequisite to dependent. Test associations are represented by dashed lines.

The interactive renderer supports up to 300 nodes and 3,000 relationships. Above either limit, the complete textual representation remains available.

Graph operations do not modify stored records. Reload the Atlas after editing the workspace.

![Atlas record inspection and impact highlighting](docs/images/atlas-inspector.png)

## Architecture

TestPilot follows a modular monolith architecture, separating presentation, application coordination, domain logic and persistence.

| Layer | Technology |
|---|---|
| Application | Rust |
| HTTP server | Axum and Tokio |
| Server-rendered presentation | Askama |
| Interactive presentation | HTML, CSS, JavaScript and SVG |
| Persistence | SQLite and rusqlite |
| Browser verification | Selenium WebDriver |
| Continuous integration | GitHub Actions |
| Container packaging | Docker and Docker Compose |

Coverage, impact analysis and regression ranking are implemented independently of presentation and persistence concerns.

The Atlas reuses existing transactional workspace snapshots and the domain impact algorithm. No separate graph database or frontend framework is required.

See the [architecture documentation](docs/architecture/overview.md), [component mapping](docs/architecture/components.md) and [algorithm descriptions](docs/architecture/algorithms.md).

## Getting started

### Prerequisites

- Stable Rust with Cargo, rustfmt and Clippy.
- Git.
- A compatible C compiler.

On Ubuntu, the native build dependencies can be installed with:

```sh
sudo apt install build-essential pkg-config
```

SQLite is bundled through rusqlite.

### Run locally

```sh
git clone https://github.com/gino23odar/regression-test-planning-app.git
cd regression-test-planning-app

cargo run --locked
```

Open http://127.0.0.1:8080.

The database is initialised automatically. Stop the application with Ctrl+C.

### Configuration

| Environment variable | Default |
|---|---|
| `TESTPILOT_ADDR` | `127.0.0.1:8080` |
| `TESTPILOT_DB` | `data/testpilot.db` |

Relative database paths resolve from the working directory. Settings are read from the process environment, and `.env.example` documents the available configuration.

## Demonstration workspace

A fictional payment-processing workspace is provided for evaluating the application without creating records manually.

```sh
TESTPILOT_DB=data/demo.db cargo run --locked -- --seed-demo

TESTPILOT_DB=data/demo.db cargo run --locked
```

The seed operation is explicit and skips nonempty workspaces. Normal application startup does not overwrite existing records.

### Example scenario

Select requirement R01 in the change impact or regression planning interface.

| Measurement | Expected result |
|---|---:|
| Workspace requirements | 6 |
| Workspace test cases | 7 |
| Structural coverage | 66.7% |
| Affected requirements | 5 |
| Ranked tests | 6 |
| Affected coverage gaps | 2 |

Expected regression ranking:

`T01 → T03 → T02 → T07 → T04 → T05`

The exported CSV represents the displayed regression plan, including ranking reasons, affected requirements and coverage gaps.

See the [demonstration workflow](docs/demo-workflow.md) for further details.

![Prioritised regression plan](docs/images/regression-plan.png)

## Container deployment

The application can also be built and executed using Docker Compose.

```sh
docker compose build
docker compose run --rm testpilot --seed-demo
docker compose up -d
```

The seed command is optional.

Open http://127.0.0.1:8080.

The container runs an unprivileged application process and stores workspace records in a named SQLite volume.

Stop the application with:

```sh
docker compose down
```

See the [deployment documentation](docs/deployment.md) for configuration, persistence and deployment considerations.

The supplied container configuration is intended for local use. Public deployment requires appropriate access protection and HTTPS configuration.

## Verification

### Automated Rust checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
```

Dependency versions are resolved in `Cargo.lock`.

### Browser and quality verification

Create a Python virtual environment and install Selenium:

```sh
python3 -m venv .venv-quality
source .venv-quality/bin/activate
python -m pip install selenium
```

Build the release binary and execute the verification procedures:

```sh
cargo build --locked --release

python scripts/verify_quality.py

python scripts/verify_browsers.py --browsers chrome firefox

python scripts/verify_release_ui.py --browsers firefox
```

Browser verification requires the corresponding browsers and compatible WebDriver setup.

The scripts retain their results locally under `quality-results/`.

### Development release results

| Verification | Observed result |
|---|---|
| Rust CI | Passed |
| Impact analysis benchmark | 2.979 ms p95 |
| Performance acceptance threshold | 2,000 ms |
| Measured benchmark requests | 30 |
| Application persistence | 3/3 restart checks passed |
| Google Chrome 159.0.8154.58 | Complete browser scenario passed |
| Firefox 158.0 | Complete browser scenario passed |
| Atlas scalability in Firefox | 300 nodes and 500 relationships rendered |
| Mean Atlas load-to-ready duration | 497.94 ms |
| Oversized graph fallback | Passed |
| Accessible-name inspection | No unnamed controls across 765 inspected control instances |

The HTTP benchmark uses 100 requirements, 300 dependencies, 200 test cases and 200 test associations.

The Atlas measurements describe the synthetic workspace in the tested local environment and are supplementary to the original performance acceptance criteria.

The additional Chromium verification attempt was blocked by a browser startup failure. Independent usability evaluation and hosted security acceptance remain separate verification activities.

See the [quality verification record](docs/testing/quality-verification.md), [release verification procedures](docs/testing/release-verification.md) and [development release evidence](docs/testing/evidence/v0.6.0/).

## Documentation

### Requirements and design

- [Project profile](docs/project-management/project-profile.md)
- [Functional requirements](docs/requirements/functional.md)
- [Non-functional requirements](docs/requirements/non-functional.md)
- [Requirements traceability](docs/requirements/traceability.md)
- [Architecture overview](docs/architecture/overview.md)
- [Components and source code mapping](docs/architecture/components.md)
- [Technology selection](docs/architecture/technology-selection.md)
- [Data model](docs/architecture/data-model.md)
- [Algorithms](docs/architecture/algorithms.md)

### Development and verification

- [Project plan](docs/project-management/project-plan.md)
- [Development methodology](docs/project-management/methodology.md)
- [Development specifications](docs/specifications/)
- [Development records](docs/development-log/)
- [Testing strategy](docs/testing/strategy.md)
- [Test catalogue](docs/testing/test-cases.md)
- [Browser verification](docs/testing/browser-verification.md)
- [Release verification](docs/testing/release-verification.md)
- [Consolidated verification report](docs/testing/verification-report.md)
- [Deployment](docs/deployment.md)
- [Changelog](CHANGELOG.md)

### Academic project

- [Development milestone deliverables](docs/phase-2-submission.md)
- [Conception review and tutor feedback](docs/project-management/tutor-feedback.md)
- [Known limitations and remaining work](docs/project-management/technical-debt.md)

## Project status

**Current version: 0.6.0 — Development release**

The original functional scope and planned user experience enhancements have been implemented.

Remaining activities concern development feedback, outstanding acceptance checks, hosted deployment and finalisation.

The application manages a single workspace and does not execute tests automatically. Regression plans are advisory and are based on stored requirements, relationships, business criticality and recorded test outcomes.

## Disclosure

Grammarly was used on the documentation and visible text in the UI to improve grammar and diction.