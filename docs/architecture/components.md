# Components and source code mapping

| Component | Responsibility | Source |
|---|---|---|
| Browser / presentation | Render management lists, forms, confirmation, relationship and analysis views. | [templates](../../templates/), [styles](../../static/css/styles.css), [navigation module](../../static/js/shell.js), [Atlas renderer](../../static/js/atlas.js), [Atlas styles](../../static/css/atlas.css) |
| Web layer | Route HTTP requests, validate input, coordinate storage and render responses. | [router](../../src/web/mod.rs), [Atlas page and JSON endpoint](../../src/web/atlas.rs), [requirements](../../src/web/requirements.rs), [test cases](../../src/web/test_cases.rs), [relationships](../../src/web/relationships.rs), [coverage](../../src/web/coverage.rs), [impact](../../src/web/impact.rs), [regression](../../src/web/regression.rs), [shared helpers](../../src/web/common.rs) |
| Domain logic | Represent and validate requirements, test cases and outcomes. Calculate structural coverage and count test outcomes. Analyse change impact and reconstruct shortest paths. Rank linked tests, identify affected coverage gaps and serialize a plan as CSV. | [requirements](../../src/domain/requirement.rs), [test cases](../../src/domain/test_case.rs), [coverage](../../src/domain/coverage.rs), [impact](../../src/domain/impact.rs), [regression](../../src/domain/regression.rs), [export](../../src/domain/export.rs) |
| Persistence | Open connections, apply migrations, read and write records and relationship pairs; load coverage, dependency and regression inputs in read transactions; seed demo data atomically. | [database](../../src/persistence/database.rs), [requirements](../../src/persistence/requirements.rs), [test cases](../../src/persistence/test_cases.rs), [relationships](../../src/persistence/relationships.rs), [coverage snapshot](../../src/persistence/coverage.rs), [impact snapshot](../../src/persistence/impact.rs), [regression snapshot](../../src/persistence/regression.rs), [demo](../../src/persistence/demo.rs), [fixture](../../fixtures/payment_demo.sql) |
| SQLite file / volume | Enforce relational constraints and persist workspace data. | [migrations](../../migrations/), [data model](data-model.md); runtime `data/testpilot.db`, [local Compose volume](../../compose.yaml); hosted verification outstanding |
| Entry / configuration | Read settings, initialise or explicitly seed the database, start the server and handle shutdown. | [main](../../src/main.rs), [configuration](../../src/config.rs) |

The target component diagram retains the modular monolith. The shared web helpers keep synchronous SQL off the asynchronous executor. Database constraints apply independently of the web interface.

Container packaging is defined in [Dockerfile](../../Dockerfile) and [Compose](../../compose.yaml). The quality scripts exercise the running application without modifying the domain architecture.

The Atlas reuses the transactional regression snapshot loader and exposes a read-only JSON representation. Its force layout and viewport operations run in the browser; no graph state is persisted.

The Atlas inspector, search, filters and neighbourhood focus run in `static/js/atlas.js`. The JSON endpoint includes existing record fields. The read-only impact endpoint in `src/web/atlas.rs` invokes the existing impact domain algorithm and snapshot loader; no derived state is persisted.

The overview handler in `src/web/mod.rs` uses the existing transactional coverage loader and domain summary. Local list filtering runs in `static/js/shell.js` over the rendered records; it does not make database requests. Shared presentation components are defined in `static/css/styles.css`.

The overview reuses the transactional coverage loader and coverage calculation. Management list filters and Atlas interactions execute in local JavaScript; impact highlighting reuses the domain impact algorithm.
