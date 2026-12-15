# Hosted deployment

## Objective

Provide a cloud-hosted TestPilot demonstration that can be accessed
through a web browser without requiring local installation.

I selected Railway to minimise operational costs, considering the
limited traffic anticipated for the application.

## Design

The application retains its modular monolith architecture and SQLite
database.

Railway provides public HTTPS networking and persistent container
storage.

Shared demonstration credentials restrict access to the workspace.
Individual user accounts and account management remain outside the
project scope.

Authentication is implemented in the web layer. Requests that may
modify application state are additionally checked against the
configured public origin.

The local installation remains available without authentication.

## Acceptance criteria

| ID | Acceptance criterion |
|---|---|
| DEP-AC-01 | Protected routes reject missing or incorrect credentials with HTTP 401. |
| DEP-AC-02 | Correct credentials allow access to the existing workspace functionality. |
| DEP-AC-03 | Non-GET/HEAD requests with missing or incorrect origins are rejected with HTTP 403 in protected mode. |
| DEP-AC-04 | GET and HEAD requests to the liveness endpoint remain available without authentication. |
| DEP-AC-05 | Hosted startup rejects missing credentials, invalid origins and disabled authentication. |
| DEP-AC-06 | Existing local installation and automated verification remain functional. |
| DEP-AC-07 | The application process executes under an unprivileged user. |
| DEP-AC-08 | SQLite data is stored on a persistent Railway volume and survives redeployment. |
| DEP-AC-09 | Demonstration initialization does not overwrite populated workspaces. |
| DEP-AC-10 | The hosted application is accessible through HTTPS. |
| DEP-AC-11 | Deployment configuration contains no committed active credentials. |
| DEP-AC-12 | Hosting instructions, architecture and component mappings reflect the implemented deployment. |
| DEP-AC-13 | Railway resource consumption and hosting limitations are reviewed and documented. |

## Verification

Authentication and origin validation are verified through unit and
HTTP integration tests.

The container is built and started locally before deployment.

Hosted verification includes authenticated and unauthenticated
requests, browser interaction, HTTPS checks, demonstration data
inspection and persistence across redeployment.

Full final acceptance verification remains a separate activity.

## Related requirements

NFR-03 - Reliability

NFR-04 - Security

NFR-06 - Portability

## Out of scope

Individual user accounts, role-based access control, external identity
providers, changes to the relational schema and additional business
functionality.