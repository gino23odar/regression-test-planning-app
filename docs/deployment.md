# Deployment

TestPilot is packaged as a standalone Rust application using a
multi-stage Docker build.

The runtime image uses Debian and an unprivileged application user.
SQLite provides persistent file-based storage.

## Local installation

Requirements:

- Git.
- Docker Engine.
- Docker Compose.

Clone the repository and execute:

```sh
docker compose build
docker compose run --rm testpilot --seed-demo
docker compose up -d
```

The demonstration initialization step is optional.

Open http://127.0.0.1:8080.

Stop the application with:

```sh
docker compose down
```

The named volume retains workspace data across container replacement.
Removing the volume also removes the stored workspace.

The supplied Compose configuration binds the host port to loopback.

## Hosted deployment

I selected Railway to minimise operational costs for an academic
application with limited anticipated traffic.

Railway provides public HTTPS networking, container execution and
persistent volume storage without requiring a separate database
service.

The deployment consists of one application service and one persistent
volume. The service deploys from the repository's `main` branch.

Hosted demonstration: https://web-based-req-and-trace-risk-based-reg-plan.up.railway.app

See the [installation manual](manuals/installation.md) and
[user manual](manuals/user-guide.md) for evaluator access and local use.

## Service configuration

| Setting | Value |
|---|---|
| Build method | Repository Dockerfile |
| Application port | 8080 |
| Healthcheck | /health |
| Persistent volume | /app/data |
| Application user | testpilot, UID 10001 |
| Replicas | 1 |
| Public networking | Railway HTTPS domain |

The repository Dockerfile defines the container entrypoint. No
custom start command or pre-deployment database command is required.

## Environment variables

| Variable | Purpose |
|---|---|
| PORT | Railway application and healthcheck port, configured as 8080; the Rust application listens using TESTPILOT_ADDR. |
| TESTPILOT_ADDR | Application listening address. |
| TESTPILOT_DB | Persistent SQLite file path. |
| TESTPILOT_AUTH_REQUIRED | Enables shared access protection when set to 1. |
| TESTPILOT_DEMO_USER | Demonstration username. |
| TESTPILOT_DEMO_PASSWORD | Dedicated demonstration password (at least 24 printable non-whitespace ASCII characters). |
| TESTPILOT_PUBLIC_ORIGIN | Exact public HTTPS origin, without a trailing slash. |
| TESTPILOT_SEED_DEMO | Optional demonstration initialization during startup. |
| RAILWAY_RUN_UID | Allows initial volume permission configuration. |

The hosted listening address is 0.0.0.0:8080 and the database path is
/app/data/testpilot.db.

Authentication must be enabled in the Railway environment.

Active credentials are configured through Railway environment
variables and are not retained in the public repository.

## Container startup

The persistent volume is available during container startup.

The entrypoint establishes the required volume ownership when started
with root privileges. It subsequently drops privileges and executes
the application under UID 10001.

The application rejects invalid hosted access configuration before
opening its listening socket.

## Demonstration workspace

The TESTPILOT_SEED_DEMO setting can be enabled for the initial
deployment.

The existing demo initializer inserts the fictional payment workspace
only when the workspace is empty.

Automatic initialization was disabled following the initial setup.
The original demonstration workspace counts were restored after final
acceptance verification.

Existing populated workspaces are not overwritten.

## Access protection

The hosted workspace requires HTTP Basic Authentication.

Credentials are transmitted through HTTPS. Individual user accounts
remain outside the project scope.

Requests other than GET and HEAD must include the configured public
origin.

Missing or incorrect credentials are rejected with HTTP 401.
Authenticated requests with an invalid or missing origin are rejected
with HTTP 403.

The GET and HEAD liveness endpoint remains publicly available for
deployment health checks.

The health endpoint indicates that the server is responding; it does
not provide a complete ongoing database-readiness assessment.

## Limitations

The hosted demonstration uses a single shared workspace and shared
demonstration credentials.

The hosting plan imposes resource and usage limits. Idle services may
sleep and the first request after inactivity may require additional
startup time.

The actual resource consumption depends on workload and platform
behaviour.

## Verification

Hosted deployment verification covers authentication, origin
validation, HTTPS, demonstration initialization and database
persistence.

Detailed verification cases and observed results are retained in
the testing documentation.

- [Deployment verification cases](testing/hosted-deployment.md)
- [Hosted deployment evidence](testing/evidence/hosted-deployment/)
- [Architecture diagram](architecture/diagrams/deployment.svg)
- [Component mapping](architecture/components.md)
- [Final acceptance report](testing/final-acceptance.md)
