# Regression planning

## Objective

FR-07: identify a prioritised set of tests for selected changed requirements and their transitive dependents. The plan is a decision aid, not automatic test execution or a guarantee of correctness.

## Behaviour

- Reuse change impact analysis to compute the affected set and explanatory paths.
- Include a test once if it has at least one association to an affected requirement. Show all affected requirement codes linked to that test, ordered by code.
- Rank by descending maximum criticality of the affected requirements linked to the test, then by latest outcome (fail, blocked, not run, pass), then by ascending test code. Criticality takes precedence over status. Associations to unaffected requirements do not contribute to rank.
- Display the ranking reason, test title, latest outcome and linked affected codes. Report affected requirements without tests separately, including their criticality.
- A valid selection with no linked tests produces an empty plan and a gap list. Empty, malformed or stale selections are rejected with readable feedback. Repeated analysis of unchanged data yields the same ordering.
- The planner accepts changed requirements directly or from the change impact results. The selected controls remain checked. All inputs are retrieved in a consistent read transaction; no results are persisted.
- CSV export serialises the displayed result as specified in [integration](008-integration.md).

## Acceptance criteria

| ID | Input | Expected result |
|---|---|---|
| REG-AC-01 | One test linked to two affected requirements | One row with both codes |
| REG-AC-02 | Linked criticalities 1 and 3 versus a failed test linked to criticality 2 | Maximum 3 test first |
| REG-AC-03 | Equal criticalities, all four outcomes and equal-outcome tests | Fail, blocked, not run, pass; code order breaks ties |
| REG-AC-04 | A test linked to affected criticality 1 and unaffected criticality 3 | Rank uses 1 only |
| REG-AC-05 | Affected requirement with no test and an unrelated test | Gap listed; unrelated test excluded |
| REG-AC-06 | Multiple roots or cycles | No duplicate affected requirements or tests |
| REG-AC-07 | Invalid selection or empty workspace | Readable validation or empty-state guidance |
| REG-AC-08 | Export the displayed plan | Equivalent CSV rows, order, reasons and gaps |
