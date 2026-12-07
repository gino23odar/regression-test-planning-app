# Components and source code mapping

| Component | Responsibility | Current source / planned location |
|---|---|---|
| Browser / presentation | Render forms, lists and confirmation pages; accept input. | [base](../../templates/base.html), [overview](../../templates/index.html), [requirements](../../templates/requirements/), [styles](../../static/css/styles.css) |
| Web layer | Route requests, validate input via the domain, coordinate storage and render responses. | [router](../../src/web/mod.rs), [requirements handlers](../../src/web/requirements.rs), [render error](../../src/error.rs) |
| Domain logic | Represent requirements and validate business fields. Coverage, impact and ranking remain planned. | [requirement model](../../src/domain/requirement.rs) |
| Persistence | Open connections, apply schema migrations and read/write requirements using parameterised SQL. | [database](../../src/persistence/database.rs), [requirements repository](../../src/persistence/requirements.rs), [migration](../../migrations/001_requirements.sql) |
| SQLite file / volume | Persist the workspace. One of four business tables exists; container volume remains planned. | `data/testpilot.db` (runtime, ignored); [data model](data-model.md) |
| Application entry / configuration | Read settings, migrate the database off the async executor, start the router with the database path and handle shutdown. | [main](../../src/main.rs), [config](../../src/config.rs) |

The component diagram describes the target architecture. The source mapping reflects the requirements-management increment. Request handlers run synchronous SQL on blocking tasks; domain types do not depend on Axum or rusqlite.
