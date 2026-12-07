# Development methodology

TestPilot follows Spec-Driven Development (SDD) with Kanban. I chose this approach to define expected behaviour before implementation and keep verification tied to the requirements without introducing team ceremonies into an individual project.

Each increment starts with a specification and acceptance criteria. The implementation is developed on a feature branch, verified locally and reviewed through a pull request. Specifications and architecture documentation evolve with the code when new information changes the design.

Grammarly will be used whenever possible to mantain proper grammar and punctuation in the docs.

## Kanban

| Status | Meaning |
|---|---|
| Backlog | Planned work that has not been prepared for implementation. |
| Ready | Scope and acceptance criteria are defined. |
| In progress | Implementation is underway. |
| In review | Implementation is available for verification and review. |
| Done | Acceptance criteria are met and changes are merged. |

The board has limits of 5 backlog items, 3 items in progress and 5 items in review. GitHub issues track development tasks; commits reference their associated issue numbers. A single issue can span several commits. Pull requests link the relevant issues and specifications. Issues move to Done after their work is accepted and merged.

## Definition of done

Acceptance criteria are satisfied, relevant tests and regression checks pass, and documentation reflects the implementation. Any remaining limitations or deviations are documented. Version tags identify intermediate baselines and the final release.
