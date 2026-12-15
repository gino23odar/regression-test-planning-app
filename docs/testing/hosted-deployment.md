# Hosted deployment verification

## Automated security cases

| ID | Scenario | Expected result |
|---|---|---|
| DEP-001 | Request protected HTML and JSON routes without credentials. | HTTP 401. |
| DEP-002 | Request protected routes with incorrect credentials. | HTTP 401. |
| DEP-003 | Request protected routes with correct credentials. | Normal application response; protected responses are not cached. |
| DEP-004 | Request the liveness endpoint without credentials. | HTTP 200. |
| DEP-005 | Submit a modification without authentication. | HTTP 401; database unchanged. |
| DEP-006 | Submit a modification with an invalid or missing origin. | HTTP 403; database unchanged. |
| DEP-007 | Submit an authenticated modification with the configured origin. | Modification succeeds. |
| DEP-008 | Start the local router without access protection. | Existing local functionality remains available. |
| DEP-009 | Configure invalid credentials or an invalid public origin. | Configuration rejected. |

Automated cases are implemented in src/web/auth.rs and
tests/auth_http.rs.

## Deployment checks

| ID | Procedure | Expected result |
|---|---|---|
| DEP-010 | Start with Railway environment settings and authentication disabled. | Startup rejected. |
| DEP-011 | Start with missing hosted credentials. | Startup rejected. |
| DEP-012 | Build and run the local container. | Application starts and responds successfully. |
| DEP-013 | Start the container with a root-owned volume. | Volume permissions are established and the application runs unprivileged. |
| DEP-014 | Initialize an empty demonstration workspace. | Six requirements and seven test cases are available. |
| DEP-015 | Repeat initialization of a populated workspace. | Existing records remain unchanged. |
| DEP-016 | Open the hosted HTTPS URL without credentials. | Authentication required. |
| DEP-017 | Open the hosted HTTPS URL with valid credentials. | Workspace available. |
| DEP-018 | Submit an authenticated cross-origin POST request. | HTTP 403; records unchanged. |
| DEP-019 | Request the hosted domain using plain HTTP without credentials. | Redirect to HTTPS or connection rejected. |
| DEP-020 | Create a temporary record and redeploy. | Record remains available. |
| DEP-021 | Exercise the hosted demonstration workflow. | Coverage, impact, regression planning and CSV export work. |
| DEP-022 | Review Railway usage and deployment configuration. | Limits and observed consumption documented. |
| DEP-023 | Review repository changes for active credentials. | No active credentials identified. |

Expected results do not constitute observed verification results.

Actual outcomes are recorded in the deployment development log.