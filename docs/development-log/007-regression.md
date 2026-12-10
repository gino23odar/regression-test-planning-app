# Regression planning

The ranking function consumes the affected set, test cases and requirement-to-test associations. A test is included once and its maximum criticality is computed only from linked affected requirements. Equal criticality is resolved by latest outcome (fail, blocked, not run, pass) and then by test code. Each row explains the ranking key and lists affected codes; impacted requirements without a linked test appear separately.

The impact persistence adapter now exposes a shared graph loader so regression planning can read graph data, tests and associations within a single SQLite read transaction. Selection validation and checkbox state are reused from the impact interface. An action on the impact results passes the selected roots to the planner, which recomputes the report from current data. No schema or dependency changes were needed.

Six domain tests, two persistence tests and four HTTP tests cover ranking, deduplication, gaps, input validation, changed outcomes, graph traversal and workflow handoff. The increment was merged on 9 December 2026 (Lima time), following [successful Rust CI](https://github.com/gino23odar/regression-test-planning-app/actions/runs/48454316304). CSV export and integrated quality verification remain outstanding. The plan is advisory and does not execute tests.
