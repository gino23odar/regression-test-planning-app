# Hosted deployment

## Objective

Provide a cloud-hosted TestPilot instance for the final assessment without
requiring the evaluator to install the application locally. I selected
Railway to minimise operational costs, as the anticipated traffic does
not justify paying for dedicated hosting resources.

The work was completed on 15 December 2026 (Lima time), with approximately
four hours spent on implementation, deployment and verification. The
increment is associated with GitHub issue #34 and pull request #35.

## Implemented changes

### Access protection

I introduced configurable HTTP Basic Authentication in `src/web/auth.rs`.
The middleware protects the existing HTML pages, static assets and Atlas
JSON endpoints. GET and HEAD requests to `/health` remain available for
liveness checks without authentication.

Authenticated requests using methods other than GET and HEAD must carry
the configured origin. Missing or incorrect credentials are rejected with
HTTP 401, while authenticated requests with a missing or incorrect origin
are rejected with HTTP 403. Protected responses are marked as non-cacheable.

The application validates hosted access configuration before listening for
requests. Authentication is mandatory on Railway but remains optional for
local development. The existing unauthenticated test router is retained.
Actual demonstration credentials are configured outside the repository.

### Container and persistence

I adapted the Docker image and introduced `scripts/container-entrypoint.sh`
to support the persistent Railway volume. When root privileges are needed
to initialise volume ownership, the entrypoint drops them before executing
the application under the `testpilot` user (UID 10001).

The hosted database is stored at `/app/data/testpilot.db`. The existing
SQLite schema and demo initializer were retained. Optional startup seeding
initialises an empty workspace without overwriting populated workspaces.
Automatic seeding was disabled after the initial hosted setup.

Graceful shutdown now handles SIGTERM as well as SIGINT on Unix. The
existing local Docker Compose configuration remains available.

### Railway deployment

I deployed the application from the implementation branch using the
repository Dockerfile, a single application service, public HTTPS networking
and an attached persistent volume mounted at `/app/data`.

Hosted demonstration:
https://web-based-req-and-trace-risk-based-reg-plan.up.railway.app

The application listens on `0.0.0.0:8080` inside the container. Railway
provides the public HTTPS endpoint. Access is restricted through shared
demonstration credentials supplied separately from the public repository.

The deployment retains the modular monolith, existing domain algorithms
and SQLite persistence. No additional database service or individual
account management system was introduced.

## Verification

| Check | Result |
|---|---|
| Rust formatting, Clippy, automated tests and release build | Passed in GitHub Actions and local Rust verification |
| Authentication unit and HTTP integration tests | Passed |
| Existing Rust regression tests | Passed |
| Local Docker Compose build and startup | Passed |
| Container privilege drop to UID 10001 | Passed |
| Repeated demonstration initialization | Passed; populated workspace retained |
| Local authenticated browser workflow | Passed |
| Local persistence after container recreation | Passed |
| Hosted liveness endpoint | HTTP 200 |
| Unauthenticated protected requests | HTTP 401 |
| Authenticated access | HTTP 200 |
| Unauthenticated modification request | HTTP 401 |
| Authenticated modification with incorrect or missing origin | HTTP 403 |
| Plain HTTP access | HTTPS enforcement check passed |
| Hosted CRUD, Atlas, impact, regression and CSV workflow | Passed |
| Hosted persistence after redeployment | Passed |
| Hosted application UID | 10001, confirmed in deployment logs |
| Credential review of pushed PR changes | Passed within reviewed scope; no active credentials identified |

The local and hosted smoke-test outcomes above were recorded following
execution of the deployment procedures. The GitHub Actions run
[49471213642](https://github.com/gino23odar/regression-test-planning-app/actions/runs/49471213642)
independently records successful formatting, lint, tests and release
compilation for commit `5ec803aab12e8c6bf2ec8dedd434e256527e95c2`.

The startup configuration is covered by implementation and unit tests;
separate terminal output for the hosted-environment startup rejection
commands was not retained in this record. The initial persistence check
is not a substitute for the full final restart acceptance procedure.

## Resource consumption

The initial Railway metrics and project usage screenshots show low
resource consumption under the observed workload.

| Measurement | Initial observation |
|---|---|
| Memory | Approximately 9 MiB |
| CPU | Near zero while idle; displayed peak approximately 0.0013 vCPU |
| Disk | Approximately 31 MiB |
| Public network traffic | Displayed peak approximately 560 B/s |
| Displayed memory, CPU and egress costs | USD 0.0000 each |
| Displayed volume cost | USD 0.0001 |

These are approximate readings from the displayed graphs and rounded
cost values, not monthly projections or load-test results. The observed
resource usage supports the decision to avoid dedicated paid hosting.
Continued availability and expenditure depend on the hosting plan and
actual usage. The trial-to-free-plan transition and remaining credits
need to be monitored throughout the evaluation period.

## Documentation

I updated the deployment instructions, README, UML component diagram,
hosted deployment diagram and component source mapping to reflect the
implemented access protection and infrastructure. The original
functional requirements, database schema and acceptance targets remain
unchanged.

## Decisions, deviations and remaining work

No unexpected implementation errors or deviations from the planned
approach were reported during this increment.

The credential review covered the 19 changed files in the pushed PR at
commit `5ec803a`. The environment example contains no active credentials,
the test credentials are synthetic, and private environment files and
local databases are excluded by `.gitignore`. No active credentials were
identified in the reviewed changes. This is not a comprehensive scan of
the repository history or later uncommitted changes.

The initial hosted deployment and smoke checks are complete. The full
final acceptance evaluation, including the independent usability
walkthrough, final security and credential review and repeated restart
checks, remains separate. The production source branch must be switched
to `main` and the deployment rechecked after integration. The published
v0.6.0 release remains unchanged.

## Supporting documentation

- [Hosted deployment specification](../specifications/017-hosted-deployment.md)
- [Deployment verification cases](../testing/hosted-deployment.md)
- [Hosted deployment evidence](../testing/evidence/hosted-deployment/verification.md)
- [Deployment instructions](../deployment.md)
- [Component mapping](../architecture/components.md)
- [Deployment diagram](../architecture/diagrams/deployment.svg)
- [GitHub pull request #35](https://github.com/gino23odar/regression-test-planning-app/pull/35)

## Subsequent confirmation - 15 December 2026

Final hosted verification and the full credential review were completed
in the subsequent increment. During final documentation preparation I
confirmed that the Railway service deploys from `main` and the original
demonstration workspace counts have been restored.

See the [final acceptance report](../testing/final-acceptance.md)
and [final acceptance evidence](../testing/evidence/final-acceptance/).
