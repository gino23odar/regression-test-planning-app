# Functional requirements

Development baseline based on conception v0.3. All eight requirements remain in scope.

| ID | Requirement | Acceptance criteria | Planned PR |
|---|---|---|---|
| FR-01 | Create, edit and delete requirements with unique ID, title, description and criticality (1–3). | Valid edits persist; duplicate IDs and invalid criticality rejected; confirm deletion and remove related links. | 02, 04 |
| FR-02 | Create, edit and delete test cases with unique ID, title, steps, expected result and latest status. | Valid records persist; status is not run, pass, fail or blocked; duplicate IDs and invalid statuses rejected. | 03 |
| FR-03 | Link and unlink tests to requirements. | Many-to-many links appear in both views; duplicates rejected; deleting a test removes its links. | 04 |
| FR-04 | Create and remove directed requirement dependencies. | A depends on B is stored and displayed; self-links and duplicates rejected; cycles permitted. | 04 |
| FR-05 | Show coverage and uncovered requirements. | Coverage = requirements linked to at least one test / all requirements; empty workspace displays N/A. | 05 |
| FR-06 | Analyse selected changed requirements and find all dependents. | Include changed and transitively affected requirements with dependency paths; terminate on cycles without duplicates. | 06 |
| FR-07 | Generate and export a ranked regression plan. | Each linked test once, affected IDs and ranking reasons; impacted requirements without tests listed; CSV matches displayed plan. | 07–08 |
| FR-08 | Provide realistic demonstration data. | Fictional payment workflow with requirements, test steps, dependency links, outcomes and intentional gaps. | 02–08 |

## Baseline analysis rules (slide 7)

If A depends on B, a change to B may affect A. Traverse dependent requirements with breadth-first search and a visited set. Deduplicate tests. Rank by descending maximum criticality among linked impacted requirements, then by status (fail, blocked, not run, pass), then by test identifier. Show paths and ranking reasons. Coverage describes associations, not passed tests. The plan is a decision aid.

## Clarifications for development

The human-readable unique ID may be stored separately from an internal database primary key. A single explanatory shortest path per affected requirement is sufficient. Stable path tie-breaking is planned for PR 06.
