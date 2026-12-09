# Data model

## Schema version 3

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

## Relationships

| Table | Field | Type and constraints |
|---|---|---|
| requirement_test_links | requirement_id | INTEGER, FK → requirements.id, cascade on delete; part of composite PK |
| requirement_test_links | test_case_id | INTEGER, FK → test_cases.id, cascade on delete; part of composite PK |
| requirement_dependencies | dependent_id | INTEGER, FK → requirements.id, cascade on delete; part of composite PK |
| requirement_dependencies | prerequisite_id | INTEGER, FK → requirements.id, cascade on delete; part of composite PK |

[Migration 003](../../migrations/003_relationships.sql) adds the two relationship tables and indexes on the reverse lookup columns. Composite keys prevent duplicate pairs. The dependency check rejects equal endpoint IDs; cycles among distinct requirements remain valid. A dependency row (A, B) means A depends on B; impact propagates from B to A. Cascading deletes remove relationships without deleting other endpoints. Existing CRUD delete functions require no additional statements because the database enforces this rule on every connection.

![Relational model](diagrams/data-model.svg)

The schema contains four business tables. SQLite also maintains its internal autoincrement metadata.
