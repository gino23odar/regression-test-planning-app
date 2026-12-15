# Maintainability verification

Date: 15 December 2026  
Requirement: NFR-05 (TC-026, TC-027)  
Acceptance criterion: FIN-AC-12

## Ranking policy inspection

I reviewed the regression planning code to check whether a change to
the ranking order would require changes outside the domain layer.

| Module | Responsibility |
|---|---|
| `src/domain/regression.rs` | Builds the regression plan, assigns status priority and sorts tests by maximum affected criticality, latest outcome and test code. |
| `src/web/regression.rs` | Loads the planning inputs, parses the selected requirements, invokes impact analysis and ranking, and renders the resulting plan. |
| `src/persistence/regression.rs` | Loads the graph, test cases and associations in a database transaction. It does not determine ranking order. |

The `rank` function operates on domain types and in-memory collections.
The outcome ordering is defined in `status_priority` and the ordering
criteria are applied by the comparator in the same module. The web
handler consumes the returned plan; the persistence module only supplies
its inputs.

A change to the ranking policy can therefore be implemented and tested
in the domain module without changing HTTP routes, database queries
or the database schema. The related expectations in the regression
tests would need to be updated to reflect any intentional policy change.

## Focused tests

I ran the existing domain tests independently to check the two main
ordering rules.

```bash
cargo test --locked --lib \
    domain::regression::tests::equal_criticality_orders_all_statuses_then_code

cargo test --locked --lib \
    domain::regression::tests::criticality_takes_precedence_over_status
```

| Test | Expected behavior | Observed result |
|---|---|---|
| `equal_criticality_orders_all_statuses_then_code` | For equal criticality, order Fail, Blocked, Not Run and Pass; use test code for equal outcomes. | 1 passed, 0 failed |
| `criticality_takes_precedence_over_status` | A higher-criticality passing test ranks above a lower-criticality failing test. | 1 passed, 0 failed |

Both commands completed successfully.

The broader automated regression and static analysis results are retained
in [rust-tests.txt](rust-tests.txt) and [clippy.txt](clippy.txt).

## Conclusion

FIN-AC-12 passed. The source inspection and targeted tests confirm that
the current ranking policy is isolated from HTTP and persistence
concerns. This verification used inspection and existing tests rather
than making an artificial change to the ranking policy. No application
behavior or acceptance criterion was changed.
