# Components and source code mapping

The following mapping distinguishes foundation source files from components planned for later increments. Local verification of the foundation is pending.

| Component | Responsibility | Current source / planned location |
|---|---|---|
| Browser / presentation | Render HTML/CSS, accept input and show analysis outputs. | [base](../../templates/base.html), [overview](../../templates/index.html), [styles](../../static/css/styles.css); forms and results planned |
| Web layer | Handle HTTP routing, render templates, validate request shape and coordinate domain/persistence operations. | [router](../../src/web/mod.rs), [render error](../../src/error.rs); feature routes planned |
| Domain logic | Represent requirements/tests; enforce business rules; calculate coverage, impact and ranking without HTTP or SQL. | Planned `src/domain/` (PR 02–07); not present in PR 01 |
| Persistence | Open SQLite connections and retrieve/store records; enforce relational constraints and atomic writes. | [database helper](../../src/persistence/database.rs); business repositories and migrations planned |
| SQLite file / volume | Persist four business tables and relationships between restarts. | Default `data/testpilot.db` (runtime, ignored); schema and persistent container volume planned |
| Application entry / configuration | Read settings, initialize database off the async executor, start server and handle shutdown. | [main](../../src/main.rs), [config](../../src/config.rs) |

The component diagram describes the target architecture; the table records the current source mapping.
