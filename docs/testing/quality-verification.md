# Quality verification record

The functional baseline was merged on 9 December 2026 following successful Rust CI. Quality acceptance criteria remain unchanged. The following procedures provide evidence for the development baseline; results are not inferred from the existence of the scripts.

| Requirement | Evidence / status |
|---|---|
| NFR-01 | Independent participant walkthrough and accessible-name inspection |
| NFR-02 | HTTP benchmark script implemented; measured result |
| NFR-03 | Negative and rollback tests covered by successful integration CI; three-restart check execution |
| NFR-04 | Input validation covered by Rust CI; credential review and hosted HTTPS/access checks |
| NFR-05 | Functional baseline Rust CI passed; ranking is isolated in `src/domain/regression.rs`; new baseline checks |
| NFR-06 | Container configuration and browser script implemented; clean build and actual browser results |

## Reproduction

Run the configured Rust checks, build the release binary, and run `python3 scripts/verify_quality.py`. The resulting JSON contains all thirty raw HTTP durations, host information, nearest-rank p95, workload counts and restart results. Run the browser verification in a Python virtual environment with Selenium installed and both actual browsers available. The browser JSON records versions and results. See [browser verification](browser-verification.md) and [container instructions](../deployment.md).

Evidence is retained separately from runtime databases. This record describes the development baseline. The subsequent [final acceptance report](final-acceptance.md) records the completed hosted, usability, performance and persistence verification without replacing the historical evidence.
