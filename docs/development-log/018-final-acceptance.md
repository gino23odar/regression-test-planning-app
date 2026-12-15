# Final acceptance verification

## Objective

Repeat the functional and non-functional acceptance checks after the
hosted deployment increment. I wanted to verify the complete
application against the original requirements and collect the evidence
needed for the final submission.

I carried out the verification on 15 December 2026 (Lima time).
The work focused on verification and documentation rather than
adding business functionality.

## Implemented changes

- Defined the final acceptance specification and its verification criteria.
- Reused the existing Rust tests, browser scenarios, performance
  benchmark and release UI checks.
- Added `scripts/verify_hosted.py` to repeat hosted authentication,
  request origin, HTTPS and workspace persistence checks.
- Performed the clean installation from a separate checkout and
  isolated Docker Compose project.
- Evaluated the core workflow with three QA engineers and performed
  the accessible-name inspection.
- Reviewed the ranking policy and scanned available Git history
  for committed credentials.
- Retained the results under `docs/testing/evidence/final-acceptance/`
  and consolidated the status in the final acceptance report and
  traceability matrix.

The underlying application architecture, database schema, ranking
rules and functional scope were retained.

## Verification

| Check | Result |
|---|---|
| Rust formatting | Passed |
| Clippy | Passed; no warnings reported |
| Automated Rust tests | 112 passed, 0 failed, 0 ignored |
| Release build | Passed |
| Google Chrome 159.0.8154.58 | Core and supplementary UI scenarios passed |
| Firefox 158.0 | Core and supplementary UI scenarios passed |
| Atlas scale and oversized-workspace fallback | Passed |
| Performance benchmark | p95 2.404 ms over 30 measured requests |
| Local database persistence | 3/3 restart comparisons passed |
| Accessible names | 765 sampled visible controls in 14 routes; none unnamed |
| Representative-user walkthrough | 3/3 completed; 2/3 within 120 seconds |
| Hosted security | 136/136 checks passed |
| Hosted startup rejection | Both unsafe configuration cases rejected |
| Hosted persistence | 3/3 post-restart snapshots matched the baseline |
| Clean Docker Compose installation | Passed; health endpoint returned HTTP 200 |
| Maintainability | Domain ranking policy isolated; both focused tests passed |
| Credential review | 79 commits scanned; no leaks reported |

The [GitHub Actions run](https://github.com/gino23odar/regression-test-planning-app/actions/runs/49643128142)
also records successful formatting, lint, tests and release compilation
at revision `6ac53460b2f71b8ed3883b0a66e2aa477b085f70`.

### Local verification

The benchmark used 100 requirements, 300 dependency edges, 200 test
cases and 200 test associations. The p95 impact analysis response
time was 2.404 ms, below the original two-second threshold.
All records in the four workspace tables survived three consecutive
local application restarts.

The core browser workflow passed in Chrome and Firefox. The R01
payment-workspace scenario produced five affected requirements,
six ranked tests and two coverage gaps. The CSV matched the displayed
plan.

### Hosted verification

I exercised the Railway application through its public HTTPS
endpoint. The protected routes rejected unauthorized access,
authenticated modifications with incorrect or missing origins
were rejected, and HTTP access redirected to HTTPS. The negative
requests did not change the workspace snapshot.

The application rejected startup when Railway authentication was
disabled or when required authentication settings were missing.
I compared an authenticated workspace snapshot before and after
three consecutive hosted container restarts. The counts and
SHA-256 digests matched after each restart.

The hosted comparisons verify records exposed by the Atlas API
rather than a direct comparison of the remote SQLite file.

### Clean installation and maintainability

I cloned the repository into a separate location and built the
Docker image without using the build cache. The build completed
in 47.8 seconds. I seeded the isolated volume and started the
application on local port 8082. The service responded successfully
and ran under UID 10001. I removed the isolated installation after
verification.

The ranking policy remains within the domain layer. Source inspection
and two existing targeted tests confirmed the ordering rules without
requiring changes to the HTTP or persistence code.

I also reviewed the available history with Gitleaks v8.30.1 after
fetching remote refs and tags. The scan reported no leaks in 79
commits. The tracked-file check identified only the expected
`.env.example` template among the checked file patterns.

### Usability

The three QA engineers completed the task in 58 seconds (senior),
94 seconds (semi-senior, three years of experience) and 141 seconds
(junior, one year of experience).

All three completed the workflow. Two were within the required
120 seconds; the junior participant exceeded it by 21 seconds.
No other difficulties were reported. The results provide useful
feedback about the workflow, although this small sample is not
sufficient to draw general conclusions about user experience.

The original target requires at least one first-time representative
user to complete the task without guidance or additional
configuration beyond demo access. The timings meet the numerical
target; confirmation of the first-time and independent participation
conditions and consent is needed to close the full requirement.
The accessible-name sample passed.

## Deviations and remaining work

No unexpected implementation changes were required by the recorded
verification. The junior participant's result and the qualifications
of the usability evidence are retained rather than changing the
acceptance target.

The automated, browser, performance, persistence, hosted security,
clean installation, maintainability and credential checks passed.
The remaining usability qualification is recorded explicitly.
The final acceptance report distinguishes the scope of the checks
from limitations that were not addressed by this increment.

The remaining project activities are to review and complete the
manuals, prepare the final release and submission materials, and
ensure the hosted demonstration remains accessible during assessment.

## Supporting documentation

- [Final acceptance specification](../specifications/018-final-acceptance.md)
- [Final acceptance report](../testing/final-acceptance.md)
- [Final acceptance evidence](../testing/evidence/final-acceptance/)
- [Requirements traceability](../requirements/traceability.md)
- [Known limitations and remaining work](../project-management/technical-debt.md)

## Subsequent confirmation - 15 December 2026

During final documentation preparation I confirmed that all three
participants were first-time TestPilot users, performed the timed
task without guidance and consented to recording anonymised results.
Two met the original 120-second target. NFR-01 is therefore recorded
as passed within the verified scope. The initial qualification and
individual timing results above are retained as part of the record.

I also confirmed that Railway deploys from `main` and the hosted
workspace was restored to the original six requirements and seven
test cases. The earlier restart snapshots include the temporary
acceptance records and are retained unchanged.
