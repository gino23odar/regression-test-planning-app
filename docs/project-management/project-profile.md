# Project profile

**TestPilot — Design and development of a web-based requirements traceability and regression test planning system**

Small development teams, especially QA engineers and developers, often need to manually trace changes in requirements to affected features and tests. TestPilot aims to reduce this effort by combining requirements, test cases and their relationships in one workspace.

The core contribution is a deterministic analysis engine that propagates changes through declared dependencies, identifies coverage gaps and produces an explainable regression plan ordered by business criticality and the latest test outcomes. Existing tools offer related traceability and coverage features; TestPilot focuses on integrating this workflow into a lightweight application. Results depend on the completeness of the declared relationships and do not establish release safety.

## Scope

Requirements and test case management, dependency and test links, coverage, recorded latest outcomes, change impact analysis, ranked regression plans, CSV export and realistic demonstration data.

Multiple projects, account management, collaboration, execution history, automatic test execution, AI features and external integrations are outside the initial scope. Hosted demonstration access is restricted through a shared access gate rather than a user management system.

## Organisation and resources

This is an individual project. I handle design, implementation, testing and documentation, with tutor feedback at the portfolio review milestones. Development uses an Ubuntu workstation, Rust/Cargo, GitHub, Docker and a planned cloud host.

The project is part of DLMCSPSE01, Task 1. The conception baseline was submitted on 4 December 2026. The [project plan](project-plan.md), [methodology](methodology.md) and [risk register](risks.md) describe the development process.
