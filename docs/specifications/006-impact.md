# Change impact analysis

## Objective

FR-06 identifies selected changed requirements and all requirements that directly or transitively depend on them. The result is a decision aid based on declared dependencies, not proof that a defect exists.

## Behaviour

- Select one or more existing requirements. An empty selection or an ID that no longer exists is rejected with a readable message.
- A stored dependency A depends on B is traversed from B to A. Changing A alone does not imply that B is affected.
- Each selected requirement appears once, with a path containing only itself. Every reachable dependent appears once with a shortest explanatory path from a selected requirement. Paths are shown in change propagation direction.
- Breadth-first traversal starts from all selected requirements simultaneously. Roots and neighbours are visited in ascending requirement-code order; ties between equal-length paths are resolved by first discovery. Output is sorted by code.
- Cycles terminate and disconnected requirements are excluded unless selected. The report is recalculated from a consistent read snapshot and does not change the database.

## Acceptance criteria

| ID | Scenario | Expected result |
|---|---|---|
| IMP-AC-01 | B depends on A; C depends on B; D isolated; select A | A, B, C; path A → B → C; D excluded |
| IMP-AC-02 | Select C in the same graph | C only |
| IMP-AC-03 | A and B depend on one another | A and B exactly once; traversal terminates |
| IMP-AC-04 | Two equally short paths to D | One reproducible shortest path |
| IMP-AC-05 | Select multiple roots, including one reachable from another | All roots have a one-node path; each affected record appears once |
| IMP-AC-06 | Submit no selection or a nonexistent ID | HTTP 422 and readable feedback; no mutation |
| IMP-AC-07 | Empty workspace or removed dependency | Empty-state guidance or updated result on next analysis |

The result includes each affected requirement's code, title, criticality, classification and explanatory path. Test ranking is outside this feature's scope.
