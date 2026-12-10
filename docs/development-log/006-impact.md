# Change impact analysis

The impact engine reverses stored dependency pairs into propagation edges and uses multi-source breadth-first traversal. Each selected requirement starts in the queue and remains marked as changed. The visited set prevents repeated processing; a predecessor per discovered node allows reconstruction of a shortest path. Code ordering makes the explanation reproducible when several paths have the same length.

The persistence adapter reads requirements and dependencies in one transaction using the existing repositories. The browser submits selected requirement IDs through uniquely named checkboxes. The web layer rejects empty or invalid selections and renders changed and dependent records separately within the same report. No migration or new dependency is required.

Seven domain tests, two persistence tests and four HTTP tests cover reachability, direction, cycles, multiple roots, shortest paths, invalid selections and changing dependencies. The coverage baseline was merged on 9 December 2026 with successful Rust CI. The impact increment was merged on 9 December 2026 (Lima time), following [successful Rust CI](https://github.com/gino23odar/regression-test-planning-app/actions/runs/48396777663).

The result depends on the declared relationships and is advisory. Ranking linked tests and integrated verification were outside this increment.
