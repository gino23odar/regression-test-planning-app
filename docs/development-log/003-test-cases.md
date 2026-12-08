# Test case management

Test case management follows the requirements workflow: validation in the domain, parameterised SQL in the repository and server-rendered forms in the web layer. A typed `TestStatus` enum represents the four permitted outcomes. The latest outcome can be edited with the other test fields; no execution history is stored.

The migration mechanism now applies outstanding migrations sequentially in one transaction. Existing requirements are retained when the test case table is added. The earlier migration tests have been adjusted to expect the current schema version rather than version 1.

The blocking database task, template rendering and web error handling are shared by both management modules. This removes duplicated infrastructure while keeping their form and business logic separate. Navigation links to both management pages.

## Verification

The previous baseline passed 22 automated tests. The new suite covers status validation, CRUD, migration from an existing database, invalid and duplicate writes, confirmation, missing records and escaped output. Execution results for this increment are not yet recorded.

## Remaining scope

Tests and requirements can be maintained independently. Associations, dependency propagation, coverage and regression planning are still outstanding. The application does not execute the managed tests.
