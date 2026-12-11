# Test catalogue

Expected results are specifications, not observed outcomes. FND-001–009 passed locally on 7 December 2026. The functional and quality cases below specify expected behaviour; results are recorded in the development logs.

| ID | Input / action | Expected result | Implementation |
|---|---|---|---|
| FND-001 | Parse 127.0.0.1:8080 and data/example.db | Parsed port and path match | src/config.rs: accepts_valid_settings |
| FND-002 | Parse invalid address | Error returned | src/config.rs: rejects_invalid_address |
| FND-003 | Blank path or :memory: | Error returned | src/config.rs: rejects_empty_or_in_memory_database |
| FND-004 | GET / | 200 HTML, TestPilot and current workspace notice | tests/foundation.rs: home_renders_html |
| FND-005 | GET /health | 200 and ok | tests/foundation.rs: health_reports_liveness |
| FND-006 | GET /static/css/styles.css | 200, CSS content type | tests/foundation.rs: stylesheet_is_served_as_css |
| FND-007 | GET /missing | 404 | tests/foundation.rs: unknown_route_returns_404 |
| FND-008 | Initialize nested temp file twice, reconnect | File exists; foreign_keys = 1 | tests/foundation.rs: database_initialization_is_repeatable_and_enables_foreign_keys |
| FND-009 | Initialize using directory as file | Error returned | tests/foundation.rs: database_initialization_rejects_directory_as_file |

## Functional acceptance catalogue

| ID | Requirement | Input / action | Expected result |
|---|---|---|---|
| TC-001 | FR-01 | Create R1 with title, description, criticality 3; edit title; reopen DB | New title persisted |
| TC-002 | FR-01 | Insert R1 twice | Duplicate rejected; original unchanged |
| TC-003 | FR-01 | Set criticality 4 or omit mandatory title | Rejected; no invalid record |
| TC-004 | FR-02 | Create T1 with steps/expected result; change not run to fail; reopen DB | Fail persisted; invalid statuses and duplicate ID rejected; edit/delete work |
| TC-005 | FR-03 | Link T1 to R1 and R2, then unlink R2 | Both views agree; only R1 remains linked |
| TC-006 | FR-03 | Link T1 to R1 twice | Duplicate rejected |
| TC-007 | FR-04 | A depends on A; then A depends on B and B depends on A | Self-link rejected; two-node cycle permitted; duplicate rejected |
| TC-008 | FR-01,03,04 | Delete a requirement with links and dependency edges; delete linked test | Related edges/links removed; unrelated records preserved |
| TC-009 | FR-05 | Four requirements, three linked; one has two tests | 75% coverage; one gap |
| TC-010 | FR-05 | Zero requirements; then four with none linked; then all linked | N/A, 0%, 100% respectively |
| TC-011 | FR-06 | B depends on A; C depends on B; D disconnected; change A | A,B,C returned, path A→B→C; D excluded |
| TC-012 | FR-06 | A↔B cycle; change A | A and B exactly once; terminates |
| TC-013 | FR-06 | B and C depend on A, D depends on B and C; E isolated; change A and E | A,B,C,D,E once; stable explanatory path |
| TC-014 | FR-07 | T1 linked to impacted R1 and R2 | T1 appears once with both affected IDs |
| TC-015 | FR-07 | T1 linked to criticalities 1 and 3; T2 linked to 2 | T1 first even if T2 failed; maximum 3 used |
| TC-016 | FR-07 | Equal criticality tests with all four outcomes; two failed IDs T01 and T02 | Fail (T01 then T02), blocked, not run, pass |
| TC-017 | FR-07 | Impacted R3 has no tests; unrelated R4 linked to T4 | R3 listed as gap; T4 excluded |
| TC-018 | FR-07 | Export displayed plan containing comma/quote title and gap | Parsed CSV matches rows, ordering, reasons and gaps; safe spreadsheet text handling |
| TC-019 | FR-08 | Seed fictional payment workspace; repeat start after edit | Expected fixtures and gaps exist; restart does not overwrite edits |

## Quality cases (planned)

| ID | Requirement | Procedure | Expected result |
|---|---|---|---|
| TC-020 | NFR-01 | Time first-time representative user selecting changes, reviewing plan, exporting; inspect control names | ≤120 s without guidance; accessible names present |
| TC-021 | NFR-02 | 100 requirements, 300 edges, 200 tests; 30 measured HTTP impact requests; document host | Nearest-rank p95 (29th sorted duration) ≤2 s |
| TC-022 | NFR-03 | Store fixture; compare records after three restarts | Identical data |
| TC-023 | NFR-03 | Reject invalid writes and force failure in multi-record operation | No partial changes |
| TC-024 | NFR-04 | Request each protected hosted route without valid access | Access denied; no mutation |
| TC-025 | NFR-04 | Check HTTPS/HTTP behaviour and scan version history for active secrets | Secure traffic and no active committed credentials found |
| TC-026 | NFR-05 | Run full CI, Clippy and tests | All specified checks pass, no warnings |
| TC-027 | NFR-05 | Inspect ranking dependencies; change ranking order in isolated verification if needed | No HTTP/persistence changes necessary |
| TC-028 | NFR-06 | Fresh clone, documented container installation and startup | App usable, data persistent |
| TC-029 | NFR-06 | Run core Selenium WebDriver flow in Google Chrome and Firefox | All scenarios pass; versions recorded |

## Requirements management cases

| ID | Input / action | Expected result |
|---|---|---|
| REQ-001 | Parse ` R1 `, ` Authorise payment `, ` Validate card `, `3` | Trimmed fields; criticality 3 |
| REQ-002 | Blank code, title or description | Validation error |
| REQ-003 | Criticality 0, 4, nonnumeric or fractional | Validation error |
| REQ-004 | Create R1, edit code/title/criticality, reopen file | Stable numeric key; edited fields persisted |
| REQ-005 | Insert R1 twice; change R2 code to R1 | Both duplicate writes fail; existing records unchanged |
| REQ-006 | Delete R1; query/update/delete missing ID | R1 absent; other records unchanged; missing operations reported |
| REQ-007 | Initialise twice with data already stored | Current schema version; data retained |
| REQ-008 | Open an empty PR 01 SQLite file | Requirements table created without manual reset; current schema applied |
| REQ-009 | GET list/new form, POST valid creation, GET edit, POST edit | Empty state; labelled form; redirects; updated data visible |
| REQ-010 | POST duplicate or invalid fields | 409 or 422; readable feedback; original data unchanged |
| REQ-011 | GET confirmation, then POST deletion | GET does not mutate; POST removes record; missing ID gives 404 |
| REQ-012 | Store a title containing HTML markup | Markup escaped in rendered output |
| REQ-013 | Direct SQL insert with criticality 4 | Database constraint rejects insert |

REQ-001–003 cover domain validation; REQ-004–008 and REQ-013 cover persistence; REQ-009–012 cover the HTTP workflow. TC-008 covers relationship cleanup.

## Test case management cases

| ID | Input / action | Expected result |
|---|---|---|
| CASE-001 | Parse a case with surrounding whitespace | Text fields trimmed; valid outcome retained |
| CASE-002 | Blank code, title, steps or expected result | Validation error |
| CASE-003 | Parse all four outcomes and invalid alternatives | Four accepted; invalid alternatives rejected |
| CASE-004 | Create, edit and reopen test case | Stable key; all edited fields persisted |
| CASE-005 | Create duplicate code; edit another case to that code | Both writes rejected; existing data unchanged |
| CASE-006 | Delete one case, repeat deletion and update missing key | Missing record reported; unrelated record retained |
| CASE-007 | Upgrade version 1 containing a requirement | Version 2; existing requirement preserved; test table available |
| CASE-008 | Repeat initialization with a stored test | Version 2; test retained |
| CASE-009 | Direct SQL write with invalid outcome | Database rejects write |
| CASE-010 | GET list/new, POST create, GET edit, POST update | Labelled form with not run default; redirect; updated outcome visible |
| CASE-011 | POST duplicate, missing fields and invalid outcome | 409 or 422; readable feedback; existing data unchanged |
| CASE-012 | GET deletion confirmation, then POST; access deleted record | GET does not mutate; POST deletes; missing record returns 404 |
| CASE-013 | Store HTML markup in a test title | Markup escaped in rendered list |

CASE-001–003 are domain tests; CASE-004–009 exercise persistence; CASE-010–013 exercise HTTP. They support TC-004 and the relevant reliability checks. Relationship deletion is covered by REL-005, REL-006 and REL-011.

## Relationship cases

| ID | Input / action | Expected result |
|---|---|---|
| REL-001 | Link T1 to R1 and R2, then remove one link | Both links initially present; only the requested link removed |
| REL-002 | Insert the same test link twice; use a nonexistent endpoint | Constraints reject both; valid links unchanged |
| REL-003 | Add A depends on B and B depends on A; remove one direction | Both directions valid; removal preserves the opposite direction |
| REL-004 | Insert duplicate, self or nonexistent dependency | Invalid writes rejected |
| REL-005 | Delete a requirement with incoming/outgoing edges and test links | All its links removed; unrelated rows preserved |
| REL-006 | Delete a linked test case | Only its links removed; requirements remain |
| REL-007 | Upgrade a version-2 database with requirement and test records; add link and restart | Version 3; records and relationships retained |
| REL-008 | Create test links via HTTP; visit both management views; remove one | Links displayed in both views; redirect after mutation; remaining link retained |
| REL-009 | Create a dependency via HTTP; visit requirements and relationships views; remove it | Direction displayed correctly; no remaining edge |
| REL-010 | Submit duplicate links, self-dependency and missing endpoint through HTTP | 409, 422 and 404 respectively; readable errors |
| REL-011 | Delete linked records through existing confirmation routes | Cascading cleanup verified; GET confirmation does not mutate |

REL-001–007 cover SQLite persistence and constraints. REL-008–011 exercise the HTTP workflow. These cases refine TC-005–008.

## Coverage cases

| ID | Input / action | Expected result |
|---|---|---|
| COV-001 | Empty requirements; one unlinked test | N/A, zero gaps, one test |
| COV-002 | Four requirements without links | 0%; four gaps |
| COV-003 | Four requirements, three covered; repeated linked ID | 75%; one gap |
| COV-004 | Two requirements, both covered | 100%; no gaps |
| COV-005 | Four tests with different outcomes; one covered requirement; unknown linked ID | All outcome counts equal one; unknown ID ignored |
| COV-006 | Read three requirements, shared test and second link on one requirement | Two covered, one gap, two tests |
| COV-007 | Unlink one of two tests, then delete the remaining linked test | Covered until last link removed; then uncovered |
| COV-008 | Delete an uncovered requirement and then a covered requirement | Denominator recalculates; empty workspace N/A |
| COV-009 | GET /coverage in empty workspace | 200; N/A and empty-state explanation |
| COV-010 | GET /coverage with four requirements, three covered | 75.0%, uncovered code visible and latest outcomes counted |
| COV-011 | Remove last link through HTTP; GET /coverage and /requirements | Both views show uncovered; coverage becomes 0.0% |

COV-001–005 exercise the domain calculation, COV-006–008 exercise SQLite input loading and COV-009–011 exercise rendered HTTP behaviour. They refine TC-009 and TC-010.

## Change impact cases

| ID | Input / action | Expected result |
|---|---|---|
| IMP-001 | Chain A → B → C, isolated D; select A and then C | Transitive dependents included; upstream prerequisites excluded |
| IMP-002 | Two-node cycle; select A | A and B once, finite traversal |
| IMP-003 | Diamond graph; reorder input and edges | Same shortest path through B rather than C |
| IMP-004 | Multiple roots, one reachable from another; repeat a root | Each root appears once with its own one-node path |
| IMP-005 | Direct and longer route to D | Direct route selected |
| IMP-006 | No selection, unknown selection, or invalid dependency endpoint | Error returned |
| IMP-007 | Select an isolated requirement | Only that requirement appears |
| IMP-008 | Read requirements and directed dependencies from SQLite | Correct propagation direction and path |
| IMP-009 | Remove a dependency; repeat snapshot | Result reflects the change; no derived data persisted |
| IMP-010 | GET /impact in empty workspace | 200; empty-state explanation |
| IMP-011 | POST /impact with one root and a chain | 200; expected count and explanatory path |
| IMP-012 | POST empty, malformed or stale selection | 422; readable error |
| IMP-013 | POST multiple roots in a cyclic graph | 200; deduplicated result and selected controls retained |

IMP-001–007 exercise the domain algorithm; IMP-008–009 exercise persistence; IMP-010–013 exercise the HTTP interface. These refine TC-011–013.

## Regression planning cases

| ID | Input / action | Expected result |
|---|---|---|
| REG-001 | Shared test linked to two affected requirements, duplicate links and unrelated test | One row, both affected codes, unrelated test excluded |
| REG-002 | Criticality 3 pass versus criticality 2 fail | Criticality 3 first |
| REG-003 | Equal criticalities and all four statuses; two failed tests | Fail in code order, blocked, not run, pass |
| REG-004 | Test also linked to an unaffected criticality 3 requirement | Only affected criticality used |
| REG-005 | No eligible tests; links to missing test IDs | Empty plan; all affected requirements listed as gaps |
| REG-006 | Reverse affected, test and link input order | Identical ranking and gap order |
| REG-007 | Load linked tests, requirements and dependency chain from SQLite | Transitive impact feeds ranking; shared test deduplicated |
| REG-008 | Update status and remove last link, repeat snapshot | New order and gap list reflect current data |
| REG-009 | GET /regression in empty workspace | 200; guidance to create requirements |
| REG-010 | POST selected root with linked tests, shared test and gap | Ranked tests, reasons, explanatory paths and gap visible |
| REG-011 | POST empty, malformed or stale selection | 422; readable feedback; no mutation |
| REG-012 | POST multiple roots through /impact, follow planner handoff | Selected roots retained; cycle-safe, deduplicated plan |

REG-001–006 exercise the ranking domain, REG-007–008 exercise persistence and REG-009–012 exercise HTTP. These refine TC-014–017. TC-018 is covered by the integration cases below.

## Integration and demonstration cases

| ID | Input / action | Expected result |
|---|---|---|
| INT-001 | Export ranked tests, gaps and affected entries | Ordered records, ranks, reasons and paths retained |
| INT-002 | Export text containing comma, quote, CRLF and Unicode | Fields quoted, embedded quotes doubled, UTF-8 retained |
| INT-003 | Export text starting with formula-like or control characters | Apostrophe prefix neutralises common spreadsheet formula triggers |
| INT-004 | Export a plan with no eligible tests and one gap | Header, gap and affected row retained |
| INT-005 | Seed empty workspace; analyse R01 | Expected fixture counts, 66.7% coverage, six ranked tests and two gaps |
| INT-006 | Edit seeded records, repeat seed and reopen database | No overwrites or duplicate records |
| INT-007 | Seed a workspace containing only a user-created test | No fixture inserted |
| INT-008 | Force an insertion failure during seeding | All fixture changes rolled back |
| INT-009 | Generate demo plan through HTTP and decode download | Rendered order, reasons, gaps and paths match export |
| INT-010 | Request initial planner or submit invalid selection | No download link |
| INT-011 | Change a test after generating a plan | Original download remains the original snapshot; regenerated plan changes |

INT-001–004 cover serialization; INT-005–008 cover transactional demo data; INT-009–011 cover integration through the rendered planner. They refine TC-018 and TC-019. Browser download compatibility remains subject to browser verification.

## Quality verification procedures

The [quality specification](../specifications/009-quality.md) defines the unchanged acceptance criteria. The HTTP benchmark and restart check use isolated databases. The browser suite uses separate seeded workspaces for each browser. Actual results are recorded independently. The [UI foundation cases](ui-foundation.md) supplement this catalogue without changing the existing acceptance targets.

## Relationship atlas

The [Atlas foundation cases](atlas-foundation.md) supplement the functional relationship and quality cases. The existing acceptance criteria remain unchanged.

The [interactive Atlas cases](interactive-atlas.md) (IA-001–008) supplement the Atlas foundation verification.

The [workspace presentation cases](workspace-redesign.md) (WR-001–007) supplement the existing UI and functional scenarios.

See [development release verification](release-verification.md) for supplementary cases RV-001–008.
