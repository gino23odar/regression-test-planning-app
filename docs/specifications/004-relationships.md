# Relationship management

FR-03 and FR-04 connect existing requirements and test cases. FR-01 also requires removal of associated links when a requirement is deleted.

## Behaviour

- A test case can cover several requirements, and a requirement can have several tests.
- A dependency is directional: A depends on B means that changing B may affect A. Cycles between distinct requirements are allowed.
- Relationships reference internal numeric keys; changing a visible code does not break links.
- Both management views show the linked records. A shared relationships page supports creating and removing links and dependencies.
- A duplicate relationship or self-dependency is rejected. References to missing records are rejected. Removing a link does not delete its endpoints.
- Deleting a requirement removes its test links and dependencies in both directions. Deleting a test case removes its requirement links. Other records remain intact.

## Acceptance criteria

| ID | Expected behaviour |
|---|---|
| REL-AC-01 | T1 can be associated with R1 and R2; both management views reflect the associations. |
| REL-AC-02 | Duplicate test links and duplicate directed dependencies are rejected. |
| REL-AC-03 | A depends on B and B depends on A can coexist; A depends on A is rejected. |
| REL-AC-04 | Links to nonexistent requirements or tests are rejected without changing the database. |
| REL-AC-05 | Removing a relationship preserves both endpoints and unrelated links. |
| REL-AC-06 | Deleting an endpoint cascades only to its relationships. |
| REL-AC-07 | Upgrading schema version 2 retains existing requirements and tests. Restarting retains relationships. |
| REL-AC-08 | Relationship mutations use POST; validation failures provide readable feedback. |

The two relationship tables use composite primary keys and foreign keys with cascading deletion. Repository functions use parameterised SQL; the shared web helpers keep blocking database access off the async executor. Impact traversal and coverage calculation are separate features.
