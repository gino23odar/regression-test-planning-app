# Data model

## Schema version 1

| Table | Field | Type and constraints |
|---|---|---|
| requirements | id | INTEGER primary key, generated and never reused |
| requirements | code | TEXT, unique, nonblank, case-sensitive |
| requirements | title | TEXT, nonblank |
| requirements | description | TEXT, nonblank |
| requirements | criticality | INTEGER, 1–3 |

The internal key is used in URLs and future relationship tables. The visible code can change without changing the internal key. The domain trims input before saving; SQLite enforces uniqueness and valid criticality even if the repository is called outside the web layer.

Migration [001](../../migrations/001_requirements.sql) upgrades an empty version-0 database. The migration and `PRAGMA user_version` update share an immediate transaction. Startup skips the migration if version 1 is already present and rejects unsupported versions. The database path remains configurable. Each connection enables foreign keys and has a five-second busy timeout.

Test cases, requirement-to-test links and directed dependencies will extend this schema in PR 03–04. Deletion of related records cannot yet be verified because there are no relationship tables.
