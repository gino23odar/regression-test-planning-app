# Data model

## Schema version 2

| Table | Field | Type and constraints |
|---|---|---|
| requirements | id | INTEGER primary key, autoincrement |
| requirements | code | TEXT, unique, nonblank, case-sensitive |
| requirements | title | TEXT, nonblank |
| requirements | description | TEXT, nonblank |
| requirements | criticality | INTEGER, 1–3 |
| test_cases | id | INTEGER primary key, autoincrement |
| test_cases | code | TEXT, unique, nonblank, case-sensitive |
| test_cases | title | TEXT, nonblank |
| test_cases | steps | TEXT, nonblank |
| test_cases | expected_result | TEXT, nonblank |
| test_cases | status | TEXT, one of not run, pass, fail or blocked; default not run |

The internal keys are independent of editable visible codes. Uniqueness is scoped to each table. Domain validation trims text and the database enforces field and status constraints. Only the latest manually recorded test outcome is stored.

[Migration 001](../../migrations/001_requirements.sql) creates the requirements table; [migration 002](../../migrations/002_test_cases.sql) adds the test case table. Startup applies outstanding migrations in order using `PRAGMA user_version`. Schema changes and version updates share an immediate transaction. Unsupported versions are rejected. Each connection enables foreign keys and has a five-second busy timeout.

The target model includes two additional relationship tables. Link cleanup is not yet implemented because those tables do not exist.
