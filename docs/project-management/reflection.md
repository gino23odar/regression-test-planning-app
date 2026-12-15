# Project reflection

## Project objective and achieved scope

I developed TestPilot to make it easier for QA engineers and developers
to connect requirements, tests and dependencies when planning regression
testing. The central problem was tracing a change through the declared
relationships, understanding which tests should be run and finding
requirements without associated tests.

The final application implements the eight original functional
requirements. The interactive Atlas and redesigned workspace were
added to make the existing information easier to explore. They did not
replace the analysis algorithms or expand the original business scope.
The plan remains an advisory result based on the records supplied by
the user, not a guarantee of release safety.

## Development process

I used Spec-Driven Development with a Kanban board. Establishing
acceptance criteria before implementing each increment helped keep
requirements, implementation and testing connected. The feature
branches, pull requests and development records also made it possible
to track changes incrementally.

The project plan changed during development. I retained the original
estimates and milestone dates and adjusted the plan as the scope of
verification and interface work became clearer. The additional UI
work made the application easier to explore but also introduced
additional browser behavior to verify. In a similar project I would
reserve explicit time for user evaluation and deployment verification
from the start, alongside feature implementation.

## Technical decisions

I retained a modular monolith using Rust, Axum, Tokio, Askama and
SQLite. Keeping analysis separate from HTTP and persistence was
particularly useful for testing dependency traversal and test
ranking without requiring a running application or database.

The graph-based analysis follows declared dependencies rather than
inferring relationships. Breadth-first traversal with a visited set
handles cycles and produces explanatory paths. The ranking combines
maximum affected business criticality, latest test outcome and
test code. This provides deterministic results that a user can
inspect and reproduce.

SQLite and a server-rendered interface avoided the need for
a separate database server and frontend build. The trade-offs
include SQLite's concurrency limitations and Rust's compilation
and learning effort. For the planned single-workspace application,
a separate frontend, database server and microservices would have
introduced complexity without being required for the core workflow.

## Feedback and refinement

The tutor's conception feedback led to more concrete milestone
dates, measurable non-functional requirements and clearer
component responsibilities and source mappings.

Following the development review, I corrected the component diagram
to use UML component notation, used an E/R diagram for the
relational model, compared the chosen technologies with alternatives,
and reorganised the testing documentation. These changes helped
distinguish design decisions from verified outcomes without
changing the original acceptance targets.

## Verification and results

I used Rust unit and integration tests for isolated behavior,
database constraints and HTTP workflows, supported by static
analysis and release compilation. Selenium checks covered complete
browser workflows and features that the Rust tests alone could not
exercise.

The final acceptance run recorded 112 passing Rust tests, a local
impact analysis p95 of 2.404 ms against the two-second target,
successful Chrome and Firefox core browser scenarios and matching
workspace observations after three local and three hosted restarts.
The hosted security checks and clean installation also passed.

Three consenting first-time QA engineers independently completed
the planned usability task in 58, 94 and 141 seconds. Two met the
120-second target. The junior participant required 21 seconds
longer than the target, which is useful feedback for further
onboarding evaluation. The sample is too small to establish how
all users will behave. Accessible-name checks found no unnamed
controls among the sampled interface states; this does not
establish comprehensive accessibility compliance.

The [final acceptance report](../testing/final-acceptance.md)
records the conditions and limitations of these observations.

## Deployment

I chose Railway because I wanted to avoid spending money on a
dedicated hosting service for an academic application that may
receive little traffic. Container hosting with persistent SQLite
storage allowed the same application to be demonstrated remotely
without a separate database service.

The shared demonstration account simplifies evaluator access,
but is not a production user management system. I verified the
initial deployment and repeated security and persistence checks
during final acceptance. Continued availability depends on
the platform and the available hosting allowance.

## Lessons and limitations

A complete implementation is not sufficient if users cannot
install the application or understand how to perform the intended
workflow. Clear installation and user documentation are therefore
part of completing the project.

The most important limitation of the analysis is the quality of
its inputs. Incomplete dependency mappings and test associations
can result in an incomplete regression plan. Other limitations
include a single workspace, manual recording of test outcomes,
shared hosted access and the absence of concurrent load testing.
Further usability evaluation, broader accessibility checks and
careful examination of larger workloads would support a subsequent
development increment.

For the final submission, I prioritised verifying and documenting
the existing functionality rather than introducing additional
features at the end of the project.
