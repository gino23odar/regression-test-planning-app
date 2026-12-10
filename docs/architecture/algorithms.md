# Analysis design

## Requirements coverage

Let R be the set of stored requirements and L the set of requirement IDs appearing in test associations. Covered requirements are R intersected with L. Coverage is 100 × |R ∩ L| / |R|; the result is undefined for an empty R. Gaps are R minus L. Dependencies do not imply test coverage, and the latest execution outcome does not affect whether a requirement is covered.

For example, four requirements with links for R1, R2 and R3 have 75% coverage even when R1 has two tests. R4 is the uncovered requirement. A failing linked test still contributes to structural coverage.

`src/persistence/coverage.rs` reads requirements, tests and distinct linked requirement IDs in one read transaction. `src/domain/coverage.rs` builds a hash set, partitions requirements and counts the four latest test outcomes. Its expected running time is O(R + T + L) and auxiliary space is O(R + L), where R, T and L are the numbers of requirements, tests and linked IDs; database query costs are excluded. Inputs are ordered by the existing repository queries. `src/web/coverage.rs` renders the result to one decimal place or N/A. Results are recomputed rather than stored, so removals and updates are reflected without maintaining derived data.

## Change impact

Each stored pair (dependent, prerequisite) becomes an adjacency edge from prerequisite to dependent. Multi-source breadth-first search starts with every selected requirement marked visited and queued. A newly discovered node records its predecessor and enters the queue once. Consequently cycles terminate and a selected requirement always keeps its own one-node path. Following predecessor links backwards and reversing them yields one shortest path from a changed requirement.

Roots, neighbours and output are ordered by requirement code (numeric key breaks a tie), so equal-length paths are reproducible. For a diamond A → B, A → C, B → D and C → D, selecting A gives the path A → B → D. The paths represent potential propagation, not proof of a defect. Disconnected requirements remain excluded unless selected.

The BFS traversal itself takes O(V + E) time and O(V + E) space for V requirements and E dependency edges. Sorting adds O(V log V + Σ d(v) log d(v)), where d(v) is the number of outgoing impact edges. Materialising explanatory paths adds O(P) time and space in total path elements; P can be quadratic for a long chain. These costs exclude SQL queries and HTML rendering. The snapshot is loaded by `src/persistence/impact.rs`, the independent algorithm is in `src/domain/impact.rs`, and `src/web/impact.rs` validates the selection and renders the report. No analysis result is persisted.

## Regression planning

The affected set comes from the existing change impact algorithm. For each test t, let A(t) be the affected requirements linked to t. A test is eligible exactly when A(t) is nonempty. Its criticality is the maximum criticality in A(t). The sort key is (-maximum criticality, status priority, test code), with status priorities fail = 0, blocked = 1, not run = 2 and pass = 3. The numeric key is a final defensive tie-break. A test associated with an unaffected requirement does not inherit that requirement's criticality. Affected requirements with no eligible test association form the gap list.

`src/domain/regression.rs` groups links by test ID and deduplicates affected IDs with hash sets. The associated codes are sorted, and eligible tests are sorted by the ranking key. The gap list is ordered by code. For A affected requirements, T tests, L associations, K eligible tests and M gaps, grouping and scanning take expected O(A + T + L) time. Sorting adds O(K log K + M log M + Σ a(t) log a(t)), where a(t) is the number of affected requirements linked to an eligible test. Auxiliary space is O(A + T + L) excluding the existing impact report and cloned output values. The preceding impact traversal, database queries and rendering are separate costs.

`src/persistence/regression.rs` uses the same graph loader as the impact adapter within a transaction that also reads test cases and associations. `src/web/regression.rs` reuses selection validation and invokes both domain functions. No derived results are stored. Ranking uses declared associations and the latest recorded outcomes; it does not predict defects, execute tests or guarantee completeness.

## Export

`src/domain/export.rs` serialises the ranked tests in their existing order, then gaps and affected requirements in their existing order. It reuses the displayed reason, affected codes, classification and path. Every row has the same ten columns; CRLF separates rows, embedded quotes are doubled and all fields are quoted. Formula-like prefixes and leading tab/CR/LF are prefixed with an apostrophe for safer spreadsheet interpretation. Such text is intentionally transformed; the file is not a raw byte-for-byte copy of untrusted text.

The web layer embeds a percent-encoded UTF-8 data URL in a download link using a fixed filename. It is created from the same result as the HTML, so subsequent database edits do not change the snapshot. No extra export query, server-side session or stored plan is required. The cost is linear in the serialized output size and the page includes an encoded copy of the CSV. This trade-off is suitable for the bounded small-team workspace; browser download compatibility and large-output limits remain verification concerns.
