# Project plan

Planning revision: 15 December 2026 (Lima time).

The original estimates were 6 hours for conception, 20 hours for development and 8 hours for finalisation. The development estimate was revised to 24 hours including submission preparation. The development submission target was initially revised from 8 to 10 December 2026 to allow completion and verification of the analytical workflow, and subsequently to 11 December 2026.

## Milestones

| Milestone | Planned completion | Actual completion / status |
|---|---|---|
| Conception submission | - | 4 December 2026 |
| Conception review | - | 6 December 2026 |
| Foundation and revised specifications | 6 December 2026 | 7 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/11)) |
| Requirements management | 7 December 2026 | 7 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/12)) |
| Test management | 7 December 2026 | 8 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/13)) |
| Relationships | 7 December 2026 | 8 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/14)) |
| Coverage analysis | 7-8 December 2026 | 9 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/15)) |
| Change impact analysis | 7-8 December 2026 | 9 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/16)) |
| Regression planning | 7-8 December 2026 | 9 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/17)) |
| Workflow integration | 8 December 2026 | 9 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/18)) |
| Quality verification implementation | 10 December 2026 | 10 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/19)) |
| Development baseline preparation | 11 December 2026 | 11 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/20)) |
| Development submission | 11 December 2026 | Revised target: 12 December 2026 |
| Tutor feedback corrections | 14 December 2026 | 14 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/33)) |

The original dates are retained to show schedule variance. Core functionality and its verification take precedence over visual polish and hosted deployment verification. Unverified quality targets remain open.

## User experience enhancement

The core development baseline was merged on 11 December 2026. I decided to improve the workspace presentation and add a read-only visualisation of existing requirement and test relationships before preparing the development release. The original functional scope and acceptance targets remain unchanged. The additional estimated effort is 10-17 hours; the revised submission target is 13 December 2026.

| Milestone | Planned completion | Actual completion / status |
|---|---|---|
| Shared UI foundation | 11 December 2026 | 11 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/22)) |
| Relationship visualisation foundation | 11 December 2026 | 11 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/24)) |
| Interactive relationship visualisation | 12 December 2026 | 11 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/26)) |
| Workspace page refinement | 12 December 2026 | 11 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/29)) |
| UI verification and release preparation | 12 December 2026 | 12 December 2026 |

## Finalisation

The original estimated effort for finalisation was eight hours.

Development phase feedback was received on 14 December 2026.
The tutor acknowledged the improvements to the project plan and
non-functional requirements and authorised progression to finalisation.

The requested corrections concerned UML component notation,
relational data modelling, comparative technology selection and
the presentation of the testing approach.

## Development phase feedback

| Milestone | Planned completion | Actual completion / status |
|---|---|---|
| Development phase review | Within seven days of submission | 14 December 2026 |
| Tutor feedback corrections | 14 December 2026 | 14 December 2026 |
| Revised development presentation | 14 December 2026 | 14 December 2026 |

I corrected the architecture diagrams, expanded the comparative
technology rationale and consolidated the testing documentation.
The development presentation was revised accordingly.

These corrections did not require changes to the original functional
scope, application architecture or database schema.

### Hosted deployment

| Milestone | Planned completion | Actual completion / status |
|---|---|---|
| Hosted access protection and container adaptation | 15 December 2026 | 15 December 2026 |
| Railway deployment and initial verification | 15 December 2026 | 15 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/35)) |

The estimated effort for hosted deployment was three to four hours.
The actual effort was approximately four hours.

I implemented shared access protection, request origin validation
and persistent container startup. The application was deployed to
Railway and the initial local and hosted verification procedures
were completed successfully.

I selected Railway to minimise operational costs, considering the
limited traffic anticipated for the application. The initial resource
measurements indicate low infrastructure consumption under the
observed workload.

The original application architecture, database schema and
functional scope were retained.

The deployment results are documented in the
[hosted deployment record](../development-log/017-hosted-deployment.md).

### Final acceptance verification

| Milestone | Planned completion | Actual completion / status |
|---|---|---|
| Automated, performance and browser verification | 15 December 2026 | 15 December 2026 |
| Hosted security and persistence verification | 15 December 2026 | 15 December 2026 |
| Independent usability and clean installation | 16 December 2026 | 15 December 2026 |
| Consolidation of final acceptance evidence | 16 December 2026 | 15 December 2026 ([merge](https://github.com/gino23odar/regression-test-planning-app/pull/38)) |

The estimated effort for final acceptance verification is two to
four hours, excluding participant availability.

Existing automated verification procedures are reused to avoid
duplicating the testing infrastructure.

The original functional and non-functional acceptance criteria
remain unchanged.

## Finalisation and submission preparation

The final acceptance verification, installation and user
documentation, project reflection and release candidate
preparation have been completed.

| Milestone | Planned completion | Actual completion / status |
|---|---|---|
| Final manuals, documentation consistency and reflection | 16 December 2026 | 15 December 2026 |
| Stable release candidate and verification | 16 December 2026 | 15 December 2026 |
| Stable release publication and hosted deployment confirmation | 16 December 2026 | Pending merge and release publication |
| Academic submission package | 16 December 2026 | Pending release publication |

I prepared TestPilot v1.0.0 without introducing additional
functional changes. The application version, changelog,
installation configuration and documentation were updated
consistently.

The automated Rust checks, Docker Compose installation,
demonstration workflow and renewed credential review passed.
The installation and user manuals were exported to PDF and
reviewed.

Following the merge, the stable release will identify the
exact repository revision used for the final academic
submission. The hosted deployment will be verified against
this revision, and the submission archive will be generated
from the release tag.

The hosted application will be monitored throughout the
evaluation period to ensure continued availability within
the available hosting allowance.