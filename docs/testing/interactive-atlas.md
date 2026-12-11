# Interactive Atlas verification

| ID | Procedure | Expected result |
|---|---|---|
| IA-001 | Request graph containing requirements and tests | Requirement description and criticality, test steps, expected result and outcome are returned in the applicable records |
| IA-002 | Request impact for a prerequisite with a cycle and shared test; request missing ID and POST | Affected requirements include the root, tests are deduplicated, missing ID returns 404, POST returns 405 |
| IA-003 | Hover and focus R01; activate via keyboard or pointer; inspect T01 | Full title on hover/focus, short code on canvas, correct fields, relationships and editor link in inspector |
| IA-004 | Search for receipt; locate R03; select focus and change depth | Correct typed record selected, unrelated records dimmed according to depth |
| IA-005 | Select gap, failed-test and dependency-only filters; clear | R04/R06, T01/T07 and four dependencies respectively; full graph restored |
| IA-006 | Select R01 and highlight impact | Five affected requirements and six linked tests highlighted; R05/T06 excluded; clear restores ordinary emphasis |
| IA-007 | Drag nodes, pan, zoom, fit/reset; close inspector with Escape; toggle motion and reduced motion; inspect at narrow widths | No accidental selection while dragging; viewport remains usable; no mandatory animation or page-level overflow |
| IA-008 | Run previous graph and functional workflows | Existing seeded graph counts, rankings, coverage and CSV export remain correct |

IA-001–002 are exercised by the Atlas HTTP tests. The Selenium workflow exercises IA-003–006 and IA-008 in addition to the earlier checks. Pointer dragging, keyboard dismissal, responsive inspector and reduced-motion behaviour also require manual inspection. Expected results are not recorded as observed outcomes.
