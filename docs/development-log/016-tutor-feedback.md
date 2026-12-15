# Tutor feedback and documentation refinement

## Objective

Address the feedback received on 14 December 2026 following the
Phase 2 submission. I focused on the architecture diagrams, the
reasoning behind the technology choices and the presentation of the
verification approach. The original functional scope, database schema
and non-functional acceptance criteria were retained.

## Implemented changes

### Architecture documentation

- Restored standard UML component notation with rectangular boundaries,
  component symbols and directed dependencies.
- Rendered the component and use-case diagrams from their PlantUML sources.
- Rendered the existing relational model in crow's-foot E/R notation.
  The diagram represents all four business tables, their keys and
  relationship cardinalities, including both roles of a requirement
  in a dependency.
- Updated the diagram documentation and retained the component
  descriptions and source code mapping.

The corrections concern the representation of the existing architecture.
No changes were made to the database migrations or application components.

### Technology selection

I expanded the technology selection documentation to identify concrete
alternatives and explain their trade-offs. The comparisons include Rust
and Python, server-rendered templates and a separate React frontend,
SQLite and PostgreSQL, Selenium and Playwright, and container packaging
and native installation. I also updated the references to reflect the
implemented toolchain rather than the original development plans.

I documented Railway as the intended hosting platform because the
application is not expected to receive significant traffic and I want
to avoid unnecessary hosting expenditure. The comparisons are qualitative;
no comparative performance benchmarks were performed.

### Testing documentation

I reorganised the testing strategy around unit, integration, system and
quality and acceptance testing. The consolidated verification report
includes representative implemented tests, execution procedures, expected
outcomes and observed development release results. The existing test
catalogue and raw evidence remain available as supporting material.

I also corrected the verification links in the development release log
and clarified the separate Chromium startup failure. The successful
Google Chrome and Firefox results were preserved without counting the
failed Chromium attempt as a pass. Outstanding usability, hosted security
and final deployment acceptance activities remain open.

### Portfolio documentation

I recorded the development review and corresponding corrective actions
in the tutor feedback document and updated the project plan. The Phase 2
presentation was revised separately to incorporate the corrected diagrams,
comparative technology rationale and a clearer sequence of testing slides.
The original submitted presentation is retained separately.

## Verification

| Check | Result |
|---|---|
| UML component symbols, rectangular boundaries and dependencies | Checked |
| E/R entities, keys, cardinalities and dependency roles | Checked against the SQLite schema |
| Diagram source files and rendered images | Checked |
| Component descriptions and source mappings | Checked against implementation |
| Technology selection and references | Reviewed |
| Consolidated testing report and historical evidence | Reviewed |
| Revised Phase 2 presentation | Reviewed |
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --locked --all-targets -- -D warnings` | Passed |
| `cargo test --locked --all-targets` | Passed |
| `cargo build --locked --release` | Passed |
| Git diff and whitespace checks | Passed |
| Application code, migrations and runtime configuration | Unchanged |

The standard Rust checks were repeated to confirm that the documentation
changes did not introduce an application regression. I retained the
v0.6.0 browser and quality evidence; the full browser suite was not
required for this documentation-only increment. No new hosted acceptance
results are claimed.

## Acceptance criteria

FB-AC-01–10 are addressed by the corrected documentation, diagram assets,
revised presentation and verification checks. The presentation correction
is retained with the portfolio materials rather than in the source
repository.

## Decisions and remaining work

The development release remains unchanged. I did not increase the
application version or extend the functional scope for this increment.
Hosted deployment, access protection and the outstanding final acceptance
activities remain to be completed during finalisation.

## Supporting documentation

- [Specification](../specifications/016-tutor-feedback.md)
- [Tutor feedback](../project-management/tutor-feedback.md)
- [Architecture diagrams](../architecture/diagrams/README.md)
- [Component mapping](../architecture/components.md)
- [Technology selection](../architecture/technology-selection.md)
- [Verification report](../testing/verification-report.md)
- [Requirements traceability](../requirements/traceability.md)