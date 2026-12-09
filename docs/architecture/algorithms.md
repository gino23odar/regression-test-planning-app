# Analysis design

## Requirements coverage

Let R be the set of stored requirements and L the set of requirement IDs appearing in test associations. Covered requirements are R intersected with L. Coverage is 100 × |R ∩ L| / |R|; the result is undefined for an empty R. Gaps are R minus L. Dependencies do not imply test coverage, and the latest execution outcome does not affect whether a requirement is covered.

For example, four requirements with links for R1, R2 and R3 have 75% coverage even when R1 has two tests. R4 is the uncovered requirement. A failing linked test still contributes to structural coverage.

`src/persistence/coverage.rs` reads requirements, tests and distinct linked requirement IDs in one read transaction. `src/domain/coverage.rs` builds a hash set, partitions requirements and counts the four latest test outcomes. Its expected running time is O(R + T + L) and auxiliary space is O(R + L), where R, T and L are the numbers of requirements, tests and linked IDs; database query costs are excluded. Inputs are ordered by the existing repository queries. `src/web/coverage.rs` renders the result to one decimal place or N/A. Results are recomputed rather than stored, so removals and updates are reflected without maintaining derived data.
