# PR 01 specification — Foundation

Related requirements: foundation support for NFR-03 and NFR-05. Business functionality is outside this increment.

## Objective

Establish an executable local Rust server, database connection helper, automated verification and revised project documentation. No business tables, CRUD, analysis or hosted deployment are required yet.

## Acceptance criteria

- Default local address 127.0.0.1:8080; configurable socket address and database file via environment variables; invalid configuration fails clearly.
- GET / returns a server-rendered page identifying TestPilot and its actual foundation status, with a working CSS route. GET /health returns 200 and `ok`; unknown routes return 404.
- Startup creates the configured SQLite directory/file when necessary; reopening works; each connection enables foreign keys; database failure prevents server startup. Blocking startup SQL is executed off the async executor.
- FND-001–009 pass; rustfmt, Clippy, tests and release build pass. Local manual smoke check confirms page and health route. CI verifies the committed lockfile.
- Dated plan, feedback action tracker, original functional requirements, measurable NFRs, alphabetical glossary, component mapping, technology rationale, test catalogue and references are available and reviewed. The foundation issue and PR are linked, and verification evidence is recorded.

## Technical plan

1. Review specification and documentation baseline.
2. Implement config, startup, database helper and router.
3. Add templates, CSS and tests.
4. Resolve dependencies and format; verify and review.
5. Record results and merge if criteria are satisfied.

Out of scope: feature CRUD, migration framework, dependency graph, export, public hosting and demo authentication. The foundation uses local HTTP only. Health indicates process liveness, not ongoing DB readiness.
