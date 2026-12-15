# Final acceptance verification

## Objective

Evaluate the implemented TestPilot application against the original
functional and non-functional requirements following the integration
of hosted deployment and access protection.

The objective is to establish reproducible evidence of the final
application behaviour and identify any remaining limitations before
preparing the final release.

## Scope

- Automated Rust verification.
- Performance and database persistence benchmarks.
- Google Chrome and Firefox compatibility.
- Independent usability evaluation and accessible-name inspection.
- Hosted authentication, origin validation and HTTPS.
- Hosted persistence across three consecutive container restarts.
- Clean container installation.
- Repository credential review.
- Consolidation of acceptance results and traceability.

## Acceptance criteria

| ID | Acceptance criterion |
|---|---|
| FIN-AC-01 | All configured Rust formatting, lint, test and compilation checks pass. |
| FIN-AC-02 | The impact analysis benchmark satisfies the original p95 threshold over 30 measured requests. |
| FIN-AC-03 | All stored records survive three consecutive local application restarts. |
| FIN-AC-04 | The core browser scenario passes in Google Chrome and Firefox, with actual versions recorded. |
| FIN-AC-05 | Accessible-name inspection is repeated and representative-user usability is evaluated against the original target. |
| FIN-AC-06 | Protected hosted routes reject unauthorized requests. |
| FIN-AC-07 | Authenticated requests with invalid or missing origins are rejected without changing workspace records. |
| FIN-AC-08 | Hosted access uses HTTPS and incomplete hosted authentication configuration is rejected. |
| FIN-AC-09 | All workspace records and relationships survive three consecutive hosted container restarts. |
| FIN-AC-10 | A clean repository checkout can be built and started using the supplied Docker Compose configuration. |
| FIN-AC-11 | Repository contents and available Git history are reviewed for active credentials. |
| FIN-AC-12 | The regression ranking policy remains isolated from HTTP and persistence concerns. |
| FIN-AC-13 | Observed results, deviations and outstanding acceptance activities are documented without changing the original quality targets. |

## Verification approach

Existing Rust tests, Selenium browser scenarios and quality verification
scripts are reused.

Hosted verification supplements the local tests by exercising the
deployed application through its public HTTPS endpoint.

Independent usability is evaluated separately from developer
verification.

The final acceptance record distinguishes successful checks, failed
checks and activities that could not be completed.

## Related requirements

FR-01 through FR-08.

NFR-01 through NFR-06.

## Out of scope

Additional business functionality, changes to the original acceptance
targets and preparation of the final academic submission archive.