# Traceability matrix

Updated: 15 December 2026

The following matrix links the original functional and non-functional
requirements to the implementation, existing verification cases and
the observed final acceptance results. The original acceptance
criteria remain unchanged.

| ID | Implementation | Verification cases | Final status | Final evidence |
|---|---|---|---|---|
| FR-01 | `src/domain/requirement.rs`, `src/persistence/requirements.rs`, `src/web/requirements.rs` | TC-001-003, REQ-001-013; FIN-AC-01, FIN-AC-04 | Pass - final CRUD, duplicate / invalid input and link cleanup checks passed. | [Rust tests](../testing/evidence/final-acceptance/rust-tests.txt), [browser checks](../testing/evidence/final-acceptance/browsers.json) |
| FR-02 | `src/domain/test_case.rs`, `src/persistence/test_cases.rs`, `src/web/test_cases.rs` | TC-004, CASE-001-013; FIN-AC-01, FIN-AC-04 | Pass - final CRUD, status validation and duplicate-code checks passed. | [Rust tests](../testing/evidence/final-acceptance/rust-tests.txt), [browser checks](../testing/evidence/final-acceptance/browsers.json) |
| FR-03 | `src/persistence/relationships.rs`, `src/web/relationships.rs` and both management views | TC-005-006, TC-008, REL-001-002, REL-005-008, REL-010-011; FIN-AC-01, FIN-AC-04 | Pass - association, unlinking, duplicate and deletion cleanup checks passed. | [Rust tests](../testing/evidence/final-acceptance/rust-tests.txt), [browser checks](../testing/evidence/final-acceptance/browsers.json) |
| FR-04 | `src/persistence/relationships.rs`, `src/web/relationships.rs`, `migrations/003_relationships.sql` | TC-007-008, REL-003-005, REL-007, REL-009-011; FIN-AC-01, FIN-AC-04 | Pass - directed relationships, removal, invalid edges and permitted cycles verified. | [Rust tests](../testing/evidence/final-acceptance/rust-tests.txt), [browser checks](../testing/evidence/final-acceptance/browsers.json) |
| FR-05 | `src/domain/coverage.rs`, `src/persistence/coverage.rs`, `src/web/coverage.rs`, `templates/coverage.html` | TC-009-010, COV-001-011; FIN-AC-01, FIN-AC-04 | Pass - structural coverage and empty workspace cases passed; browser fixture showed 66.7%. | [Rust tests](../testing/evidence/final-acceptance/rust-tests.txt), [browser checks](../testing/evidence/final-acceptance/browsers.json) |
| FR-06 | `src/domain/impact.rs`, `src/persistence/impact.rs`, `src/web/impact.rs`, `templates/impact.html` | TC-011-013, IMP-001-013; FIN-AC-01, FIN-AC-04 | Pass - transitive impact, paths and cycles verified; R01 affected five requirements in the browser scenario. | [Rust tests](../testing/evidence/final-acceptance/rust-tests.txt), [browser checks](../testing/evidence/final-acceptance/browsers.json) |
| FR-07 | `src/domain/regression.rs`, `src/persistence/regression.rs`, `src/web/regression.rs`, `templates/regression.html`, `src/domain/export.rs` | TC-014-018, REG-001-012, INT-001-004, INT-009-011; FIN-AC-01, FIN-AC-04 | Pass - six ranked tests in expected order, two coverage gaps and matching CSV confirmed. | [Rust tests](../testing/evidence/final-acceptance/rust-tests.txt), [browser checks](../testing/evidence/final-acceptance/browsers.json) |
| FR-08 | `fixtures/payment_demo.sql`, `src/persistence/demo.rs`, `src/main.rs` | TC-019, INT-005-008; FIN-AC-01, FIN-AC-04, FIN-AC-10 | Pass - demo initialization and fixture checks passed in Rust, browser and clean Docker verification. | [Rust tests](../testing/evidence/final-acceptance/rust-tests.txt), [browser checks](../testing/evidence/final-acceptance/browsers.json), [clean install](../testing/evidence/final-acceptance/clean-installation.md) |
| NFR-01 | Labelled forms and accessible controls; `scripts/verify_release_ui.py` | TC-020; FIN-AC-05 | Evaluated - 2/3 users within 120 s (58 s, 94 s, 141 s); 0 unnamed controls among 765 sampled across 14 routes. First-time and unaided participation conditions and consent still to confirm. | [usability](../testing/evidence/final-acceptance/usability.md), [UI audit](../testing/evidence/final-acceptance/release-ui.json) |
| NFR-02 | `scripts/verify_quality.py` | TC-021; FIN-AC-02 | Pass - p95 2.404 ms over 30 measured requests (target ≤ 2,000 ms). | [quality benchmark](../testing/evidence/final-acceptance/quality.json) |
| NFR-03 | Startup, migration and CRUD checks; `scripts/verify_quality.py`, `scripts/verify_hosted.py` | TC-022-023, FND-008-009, REQ-004-008, CASE-004-009; FIN-AC-01, FIN-AC-03, FIN-AC-07, FIN-AC-09 | Pass - invalid-write and transaction checks passed; 3/3 local restart comparisons and 3/3 hosted snapshot comparisons passed. | [local checks](../testing/evidence/final-acceptance/quality.json), [baseline](../testing/evidence/final-acceptance/hosted-before.json), [restart 1](../testing/evidence/final-acceptance/hosted-restart-1.json), [restart 2](../testing/evidence/final-acceptance/hosted-restart-2.json), [restart 3](../testing/evidence/final-acceptance/hosted-restart-3.json) |
| NFR-04 | `src/web/auth.rs`, `src/config.rs`, `src/main.rs`, `tests/auth_http.rs`, `scripts/verify_hosted.py` | TC-024-025; FIN-AC-06-08, FIN-AC-11 | Pass within tested scope - 136/136 hosted checks passed; HTTPS redirect and startup rejection verified; no leaks reported in 79 scanned commits. | [hosted security](../testing/evidence/final-acceptance/hosted-security.json), [disabled auth](../testing/evidence/final-acceptance/startup-disabled.txt), [missing config](../testing/evidence/final-acceptance/startup-missing.txt), [credential review](../testing/evidence/final-acceptance/credential-review.md) |
| NFR-05 | Domain separation, CI, automated tests; `src/domain/regression.rs` | TC-026-027; FIN-AC-01, FIN-AC-12 | Pass - 112 Rust tests passed, Clippy without warnings; ranking policy isolated from HTTP and persistence, both focused tests passed. | [Rust tests](../testing/evidence/final-acceptance/rust-tests.txt), [Clippy](../testing/evidence/final-acceptance/clippy.txt), [maintainability](../testing/evidence/final-acceptance/maintainability.md) |
| NFR-06 | `Dockerfile`, `compose.yaml`, `scripts/verify_browsers.py` | TC-028-029; FIN-AC-04, FIN-AC-10 | Pass - clean Docker Compose install; Chrome 159.0.8154.58 and Firefox 158.0 passed core scenarios. | [clean install](../testing/evidence/final-acceptance/clean-installation.md), [browser checks](../testing/evidence/final-acceptance/browsers.json) |

## Final acceptance and earlier evidence

The [final acceptance report](../testing/final-acceptance.md)
summarizes the results against the original requirements and
[final acceptance specification](../specifications/018-final-acceptance.md),
including limitations and outstanding confirmations. The evidence
files for this verification are retained under
[final-acceptance](../testing/evidence/final-acceptance/).

The earlier [verification report](../testing/verification-report.md)
and [quality verification record](../testing/quality-verification.md)
document the development baseline and are retained for historical
comparison. See the [test catalogue](../testing/test-cases.md) and
[development records](../development-log/) for concrete cases and
implementation outcomes.

## Supplementary presentation verification

The [UI foundation verification](../testing/ui-foundation.md)
supplements the existing acceptance cases.

The read-only Atlas extends the presentation of FR-03 and FR-04
and displays structural coverage from FR-05. The
[Atlas foundation verification](../testing/atlas-foundation.md)
(AT-001-008) supplements NFR-01 and NFR-06.

The [interactive Atlas cases](../testing/interactive-atlas.md)
(IA-001-008) supplement FR-01 through FR-06 and NFR-01/06.
The impact highlight uses the existing FR-06 algorithm.

The [workspace presentation cases](../testing/workspace-redesign.md)
(WR-001-007) supplement FR-01 through FR-07 and NFR-01/06.
Dashboard metrics reuse FR-05 calculations without redefining coverage.

The final browser and release UI checks repeat these supplementary
scenarios. The earlier supplementary Chromium startup issue remains
documented in the development evidence; the two browsers specified
by NFR-06 passed final verification.

No original functional or quality targets were changed by these
presentation improvements or the final verification.
