# Final acceptance verification

Date: 15 December 2026  
Application: TestPilot v0.6.0  
Specification: [018-final-acceptance](../specifications/018-final-acceptance.md)

## 1. Scope and approach

I repeated the functional and non-functional checks after implementing
hosted deployment and access protection. The objective was to verify
the existing scope, not to introduce new requirements or change the
acceptance targets.

The verification combines Rust tests, static analysis, browser scenarios,
a local HTTP benchmark, database comparisons, hosted HTTP checks,
a clean Docker installation and a representative-user walkthrough.

The local benchmark and release UI evidence record revision
`603136c408cba354685f5776216d4d4abee31c6a`.
The clean installation used revision
`6ac53460b2f71b8ed3883b0a66e2aa477b085f70`.
These are revisions on the final acceptance branch; they are not the
subsequent final release tag. Hosted checks were made against the
[Railway deployment](https://web-based-req-and-trace-risk-based-reg-plan.up.railway.app).
The evidence records the endpoint and observation times, not the
deployed Git commit. During documentation finalisation on 15 December
2026, I confirmed that Railway was deploying from `main` and the
hosted demo had been restored to the original six requirements and
seven test cases. This confirmation does not change the earlier
restart snapshots, which include the temporary acceptance records.

## 2. Automated verification

| Check | Result | Evidence |
|---|---|---|
| Rust formatting | Passed | [Rust CI run](https://github.com/gino23odar/regression-test-planning-app/actions/runs/49643128142) |
| Clippy with warnings treated as errors | Passed; no warnings reported | [clippy.txt](evidence/final-acceptance/clippy.txt) |
| Rust tests | 112 passed, 0 failed, 0 ignored (35 library unit tests and 77 integration tests) | [rust-tests.txt](evidence/final-acceptance/rust-tests.txt) |
| Locked release compilation | Passed | [build.txt](evidence/final-acceptance/build.txt) |

The GitHub Actions run at revision
`6ac53460b2f71b8ed3883b0a66e2aa477b085f70`
also completed the formatting, lint, test and release build steps
successfully.

The detailed scenarios and expected results remain in the
[test catalogue](test-cases.md).

## 3. Functional acceptance

The local browser checks used the fictional payment fixture. Both
Google Chrome 159.0.8154.58 and Firefox 158.0 passed the core scenario,
UI foundation, Atlas foundation, interactive Atlas and workspace
redesign checks.

| Requirement | Verified behaviour | Result |
|---|---|---|
| FR-01 | Requirement creation, editing and deletion, input validation and relationship cleanup. | Pass |
| FR-02 | Test case creation, editing and deletion, valid status values and duplicate-code rejection. | Pass |
| FR-03 | Requirement-to-test associations, duplicate rejection, unlinking and cleanup. | Pass |
| FR-04 | Directed dependency management, invalid edge rejection and cycle handling. | Pass |
| FR-05 | Structural coverage, uncovered requirements and empty workspace behavior. | Pass |
| FR-06 | Direct and transitive impact, explanatory paths and termination on cycles. | Pass |
| FR-07 | Deterministic ranking, deduplication, coverage gaps and CSV export matching the plan. | Pass |
| FR-08 | Explicit demonstration data initialization, including requirements, tests, relationships and intentional gaps. | Pass |

For the seeded payment workspace, the browser scenario verified
66.7% structural coverage. Selecting R01 produced five affected
requirements, six ranked tests and two affected coverage gaps
(R04 and R06). Both browsers observed the expected ranking:
T01, T03, T02, T07, T04, T05. The CSV contained the same ranked tests,
coverage gaps and five affected requirements.

The functional conclusions are based on the combined automated Rust
and browser evidence, not on browser coverage alone. See
[browsers.json](evidence/final-acceptance/browsers.json) and
[rust-tests.txt](evidence/final-acceptance/rust-tests.txt).

## 4. Non-functional acceptance

### NFR-01 - Usability

Three QA engineers completed the planned R01 regression planning and
CSV export exercise.

| Participant | Experience | Time | Within 120 seconds |
|---|---|---:|---|
| P1 | Senior | 58 s | Yes |
| P2 | Semi-senior, 3 years | 94 s | Yes |
| P3 | Junior, 1 year | 141 s | No |

All participants completed the task; two met the time limit. The
median was 94 seconds. The junior participant exceeded the target
by 21 seconds. The original requirement only requires one qualifying
first-time user to complete the task within 120 seconds.

In Firefox 158.0, the accessible-name inspection found no unnamed
controls among 765 visible controls sampled across 14 routes. The
same release UI check verified the 300-node, 500-edge Atlas and
the oversized-workspace fallback.

**Result:** Pass within the verified scope. On 15 December 2026 I
confirmed that the three participants were first-time TestPilot
users, completed the timed task without guidance and consented to
recording anonymised results. Two met the original timing target.
Individual participant browser/OS details were not recorded.
The sample is not an exhaustive accessibility audit.

Evidence: [usability record](evidence/final-acceptance/usability.md),
[release-ui.json](evidence/final-acceptance/release-ui.json).

### NFR-02 - Performance

The benchmark used the locked release binary on a local Linux workstation.

| Parameter | Recorded value |
|---|---|
| Host | Linux 7.0.0-44-generic, x86_64, glibc 2.39 |
| CPU | AMD Ryzen 9 5900HX, 8 cores / 16 logical CPUs |
| RAM | 30 GiB reported by the operating system |
| Rust | 1.100.1 |
| Fixture | 100 requirements, 300 dependency edges, 200 tests, 200 test associations |
| Changed requirement | R001 (ID 1) |
| Warm-up requests | 1 |
| Measured requests | 30 |
| Percentile method | Nearest rank (29th sorted measurement) |
| p95 target | ≤ 2,000 ms |
| Observed p95 | 2.404 ms |
| Result | Pass |

The script measured the HTTP impact analysis request and response
over the local loopback interface. Each successful response identified
100 affected requirements. The raw measurements and environment
information are retained in
[quality.json](evidence/final-acceptance/quality.json).

This is a single-host, sequential benchmark under the specified
workload. It does not establish concurrent-user capacity or hosted
network latency.

### NFR-03 - Reliability

I repeated invalid-write, database constraint and transaction tests
as part of the Rust suite. The local benchmark then compared all
records in the four workspace tables after three application restarts,
including SQLite integrity and foreign-key checks. All three
comparisons passed.

For the hosted exercise, the pre-restart snapshot included the
additional acceptance records and relationships.

| Hosted workspace item | Before restarts | After each of three restarts |
|---|---:|---:|
| Requirements | 7 | 7 |
| Test cases | 8 | 8 |
| Requirement dependencies | 5 | 5 |
| Requirement-to-test links | 10 | 10 |

All three post-restart snapshots reported a matching SHA-256 digest
and matching counts. The digest covers the normalized nodes and
edges returned by the authenticated Atlas API. This verifies the
observable hosted workspace, not byte-for-byte equality of the
hosted SQLite file.

The recordings in UTC were taken at 20:14:25 before the restarts
and at 20:17:45, 20:19:46 and 20:22:53 after the respective restarts
on 15 December 2026. These are snapshot observation times, not
container restart timestamps.

**Result:** Pass.

Evidence: [Rust tests](evidence/final-acceptance/rust-tests.txt),
[local restart checks](evidence/final-acceptance/quality.json),
[before](evidence/final-acceptance/hosted-before.json),
[restart 1](evidence/final-acceptance/hosted-restart-1.json),
[restart 2](evidence/final-acceptance/hosted-restart-2.json),
[restart 3](evidence/final-acceptance/hosted-restart-3.json).

### NFR-04 - Security

The hosted security script exercised 20 protected GET route instances
and 12 POST route instances on the demonstration workspace.

| Check | Observed result |
|---|---|
| Public health endpoint (GET and HEAD) | HTTP 200 |
| Protected requests without valid credentials | HTTP 401 |
| Protected GET requests with valid credentials | HTTP 200 |
| Authenticated POST requests with foreign or missing Origin | HTTP 403 |
| Invalid requirement criticality with valid access and Origin | HTTP 422 |
| HTTP access without credentials | HTTP 301 redirect to the same HTTPS host |
| Workspace after negative requests | Identical digest and counts |
| Startup with authentication disabled in Railway mode | Rejected |
| Startup with required authentication configuration missing | Rejected |
| Repository credential review | 79 commits scanned by Gitleaks v8.30.1; no leaks reported |

All 136 checks in the hosted security result passed, including
attempts using otherwise valid form data without the required access
or Origin. The before and after snapshots both contained six
requirements, seven test cases, four dependencies and nine
test associations.

The tracked-file inspection found only the intended
`.env.example` template among the checked environment, key and
database file patterns.

**Result:** Pass within the tested scope. This is not a penetration test
or assurance of the absence of every possible secret. The hosted
application uses a shared demonstration account, not individual
accounts or role-based authorization.

Evidence: [hosted-security.json](evidence/final-acceptance/hosted-security.json),
[startup-disabled.txt](evidence/final-acceptance/startup-disabled.txt),
[startup-missing.txt](evidence/final-acceptance/startup-missing.txt),
[credential review](evidence/final-acceptance/credential-review.md).

### NFR-05 - Maintainability

The automated regression suite, Clippy and release compilation passed.
I also inspected the domain, web and persistence modules and ran the
two existing ranking-rule tests individually. Both passed.

The status priority and ranking comparator are isolated in
`src/domain/regression.rs`. The web layer invokes the ranking
function and the persistence layer supplies its inputs. A ranking
policy change does not require changes to either layer. This
conclusion is based on the source inspection and focused tests; I did
not introduce an artificial change to the current ranking policy.

**Result:** Pass.

Evidence: [maintainability record](evidence/final-acceptance/maintainability.md),
[rust-tests.txt](evidence/final-acceptance/rust-tests.txt),
[clippy.txt](evidence/final-acceptance/clippy.txt).

### NFR-06 - Portability

The clean checkout was built and started using the supplied Docker
Compose configuration on x86_64, with Docker 29.1.2 and Docker Compose
v5.0.0. The no-cache build completed in 47.8 seconds, the isolated
demo database was seeded, and the service returned HTTP 200 at
`/health`. The service ran under UID 10001. The resulting
linux/amd64 image was 83.8 MB. The isolated installation was removed
after verification.

The core browser scenarios passed in Google Chrome 159.0.8154.58 and
Firefox 158.0. A supplementary Chromium startup failure recorded
during development is retained as historical evidence; Chromium
was not a required third browser for NFR-06.

**Result:** Pass for the documented container and browser environments.

Evidence: [clean installation](evidence/final-acceptance/clean-installation.md),
[browsers.json](evidence/final-acceptance/browsers.json).

## 5. Specification acceptance

| ID | Outcome | Summary |
|---|---|---|
| FIN-AC-01 | Pass | Formatting, lint, 112 Rust tests and release build passed. |
| FIN-AC-02 | Pass | p95 2.404 ms vs. 2,000 ms threshold. |
| FIN-AC-03 | Pass | Three local restart comparisons passed. |
| FIN-AC-04 | Pass | Required Chrome and Firefox scenarios passed. |
| FIN-AC-05 | Pass | Two consenting first-time users met the timing target independently; all 765 sampled controls were named. |
| FIN-AC-06 | Pass | Protected hosted routes under test rejected unauthorized access. |
| FIN-AC-07 | Pass | Invalid or missing Origin rejected; workspace unchanged. |
| FIN-AC-08 | Pass | HTTP redirected to HTTPS; unsafe authentication startup configurations rejected. |
| FIN-AC-09 | Pass | Three hosted snapshots matched the baseline after restarts. |
| FIN-AC-10 | Pass | Clean Docker Compose installation completed successfully. |
| FIN-AC-11 | Pass | No leaks reported in the reviewed Git history and tracked-file check. |
| FIN-AC-12 | Pass | Ranking policy remains isolated; both focused tests passed. |
| FIN-AC-13 | Pass | Results, deviations and limitations recorded here and in the updated traceability matrix. |

## 6. Conclusion and remaining limitations

All eight functional requirements passed the final automated checks.
All six non-functional requirements passed within the defined
verification scope, including the confirmed representative-user
walkthrough.

The junior participant's slower completion, limited usability sample,
sampled accessibility coverage, absence of concurrent load testing,
and shared hosted demo access remain relevant limitations. They
do not change the original functional scope or acceptance thresholds.

The [traceability matrix](../requirements/traceability.md) summarizes
the current requirement-level status. Earlier development evidence
remains available in the [development verification report](verification-report.md)
and the [evidence directory](evidence/).
