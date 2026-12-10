# Traceability matrix

| ID | Implementation / evidence | Verification | Status |
|---|---|---|---|
| FR-01 | `src/domain/requirement.rs`, `src/persistence/requirements.rs`, `src/web/requirements.rs` | TC-001–003, REQ-001–013 | CRUD tests passed; link cleanup implemented and covered by successful relationship CI (REL-005, REL-011) |
| FR-02 | `src/domain/test_case.rs`, `src/persistence/test_cases.rs`, `src/web/test_cases.rs` | TC-004, CASE-001–013 | Merged; Rust CI passed |
| FR-03 | `src/persistence/relationships.rs`, `src/web/relationships.rs` and both management views | TC-005–006, TC-008, REL-001–002, REL-005–008, REL-010–011 | Merged; Rust CI passed |
| FR-04 | `src/persistence/relationships.rs`, `src/web/relationships.rs`, `migrations/003_relationships.sql` | TC-007–008, REL-003–005, REL-007, REL-009–011 | Merged; Rust CI passed |
| FR-05 | `src/domain/coverage.rs`, `src/persistence/coverage.rs`, `src/web/coverage.rs`, `templates/coverage.html` | TC-009–010, COV-001–011 | Merged; Rust CI passed |
| FR-06 | `src/domain/impact.rs`, `src/persistence/impact.rs`, `src/web/impact.rs`, `templates/impact.html` | TC-011–013, IMP-001–013 | Merged; Rust CI passed |
| FR-07 | `src/domain/regression.rs`, `src/persistence/regression.rs`, `src/web/regression.rs`, `templates/regression.html`, `src/domain/export.rs` | TC-014–018, REG-001–012, INT-001–004, INT-009–011 | Merged; integrated Rust CI passed |
| FR-08 | `fixtures/payment_demo.sql`, `src/persistence/demo.rs`, `src/main.rs` | TC-019, INT-005–008 | Merged; integrated Rust CI passed |
| NFR-01 | Labelled forms | TC-020 | Core workflow timing outstanding |
| NFR-02 | `scripts/verify_quality.py` | TC-021 | Benchmark implemented; results outstanding |
| NFR-03 | Startup, migration and CRUD checks | TC-022–023, FND-008–009, REQ-004–008, CASE-004–009 | Rollback tests passed in CI; restart script execution outstanding |
| NFR-04 | Local binding and form validation | TC-024–025 | Hosted access and HTTPS outstanding |
| NFR-05 | Domain separation, CI, automated tests | TC-026–027 | Integrated Rust CI passed; quality baseline verification outstanding |
| NFR-06 | `Dockerfile`, `compose.yaml`, `scripts/verify_browsers.py` | TC-028–029 | Procedures implemented; execution outstanding |

See the [test catalogue](../testing/test-cases.md) and [development records](../development-log/) for concrete cases and recorded outcomes.

See [quality verification record](../testing/quality-verification.md) for acceptance evidence.
