# Workspace presentation verification

| ID | Procedure | Expected result |
|---|---|---|
| WR-001 | Open overview with no requirements | Zero totals for empty workspace; coverage N/A |
| WR-002 | Open overview with linked and unlinked requirements, including a failing linked test; remove last link and reload | Counts and structural coverage reflect the database; test outcomes remain independent |
| WR-003 | Search requirements by title, select uncovered, combine filters and clear | Matching rows only; clear restores all; empty match is explained |
| WR-004 | Filter tests by latest outcome, clear | Correct rows; no mutation |
| WR-005 | Inspect editors, deletion confirmation, relationship forms, analysis result tables and coverage meter | Existing actions, field labels, results and validation remain available |
| WR-006 | At 390 px inspect the overview and all management and analysis routes; disable JavaScript and revisit core workflows | No page-level overflow; local wide-table scroll; full server-rendered lists and forms remain available |
| WR-007 | Repeat the full Selenium scenario including Atlas and CSV export | Original ranking, paths, gaps and browser actions unchanged |

WR-001–002 are covered by the foundation and workspace HTTP tests. WR-003–004, WR-006 (viewport overflow) and WR-007 are exercised by the extended browser scenario. WR-005 and no-JavaScript checks require manual inspection. Expected results are not observed outcomes. Use a separate result filename for this increment.
