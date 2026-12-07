# PR 01 – Foundation

Merged 7 December 2026: [PR #11](https://github.com/gino23odar/regression-test-planning-app/pull/11).

The first increment establishes a local Axum server, configuration, Askama templates, embedded CSS, a liveness endpoint and SQLite initialisation. Database initialisation runs on a blocking task; foreign keys are enabled per connection. The conception feedback was incorporated into the project plan, quality requirements, glossary, technology rationale and test catalogue.

## Local verification

Ubuntu 24.04.3 LTS, Rust and Cargo 1.100.1. All nine automated tests passed. Formatting and Clippy passed; the release build completed in 34.26 seconds. The landing page was verified in the browser and SQLite initialisation succeeded. The first startup attempt encountered an occupied port; the subsequent attempt started successfully on 127.0.0.1:8080.

The merged PR records the repository history and CI checks. These local results do not establish hosted security, portability or end-to-end performance.

## Remaining scope

Business tables and CRUD operations begin in PR 02. Relationships, analysis, hosted access protection and deployment are later increments.
