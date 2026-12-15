# Non-functional requirements

Development revision of 6 December 2026. The original performance target remains unchanged. Technical solutions are documented separately in [technology selection](../architecture/technology-selection.md).

| ID | Quality | Measurable acceptance criteria | Verification |
|---|---|---|---|
| NFR-01 | Usability | At least one first-time representative user completes selection of changed requirements, plan review and export within 120 seconds without external instructions or configuration beyond demo access. All form controls have accessible names. | Timed walkthrough with consent; label inspection; browser checks. Observed sample size and completion time. |
| NFR-02 | Performance | p95 end-to-end impact analysis response time ≤ 2 s over 30 measured runs with 100 requirements, 300 dependency edges and 200 tests on a documented host. | Repeatable benchmark; report hardware, software, raw timings, selection and percentile method. |
| NFR-03 | Reliability | All specified invalid writes are rejected without changing existing records; multi-record operations either complete entirely or leave data unchanged; all stored records survive three consecutive application restarts. | Negative tests, transaction checks and record comparison across restarts. Include container restarts when available. |
| NFR-04 | Security | All protected hosted routes reject unauthorised requests; hosted traffic uses HTTPS (HTTP redirects or is unavailable); invalid inputs are rejected; no active credentials present in repository. | Route-access tests, HTTPS checks, negative tests and secret review. See the final acceptance report for observed hosted verification. |
| NFR-05 | Maintainability | All specified automated regression tests pass; static analysis reports zero warnings with configured rules; a change to test ranking order can be made without changing HTTP or persistence code. | Test/CI results and component dependency review; exercise or inspect a ranking-rule change. |
| NFR-06 | Portability | A clean clone can be built and started in a documented compatible container environment with the provided instructions; all core browser scenarios pass in current Google Chrome and Firefox. | Clean installation test and cross-browser acceptance results; record actual versions. |

Verification status is tracked in the [traceability matrix](traceability.md).
