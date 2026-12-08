# PR 02 – Requirements management

The first business feature adds the requirement domain model, a versioned SQLite schema and server-rendered forms for creation, editing and deletion. The numeric database key is separate from the visible requirement code, so later relationships can reference a stable key. Codes are case-sensitive and unique. Input is trimmed and validated before writes, with database constraints as a second layer of protection.

The foundation router now receives the database path as application state. SQL operations use blocking tasks and fresh connections rather than blocking the async request executor. The overview and navigation now expose the requirements view. Deletion is a POST action following a confirmation page. The existing foundation HTTP tests were updated for the new router signature and landing-page text.

## Verification scope

The test suite covers domain validation, persistence, migration, duplicate codes, missing records, HTTP form behaviour and HTML escaping. Test data is fictional and isolated in temporary SQLite files. On 7 December 2026, all 22 tests passed (6 unit tests and 16 integration tests), formatting and Clippy passed without warnings, and the release build completed in 5.90 seconds. CI passed before [merge](https://github.com/gino23odar/regression-test-planning-app/pull/12). Manual browser verification is not recorded here.

## Remaining work

FR-01 relationship cleanup remains open until the relationship tables exist. Full demo seeding is deferred until the remaining business tables exist. Hosted access protection and final usability/performance verification remain planned.
