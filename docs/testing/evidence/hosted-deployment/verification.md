# Initial hosted deployment verification

Verification date: 15 December 2026 (Lima time).

Application: TestPilot

Hosted URL: https://web-based-req-and-trace-risk-based-reg-plan.up.railway.app

Implementation branch: `feat/railway-deployment`

Reviewed implementation commit: `5ec803aab12e8c6bf2ec8dedd434e256527e95c2`

The commit identifies the pushed implementation and CI results reviewed
for this record. The exact deployed commit identifier was not included
in the supplied Railway logs.

## Deployment environment

- Railway application service and public HTTPS networking.
- Dockerfile-based container build.
- Internal listening address: `0.0.0.0:8080`.
- Persistent volume mounted at `/app/data`.
- SQLite database: `/app/data/testpilot.db`.
- Application user: UID 10001.
- Shared demonstration authentication enabled.
- Automatic demo seeding disabled after initialisation.

## Recorded outcomes

| Procedure | Observed outcome |
|---|---|
| DEP-001-009: Automated security cases | Passed in automated Rust verification |
| DEP-010-011: Hosted startup rejection | Configuration safeguards implemented; separate command output not retained in this record |
| DEP-012: Local container startup | Passed |
| DEP-013: Privilege drop | Passed; hosted startup also records UID 10001 |
| DEP-014: Demo initialization | Passed |
| DEP-015: Repeated initialization | Passed; populated records retained |
| DEP-016: Unauthenticated hosted access | HTTP 401 |
| DEP-017: Authenticated hosted access | HTTP 200 |
| DEP-018: Authenticated cross-origin POST | HTTP 403; also rejected missing Origin |
| DEP-019: Plain HTTP access | HTTPS enforcement check passed; exact response status not retained |
| DEP-020: Record persistence after redeployment | Passed |
| DEP-021: Hosted demonstration workflow | Passed, including CRUD, Atlas, impact, regression and CSV export |
| DEP-022: Resource review | Completed; initial measurements below |
| DEP-023: Credential review | Passed for the reviewed PR changes only |

Additional hosted checks: `/health` returned HTTP 200, protected routes
returned HTTP 401 without credentials, and unauthenticated modification
requests returned HTTP 401. The developer confirmed the local and hosted
smoke-test outcomes. Individual curl transcripts were not retained in
this record.

## Startup log excerpts

The following excerpts retain the relevant application startup messages.
Railway's internal volume identifiers are omitted.

```text
TestPilot process UID: 10001
2026-12-15T06:17:36.103112Z  INFO testpilot: TestPilot started address=0.0.0.0:8080
```

```text
TestPilot process UID: 10001
2026-12-15T14:42:28.119212Z  INFO testpilot: TestPilot started address=0.0.0.0:8080
```

The supplied logs also record volume mounting and container start/stop
messages. Timestamps are UTC. These startup messages confirm that the
application executed under the intended unprivileged UID; the persistence
result is based on the separate functional redeployment check.

## Initial resource observations

![Railway service metrics](metrics.png)

![Railway project usage and costs](usage.png)

| Metric | Approximate reading |
|---|---|
| Memory | 9 MiB |
| CPU while idle | Near zero vCPU |
| Peak CPU displayed | 0.0013 vCPU |
| Disk usage | 31 MiB |
| Peak public network traffic displayed | 560 B/s |

| Project cost category | Displayed cost (USD) |
|---|---:|
| Memory | 0.0000 |
| CPU | 0.0000 |
| Egress | 0.0000 |
| Volume | 0.0001 |

The displayed service limits are 2 vCPU, 1 GB memory and 0.5 GB disk in
the observed environment. These are not a guarantee of future plan
allowances. Cost values are rounded by the dashboard. The observations
cover the displayed interval only and are not a monthly cost forecast.

## CI and credential review

[GitHub Actions run 49471213642](https://github.com/gino23odar/regression-test-planning-app/actions/runs/49471213642)
records successful formatting, Clippy, automated tests and release build
for the reviewed implementation commit.

A targeted review of all 19 changed files in PR #35 at that commit found
no apparent active passwords, authorization tokens or private keys in
the reviewed patches. `.env.example` leaves active credential values
empty, the authentication tests use synthetic credentials, and `.gitignore`
excludes private environment files and local databases. No comprehensive
history scan or review of subsequent uncommitted files is claimed.

## Remaining acceptance checks

The initial deployment smoke checks do not replace the full final
acceptance procedures. Repeated restart checks, final credential review,
independent usability evaluation and verification of the merged deployment
remain outstanding.
