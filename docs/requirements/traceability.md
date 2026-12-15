# Traceability matrix

| ID | Implementation / evidence | Verification | Status |
|---|---|---|---|
| FR-01 | `src/domain/requirement.rs`, `src/persistence/requirements.rs`, `src/web/requirements.rs` | TC-001-003, REQ-001-013 | CRUD tests passed; link cleanup implemented and covered by successful relationship CI (REL-005, REL-011) |
| FR-02 | `src/domain/test_case.rs`, `src/persistence/test_cases.rs`, `src/web/test_cases.rs` | TC-004, CASE-001-013 | Merged; Rust CI passed |
| FR-03 | `src/persistence/relationships.rs`, `src/web/relationships.rs` and both management views | TC-005-006, TC-008, REL-001-002, REL-005-008, REL-010-011 | Merged; Rust CI passed |
| FR-04 | `src/persistence/relationships.rs`, `src/web/relationships.rs`, `migrations/003_relationships.sql` | TC-007-008, REL-003-005, REL-007, REL-009-011 | Merged; Rust CI passed |
| FR-05 | `src/domain/coverage.rs`, `src/persistence/coverage.rs`, `src/web/coverage.rs`, `templates/coverage.html` | TC-009-010, COV-001-011 | Merged; Rust CI passed |
| FR-06 | `src/domain/impact.rs`, `src/persistence/impact.rs`, `src/web/impact.rs`, `templates/impact.html` | TC-011-013, IMP-001-013 | Merged; Rust CI passed |
| FR-07 | `src/domain/regression.rs`, `src/persistence/regression.rs`, `src/web/regression.rs`, `templates/regression.html`, `src/domain/export.rs` | TC-014-018, REG-001-012, INT-001-004, INT-009-011 | Merged; integrated Rust CI passed |
| FR-08 | `fixtures/payment_demo.sql`, `src/persistence/demo.rs`, `src/main.rs` | TC-019, INT-005-008 | Merged; integrated Rust CI passed |
| NFR-01 | Labelled forms and accessible controls | TC-020 | Accessible-name inspection passed in the recorded Firefox sample; independent representative-user walkthrough pending |
| NFR-02 | `scripts/verify_quality.py` | TC-021 | Development benchmark passed: p95 2.979 ms over 30 measured requests |
| NFR-03 | Startup, migration and CRUD checks; `scripts/verify_quality.py` | TC-022-023, FND-008-009, REQ-004-008, CASE-004-009 | Negative and rollback tests passed; all three application restart checks passed |
| NFR-04 | Local binding and form validation | TC-024-025 | 	Input validation verified through automated tests; hosted access protection, HTTPS and credential review pending |
| NFR-05 | Domain separation, CI, automated tests; `src/domain/regression.rs` | TC-026-027 | Automated tests and static analysis passed; ranking policy isolated from HTTP and persistence layers |
| NFR-06 | `Dockerfile`, `compose.yaml`, `scripts/verify_browsers.py` | TC-028-029 | Google Chrome 159.0.8154.58 and Firefox 158.0 core browser scenarios passed; supplementary Chromium startup failure recorded; local container verification documented |

The consolidated [verification report](../testing/verification-report.md)
provides an overview of the testing levels, representative implemented
tests, observed development release results and outstanding acceptance
activities.

See the [test catalogue](../testing/test-cases.md) and
[development records](../development-log/) for concrete test
cases and implementation outcomes.

Observed quality verification results, execution environments
and outstanding acceptance activities are documented in the
[quality verification record](../testing/quality-verification.md).

Raw performance, persistence and browser verification evidence
is retained in the [evidence directory](../testing/evidence/).

These results describe the core development baseline. The [UI foundation verification](../testing/ui-foundation.md) supplements the existing acceptance cases. Applicable browser and quality checks are repeated for the updated release; historical evidence is retained.

The read-only Atlas extends the presentation of FR-03 and FR-04 and displays structural coverage from FR-05. See [Atlas foundation verification](../testing/atlas-foundation.md) (AT-001-008). These checks supplement NFR-01 and NFR-06 without replacing their acceptance criteria.

The [interactive Atlas cases](../testing/interactive-atlas.md) (IA-001-008) supplement FR-01-06 and NFR-01/06. The impact highlight uses the existing FR-06 algorithm. No original acceptance criteria are changed.

The [workspace presentation cases](../testing/workspace-redesign.md) (WR-001-007) supplement FR-01-07 and NFR-01/06. Dashboard metrics reuse FR-05 calculations and do not redefine coverage. Historical results do not replace final release verification.
