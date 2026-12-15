# Verification report

## Overview

The purpose of verification is to determine whether TestPilot
implements the specified functional behaviour and satisfies the
defined quality requirements.

Verification is divided into unit, integration, system and acceptance
testing. Static analysis and automated builds supplement these
activities.

This report summarises the observed development release results for
v0.6.0 and is retained as historical development evidence. See the
[final acceptance report](final-acceptance.md) for the subsequent
hosted and final verification results.

## 1. Unit testing

Unit tests exercise isolated domain behaviour without requiring
a running server or persistent database.

### Representative cases

| Function | Test scenario | Expected result |
|---|---|---|
| rejects_invalid_criticality | Requirement criticality falls outside the accepted range. | Validation rejects the invalid value. |
| repeated_links_count_only_once | A requirement is associated with multiple test links. | The requirement contributes to coverage only once. |
| cycles_terminate_without_duplicates | Two requirements form a circular dependency. | Both affected requirements are returned once and traversal terminates. |
| equal_criticality_orders_all_statuses_then_code | Tests have equal affected criticality but different outcomes and codes. | Failed tests appear first, followed by blocked, not run and passed tests; codes break ties. |
| quotes_commas_quotes_newlines_and_unicode | CSV fields contain special characters. | The fields are serialized correctly. |

The corresponding tests are located in:

- src/domain/requirement.rs
- src/domain/coverage.rs
- src/domain/impact.rs
- src/domain/regression.rs
- src/domain/export.rs

### Example: circular dependencies

The following implemented test verifies that a circular dependency
does not cause infinite traversal or duplicate results.

```rust
#[test]
fn cycles_terminate_without_duplicates() {
    let report = analyze(
        &requirements(),
        &[edge(1, 2), edge(2, 1)],
        &[1],
    )
    .unwrap();

    assert_eq!(ids(&report), vec![1, 2]);
    assert_eq!(report[1].path_text(), "A → B");
}
```

The test selects requirement A in a graph containing dependencies
in both directions between A and B.

The assertions verify the affected requirement identifiers and
the explanatory path.

Execution:

```sh
cargo test --locked --lib
```

Observed development release result: automated Rust tests passed,
as recorded in the development release verification record.

## 2. Integration testing

Integration tests verify behaviour involving multiple application
components.

Temporary SQLite databases provide isolated test environments.
HTTP requests are executed against the application router and the
resulting responses and database state are inspected.

### Representative cases

| Implemented test | Scenario | Expected result |
|---|---|---|
| rejects_duplicate_and_orphan_test_links | Insert invalid relationship records. | Invalid associations are rejected. |
| deleting_requirement_cascades_only_its_relationships | Delete a requirement connected to tests and dependencies. | Its relationships are removed while unrelated records remain unchanged. |
| upgrades_version_two_and_preserves_relationships_on_restart | Upgrade an older database and restart. | Existing records survive and the schema is upgraded. |
| renders_ranked_tests_paths_and_gaps | Submit a change selection through the regression HTTP endpoint. | The response contains the expected ranked tests, affected requirements, paths and coverage gaps. |
| rejects_empty_malformed_and_stale_selection | Submit invalid or outdated requirement selections. | The requests are rejected without modifying the stored requirements. |

These cases are implemented in tests/relationships.rs and
tests/regression_http.rs.

### Example: regression planner integration

The regression HTTP test creates four requirements and three
test cases.

Requirement A has dependent requirements B and C. Requirement D
is unrelated to the selected change.

The test submits A as the changed requirement and verifies:

- Three affected requirements.
- Two ranked test cases.
- One affected coverage gap.
- An explanatory path from A through B to C.
- Correct ordering according to affected business criticality.
- Exclusion of the unrelated test case.
- Deduplication of the shared test case.

Execution:

```sh
cargo test --locked --tests
```

Observed development release result: automated integration tests
passed, as recorded in the release verification record.

## 3. System testing

Selenium WebDriver exercises TestPilot through its rendered browser
interface.

The demonstration fixture represents a fictional payment workflow
and contains six requirements and seven test cases.

### Representative system scenario

| Step | Action | Expected result |
|---|---|---|
| 1 | Open the seeded workspace. | Six requirements and seven test cases are available. |
| 2 | Create and edit temporary requirement and test records. | Valid changes are stored and displayed. |
| 3 | Create test associations and requirement dependencies. | The relationships appear in the workspace. |
| 4 | Inspect coverage and the Atlas. | The displayed relationships and coverage reflect the records. |
| 5 | Select R01 for change impact analysis. | Five affected requirements are identified. |
| 6 | Generate the regression plan. | Six tests are ranked and two affected coverage gaps are identified. |
| 7 | Download the CSV. | The exported data corresponds to the displayed regression plan. |

Expected regression order:

T01, T03, T02, T07, T04, T05.

Observed development release results:

| Browser | Version | Result |
|---|---|---|
| Google Chrome | 159.0.8154.58 | Passed |
| Firefox | 158.0 | Passed |
| Chromium | Recorded supplementary attempt | Browser startup failed |

The recorded Chrome and Firefox results contain the expected
regression ordering and successful workspace and Atlas checks.

The Chromium startup failure prevented completion of that attempt.
It is not treated as a successful browser verification.

Execution:

```sh
python scripts/verify_browsers.py --browsers chrome firefox
```

The browser script requires an appropriate Python environment,
Selenium and compatible browser installations.

## 4. Quality and acceptance testing

### Performance

The HTTP impact analysis benchmark used a synthetic workspace
containing:

- 100 requirements.
- 300 requirement dependencies.
- 200 test cases.
- 200 requirement-to-test associations.

The acceptance threshold is a 95th-percentile response time
of no more than two seconds over 30 measured requests.

| Measurement | Observed result |
|---|---|
| Measured requests | 30 |
| p95 response time | 2.979 ms |
| Acceptance threshold | 2,000 ms |
| Result | Passed |

The benchmark host uses an AMD Ryzen 9 5900HX processor,
Linux x86-64 and Rust 1.100.1.

### Reliability

The application restart verification compared stored records
across three consecutive application restarts.

All three restart comparisons passed.

Negative and rollback behaviour is additionally covered by the
automated integration tests.

### Atlas and accessible names

Supplementary interface verification was performed in Firefox.

| Measurement | Observed result |
|---|---|
| Interactive graph size | 300 nodes and 500 relationships |
| Mean load-to-ready duration | 497.94 ms |
| Measurement runs | 3 |
| Textual fallback at 301 nodes | Passed |
| Inspected control instances | 765 |
| Unnamed inspected controls | 0 |

These measurements supplement the original acceptance criteria.
The Atlas duration does not establish a new performance requirement.

Accessible-name inspection does not establish full accessibility
compliance or independent usability acceptance.

### Acceptance status

| Requirement | Development release status |
|---|---|
| NFR-01 Usability | Accessible-name sample passed. Independent representative-user walkthrough remains open. |
| NFR-02 Performance | HTTP benchmark passed. |
| NFR-03 Reliability | Negative and rollback tests passed; 3/3 application restart checks passed. |
| NFR-04 Security | Local input validation verified. Hosted access protection, HTTPS and credential review remain open. |
| NFR-05 Maintainability | Rust tests and static analysis passed. Regression ranking is isolated in the domain layer. |
| NFR-06 Portability | Core Google Chrome and Firefox scenarios passed. Local container verification is recorded in the development log. |

Quality verification execution:

```sh
cargo build --locked --release

python scripts/verify_quality.py
python scripts/verify_release_ui.py --browsers firefox
```

## 5. Continuous integration

The following commands provide repeatable checks of the Rust
application:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
```

Successful development release results are recorded in the
development log. These historical results do not replace
verification of the final release.

## 6. Supporting evidence

The detailed case catalogue and raw results are retained to
support the observations summarised in this report.

- [Test catalogue](test-cases.md)
- [Development release verification record](../development-log/015-release-verification.md)
- [Raw v0.6.0 verification evidence](evidence/v0.6.0/)
- [Requirements traceability matrix](../requirements/traceability.md)

The benchmark and supplementary interface evidence record commit
0189f250aa805c2d6a7fdc5fc31b57c95b1b6d60.

Usability, hosted security and final deployment acceptance were
outstanding at this development baseline. The subsequent results are
retained separately below.

## Final acceptance verification

Following the integration of hosted deployment and access protection,
the application was evaluated against the original functional and
non-functional requirements.

The development release results above are retained as historical
evidence.

The [final acceptance report](final-acceptance.md) consolidates the
subsequent verification procedures and observed results.
