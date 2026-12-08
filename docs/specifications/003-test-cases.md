# Test case management

## Scope

FR-02: maintain test cases and their latest manually recorded outcome. Each case has a unique visible code, title, steps, expected result and status. Execution history and automatic execution are outside the scope.

## Acceptance criteria

- Cases can be listed, created, edited and deleted from the browser. The list is sorted by code.
- Codes, titles, steps and expected results are nonblank after trimming. Codes are case-sensitive and unique within the test case table.
- The permitted outcomes are `not run`, `pass`, `fail` and `blocked`. New forms default to `not run`; editing can change the outcome without changing the internal key.
- Duplicate or invalid writes leave existing records unchanged. Invalid forms return 422 with feedback; duplicate codes return 409. Missing records return 404.
- Deletion requires a confirmation page and a POST request. A GET request never deletes data.
- All fields persist after reopening the database. A migration from schema version 1 preserves existing requirements. Fresh and existing databases reach schema version 2.
- Existing requirement workflows and automated tests continue to work. User-provided text is escaped when rendered.

## Design

The test case domain model uses a typed status enum. The repository uses parameterised SQL and stable numeric keys. The web layer reuses the blocking database boundary and rendering/error handling used by requirements management. The second migration extends the existing database transactionally. Tests use temporary SQLite databases.
