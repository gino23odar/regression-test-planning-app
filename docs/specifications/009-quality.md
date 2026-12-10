# Quality verification

The development baseline implements the eight functional requirements. Quality verification retains the measurable criteria in the non-functional requirements document. Test environments are isolated from the normal workspace.

| Case | Method | Acceptance |
|---|---|---|
| TC-020 | First-time representative participant, labelled controls, timed selection/review/export | At most 120 seconds without assistance |
| TC-021 | Release executable, 100 requirements, 300 directed dependency edges, 200 tests, 30 measured HTTP POST requests after one warm-up | All requests return the expected 100 affected requirements; nearest-rank p95 (29th observation) at most 2 seconds |
| TC-022 | Seed isolated workspace; start and stop the application three times; compare every business row after each restart | Identical rows and valid foreign keys |
| TC-023 | Existing negative and rollback tests | Invalid writes leave data unchanged; fixture insertion is atomic |
| TC-024–025 | Review local validation, repository credentials and hosted access/HTTPS | Hosted verification remains outstanding until deployment |
| TC-026–027 | Rust CI, Clippy and inspect domain ranking rule | All tests pass; zero warnings; no HTTP or persistence changes required for a ranking rule change |
| TC-028–029 | Clean container build and Chrome/Firefox core scenarios | Container usable with persistent data; both browsers pass |

Observed results, host details and browser versions are recorded separately from expected behaviour. A developer walkthrough is not independent usability evidence.
