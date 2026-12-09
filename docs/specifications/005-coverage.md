# Coverage analysis

## Objective

FR-05: show the proportion of requirements linked to at least one test and identify uncovered requirements. The overview must distinguish structural coverage from execution results.

## Behaviour

- Coverage is the number of distinct covered requirements divided by the total number of requirements, multiplied by 100.
- A requirement is covered when at least one test is linked, regardless of the latest outcome. Multiple links do not increase its contribution.
- An empty requirements list has no defined percentage and displays N/A.
- The coverage page displays total requirements, covered requirements, uncovered requirements, total tests and counts by outcome. Uncovered requirements are ordered by code, with title and criticality visible.
- The result is calculated from the current workspace on each request. Unlinking or deleting the last associated test makes a requirement uncovered. Dependency links alone do not provide coverage.
- The requirements list distinguishes uncovered requirements from covered ones.

## Acceptance criteria

| ID | Input | Expected result |
|---|---|---|
| COV-AC-01 | No requirements | N/A; no gaps |
| COV-AC-02 | Four requirements, no links | 0.0%; four gaps |
| COV-AC-03 | Four requirements, three covered, one with two tests | 75.0%; one gap |
| COV-AC-04 | All requirements linked | 100.0%; no gaps |
| COV-AC-05 | Failed, blocked or unexecuted linked tests | Requirements still count as covered; outcome counts shown independently |
| COV-AC-06 | Remove the last link or delete its test | Coverage and gaps reflect the change on the next request |
| COV-AC-07 | Visit the coverage page and requirements list | Labelled metrics, readable gap list and navigation to manage data |

## Design

The domain calculation receives requirement values, test cases and linked requirement IDs. A set counts each covered requirement once. The persistence layer reads the inputs in one SQLite read transaction; the web layer calls the domain function and renders the result. No additional schema or stored coverage values are required. Calculation is linear in the number of records and links, excluding database query ordering.
