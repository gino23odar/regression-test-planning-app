# Development release verification cases

| ID | Procedure | Expected result |
|---|---|---|
| RV-001 | Run configured Rust checks and complete browser scenario | All executed checks pass; browser versions and outcomes recorded |
| RV-002 | Run `scripts/verify_release_ui.py` with the synthetic benchmark database | 300 nodes and 500 edges; fit and zoom controls usable; three load-to-ready durations recorded |
| RV-003 | Add one requirement to the synthetic fixture | 301 records and 500 relationships remain available in the textual fallback; interactive canvas hidden |
| RV-004 | Inspect visible form controls using WebDriver accessible names | Every sampled control has a nonempty accessible name |
| RV-005 | Review keyboard navigation, inspector dismissal, focus, contrast and reduced motion | Controls remain usable and focus is visible; motion preference respected |
| RV-006 | Repeat `scripts/verify_quality.py` | p95 at most 2 s; 3/3 restart comparisons pass |
| RV-007 | Build and seed an isolated clean checkout with Docker Compose; recreate container | Application starts and seeded counts remain unchanged |
| RV-008 | Review tracked files and history for credentials | No active credentials identified; any limitations recorded |

RV-002–004 are exercised by the supplementary Selenium script. The accessible-name sample covers visible controls on initial GET views and does not prove complete accessibility or independent usability. RV-005 and RV-008 require additional review. Record results separately from expected outcomes. The original NFR acceptance criteria remain unchanged.
