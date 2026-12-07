# Risk register

Development risk register based on conception v0.3.

| Risk | Likelihood | Impact | Mitigation | Evidence/status |
|---|---|---|---|---|
| Scope or schedule overrun | Medium | High | One workspace; prioritise core workflow; revise dated plan; reserve feedback time | Open; tight deadline |
| Incomplete dependency mapping | Medium | High | Explain dependency and test-link assumptions; show coverage gaps | Planned PR 04–08 |
| Incorrect impact/ranking | Medium | High | Hand-calculated fixtures, cycles, branches, shared tests and deterministic ordering | Planned PR 05–07 |
| Deployment or data loss | Medium | High | Persistent SQLite file/volume, clean installation, restart checks; validate container early where feasible | Startup checks included in PR 01; verification pending; container PR 09 |
| Demo misuse/data exposure | Medium | High | Fictional data, HTTPS, shared access gate, ignore local secrets | Local-only default bind and ignore rules in PR 01; hosting checks pending |

No risk is closed until supported by verification evidence.
