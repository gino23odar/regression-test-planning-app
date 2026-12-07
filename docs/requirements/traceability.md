# Traceability matrix

PR 01 passed nine local tests and was merged on 7 December 2026. PR 02 introduces requirement CRUD and schema migration; feature verification is recorded separately.

| ID | Planned PR | Planned verification | Status |
|---|---|---|---|
| FR-01 | 02, 04 | TC-001–003, REQ-001–013; TC-008 in PR 04 | CRUD implemented; link cleanup planned; verification pending |
| FR-02 | 03 | TC-004; CRUD/status | Planned |
| FR-03 | 04 | TC-005–006, TC-008 | Planned |
| FR-04 | 04 | TC-007–008; cycles | Planned |
| FR-05 | 05 | TC-009–010 | Planned |
| FR-06 | 06 | TC-011–013 | Planned |
| FR-07 | 07–08 | TC-014–018 | Planned |
| FR-08 | 02–08 | TC-019 | Payment test fixtures available; full workspace seed planned |
| NFR-01 | 08–09 | TC-020 | Planned |
| NFR-02 | 09 | TC-021 | Planned |
| NFR-03 | 02–09 | TC-022–023; FND-008–009 startup checks | Foundation locally verified; remaining quality checks pending |
| NFR-04 | 09 / Phase 3 | TC-024–025 | Planned; local development only |
| NFR-05 | All PRs | TC-026–027; FND-001–009; CI | Foundation locally verified; remaining quality checks pending |
| NFR-06 | 09 | TC-028–029 | Planned |

Foundation criteria and verification status are recorded in the [specification](../specifications/001-foundation.md) and [development record](../development-log/001-foundation.md).
