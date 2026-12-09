# Coverage analysis

Coverage is calculated from distinct requirement IDs linked to tests rather than counting association rows. The calculation remains independent of storage and HTTP. Test outcomes are summarised separately because a failed or unexecuted test still provides structural traceability.

A read transaction collects all inputs from the current workspace. No migration or additional dependency is required. The coverage page shows the percentage, totals and uncovered requirements; the requirements list now indicates coverage beside the existing test links. The landing page links to the new view. Empty workspaces display N/A instead of a misleading percentage.

The test catalogue covers empty data, duplicate links, complete and partial coverage, status distribution and recalculation following removal. Five domain tests, three persistence tests and three HTTP tests implement these cases. The coverage increment was merged on 9 December 2026 ([PR #15](https://github.com/gino23odar/regression-test-planning-app/pull/15)); its [Rust CI workflow](https://github.com/gino23odar/regression-test-planning-app/actions/runs/48346194091) completed successfully. Local execution details were not recorded separately. The relationship baseline was merged on 8 December after successful CI.

Coverage depends on the accuracy of declared links; it does not establish that a requirement works or that a release is safe.
