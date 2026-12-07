# Requirements management

FR-01, with partial verification of NFR-03 and NFR-05.

Requirements can be listed, created, edited and deleted. Each has an internal numeric key, unique user-visible code, title, description and criticality (1–3). Codes and text fields are trimmed; codes are case-sensitive. Codes, titles and descriptions must not be blank. Criticality must be an integer from 1 to 3. Duplicate codes are rejected without changing existing records.

The list is ordered by code. Successful writes redirect to the list. Invalid forms preserve input and return HTTP 422; duplicate codes return 409. Missing records return 404. Deletion requires a separate confirmation page and a POST request. The internal key remains stable when the visible code changes.

## Implementation

The domain validates form data before persistence. Migration 001 introduces the requirements table with database constraints. Each request uses a short-lived SQLite connection on a blocking task. No new service or frontend framework is needed.

## Acceptance criteria

- A valid record is saved and remains available after reopening the database.
- Editing a record preserves its internal key and updates its visible fields.
- Duplicate codes, blank fields and invalid criticality do not change stored records.
- Deletion requires confirmation; missing records return 404.
- Existing foundation tests remain applicable.
- The first migration is repeatable and preserves existing data.

