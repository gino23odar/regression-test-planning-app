# Risk register

Development risk register based on conception v0.3.

| Risk | Likelihood | Impact | Mitigation | Evidence/status |
|---|---|---|---|---|
| Scope or schedule overrun | Medium | High | One workspace; prioritise core workflow; revise dated plan; reserve feedback time | Open; tight deadline |
| Incomplete dependency mapping | Medium | High | Explain dependency and test-link assumptions; show coverage gaps | Mitigated by relationship management, coverage gaps and documented limitations; data completeness remains the user's responsibility. |
| Incorrect impact/ranking | Medium | High | Hand-calculated fixtures, cycles, branches, shared tests and deterministic ordering | Mitigated by final domain, integration and browser tests; remains dependent on correct input data. |
| Deployment or data loss | Medium | High | Persistent SQLite file/volume, clean installation, restart checks; validate container early where feasible | Mitigated by clean installation and 3/3 local plus 3/3 hosted restart comparisons; continued availability and backups remain operational concerns. |
| Demo misuse/data exposure | Medium | High | Fictional data, HTTPS, shared access gate, ignore local secrets | Mitigated by 136 hosted security checks, fictional data and credential review; shared account and hosting risks remain. |

Risks have been mitigated within the verified scope; residual risks remain. See the [final acceptance report](../testing/final-acceptance.md) and [known limitations](technical-debt.md).
