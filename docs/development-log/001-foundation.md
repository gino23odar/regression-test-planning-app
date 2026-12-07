# PR 01 – Foundation

Status: in progress.

## Implementation scope

The foundation source contains a local Axum server, environment-based configuration, an Askama landing page, embedded CSS, a liveness endpoint and SQLite startup initialization. Database initialization uses a blocking task outside the async executor. The connection helper enables foreign key enforcement for each connection.

The initial documentation revision incorporates the conception feedback received on 6 December. The functional scope is unchanged; the quality targets, dated plan, glossary, technology rationale and test catalogue have been refined.

## Verification status

The development environment is Ubuntu 24.04.3 LTS with Rust and Cargo 1.100.1. A separate Cargo smoke project compiled and ran successfully, and its formatting and lint checks completed. This confirms toolchain availability, not TestPilot correctness.

Nine foundation tests are present in the source. TestPilot-specific compilation, automated tests, HTTP and database smoke checks, CI and PR review have not yet been verified.

## Remaining work

The foundation does not contain business tables, CRUD operations or analysis algorithms. The next increment introduces requirements management and the first schema migration. Hosted access protection and container deployment remain outside the foundation scope.
