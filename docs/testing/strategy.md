# Testing strategy

Test cases define inputs, actions and expected results before feature implementation. Rust unit tests cover pure validation and analysis rules; integration tests cover SQLite, HTTP routes and CSV. Temporary databases isolate persistence tests. Fictional payment-workflow fixtures include cycles, shared tests and intentional coverage gaps. Playwright will verify user workflows in Chrome and Firefox, followed by performance, restart, security and clean-install checks.

PR 01 introduces configuration unit tests and HTTP/database integration tests. No managed test cases are executed by the application itself. Application tests verify TestPilot, not the fictional software it models.

Local verification and CI cover formatting, Clippy with warnings denied, Cargo tests and release compilation. Development records capture test outcomes and evidence. Failed checks remain open until resolved. Full quality verification is planned for later increments.
