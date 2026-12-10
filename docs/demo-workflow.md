# Demonstration workflow

The fictional payment fixture is stored in [payment_demo.sql](../fixtures/payment_demo.sql). No real transactions, customer records or payment details are used. The fixture is intended to demonstrate traceability, not implement a payment system.

## Workspace composition

| Code | Requirement | Criticality | Linked tests |
|---|---|---:|---|
| R01 | Authorise payment | 3 | T01, T02, T03 |
| R02 | Confirm checkout | 2 | T03, T04, T07 |
| R03 | Generate receipt | 2 | T05, T07 |
| R04 | Refund eligibility | 3 | None |
| R05 | Transaction report | 1 | T06 |
| R06 | Notify customer | 1 | None |

R02 depends on R01; R03 depends on R02; R04 depends on R01; R06 depends on R02. R05 has no dependency in this example. The coverage expectation is four covered requirements out of six (66.7%); latest outcomes are two fail, one blocked, one not run and three pass.

## Expected analysis

Selecting R01 yields R01, R02, R03, R04 and R06. R05 is excluded. The path to R03 is R01 → R02 → R03, and R06 is reached via R02. Two affected requirements lack tests (R04 and R06).

| Rank | Test | Criticality | Outcome | Affected codes |
|---:|---|---:|---|---|
| 1 | T01 | 3 | fail | R01 |
| 2 | T03 | 3 | blocked | R01, R02 |
| 3 | T02 | 3 | pass | R01 |
| 4 | T07 | 2 | fail | R02, R03 |
| 5 | T04 | 2 | not run | R02 |
| 6 | T05 | 2 | pass | R03 |

T06 is unrelated to the affected set and does not appear. The CSV contains these six test rows, two gap rows and five affected rows after its header. It preserves the displayed order, reasons and paths. These values are fixture expectations, not observed browser results.
