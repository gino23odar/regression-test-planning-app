# Atlas foundation verification

| ID | Procedure | Expected result |
|---|---|---|
| AT-001 | Request `/atlas`, its assets and `/api/atlas` in an empty workspace | Page and assets return 200; graph is empty JSON; POST is rejected |
| AT-002 | Create requirements and a test with the same ID and code across types; link a shared test; create reciprocal dependencies and an isolated requirement | All records and edges are represented once, with typed keys and prerequisite-to-dependent direction |
| AT-003 | Remove a test link and request a new snapshot | Edge count and structural coverage reflect current records |
| AT-004 | Open the seeded Atlas in the browser | 13 nodes, 13 edges, four dependency arrows, nine undirected associations, two uncovered requirements |
| AT-005 | Hover or focus a node; use fit, zoom, pan, drag and reset | Full title appears; short code remains on canvas; transforms change and reset works |
| AT-006 | Open text view and follow a record link | All 13 records and 13 relationships listed; record edit route works |
| AT-007 | Open an empty workspace, simulate API failure, and test a graph above 300 nodes or 3,000 edges | Appropriate message; no silent truncation; complete text view above the limit |
| AT-008 | Inspect at 390 px, with keyboard focus and reduced motion; repeat original Selenium scenario | Controls and text view usable; original behaviour unchanged |

AT-001–003 are covered by `tests/atlas_http.rs`. AT-004–006 are partly exercised by `scripts/verify_browsers.py`; pointer drag and pan, error/limit behaviour and responsive checks also require manual inspection. Expected results are not observed outcomes.

Use separate browser result filenames for this increment. Earlier baseline evidence remains historical.
