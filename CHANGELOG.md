# Changelog

## 1.0.0 - Final release

- Corrected the component and relational data model diagrams
  and expanded the technology selection rationale following
  tutor feedback.
- Added protected hosted deployment with Railway, HTTPS and
  persistent SQLite storage.
- Consolidated final acceptance results and requirements
  traceability.
- Finalised installation and user documentation and the
  project reflection.
- Prepared the stable release and Docker Compose installation
  configuration.

The original functional scope, database schema and analytical
behaviour remain unchanged.

## 0.6.0 - Development release

- Introduced a responsive workspace shell with a shared dark
  theme and compact navigation.
- Added a read-only relationship Atlas with automatic graph
  positioning and viewport controls.
- Introduced constellation styling, contextual record
  inspection, search, relationship filtering and neighbourhood
  focus.
- Added change impact highlighting using the existing domain
  analysis.
- Replaced the landing page with a live workspace dashboard.
- Added requirement search, coverage filtering, test case
  search and outcome filtering.
- Refined management interfaces, editors, relationship
  management and analytical result pages.
- Extended automated verification with larger graph scenarios,
  accessible-name inspection and regression checks.
- Consolidated development documentation and release
  verification evidence.

## 0.5.0 - Development baseline

- Complete implementation of requirements and test case
  management, relationships, coverage analysis, change impact
  analysis and prioritised regression planning.
- CSV export of regression plans and an optional fictional
  demonstration workspace.
- Reproducible performance and persistence verification.
- Browser acceptance automation and local container packaging.
- Consolidated architecture, requirements traceability and
  development documentation.
- Documentation of remaining acceptance activities and
  finalisation work.

## Workflow integration - 9 December 2026

- CSV download of displayed regression plan, including ranking, gaps and explanatory paths.
- Explicit transactional seed of a fictional payment workflow; existing workspace data retained.
- Export and demo integration tests.

## Regression planning - 9 December 2026

- Prioritised regression planning, deduplicated linked tests and affected coverage gaps.
- Shared graph snapshot loader and impact-to-planner workflow; domain, persistence and HTTP tests.

## Change impact analysis - 9 December 2026

- Multi-source change impact analysis with cycle-safe traversal and deterministic shortest paths.
- Change selection and explanatory results page; domain, persistence and HTTP tests.

## Coverage analysis - 9 December 2026

- Requirements coverage metrics, uncovered requirements and latest outcome summary.
- Independent coverage calculation and read-only workspace snapshot.
- Coverage page, coverage status in the requirements list and automated tests.

## Relationships - 8 December 2026

- Many-to-many requirement-to-test links and directed requirement dependencies.
- Cascading relationship cleanup and third SQLite migration.
- Relationship management page and linked records in both management views.
- Constraint, migration and HTTP workflow tests.

## Test case management - 8 December 2026

- Test case creation, editing, listing and confirmed deletion, with manually recorded outcomes.
- Typed test status and second transactional SQLite migration.
- Shared database task and web response helpers for the two management workflows.
- Test case validation, persistence and HTTP tests.

## Requirements management - 7 December 2026

- Persistent requirement CRUD, domain validation and unique codes.
- First versioned database migration and requirements workflow tests.

## Foundation - 7 December 2026

- Rust HTTP server, server-rendered landing page and stylesheet.
- Local SQLite initialisation and environment-based configuration.
- Configuration, HTTP and database tests; CI workflow.
- Development baseline refined following conception feedback.

