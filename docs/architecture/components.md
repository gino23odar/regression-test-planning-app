# Components and source code mapping

| Component | Responsibility | Current source |
|---|---|---|
| Browser / presentation | Render lists, forms and confirmation pages; accept input | [base](../../templates/base.html), [overview](../../templates/index.html), [requirements](../../templates/requirements/), [test cases](../../templates/test_cases/), [styles](../../static/css/styles.css) |
| Web layer | Route requests, coordinate validation and storage, render responses | [router](../../src/web/mod.rs), [requirements](../../src/web/requirements.rs), [test cases](../../src/web/test_cases.rs), [common helpers](../../src/web/common.rs), [render error](../../src/error.rs) |
| Domain logic | Represent requirements, test cases and valid outcomes; validate business fields | [requirement](../../src/domain/requirement.rs), [test case and status](../../src/domain/test_case.rs) |
| Persistence | Manage connections, migrations and parameterised queries | [database](../../src/persistence/database.rs), [requirements](../../src/persistence/requirements.rs), [test cases](../../src/persistence/test_cases.rs), [migrations](../../migrations/) |
| SQLite file / volume | Persist workspace records | `data/testpilot.db` (runtime, ignored); [data model](data-model.md) |
| Application entry / configuration | Load settings, migrate database and start/stop server | [main](../../src/main.rs), [config](../../src/config.rs) |

The component diagram describes the target architecture. Relationships, analysis and hosted persistence are not yet implemented. The shared web helper keeps synchronous database work outside the async executor for both current management features.
