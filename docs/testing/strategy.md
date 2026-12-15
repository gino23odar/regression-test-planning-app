# Testing strategy

Testing follows the Spec-Driven Development methodology. Expected
behaviour and acceptance criteria are defined before implementation.

I use four complementary testing levels to verify the application.

## Unit testing

Unit tests verify isolated application behaviour, including domain
validation, structural coverage, dependency traversal, regression
ranking and CSV serialization.

The tests do not require a running HTTP server or persistent database.

Unit tests are located alongside the implementation in src/domain/
and other relevant Rust modules.

## Integration testing

Integration tests verify interactions between the domain logic,
persistence and HTTP layers.

Temporary SQLite databases are used to isolate test executions and
prevent changes to the development workspace.

These tests cover database constraints, invalid inputs, cascading
deletions, transactions, migrations, HTTP responses and generated
analysis results.

Integration tests are located in tests/.

## System testing

Selenium WebDriver verifies complete user workflows through the
rendered web interface.

The browser scenarios cover record creation and editing, relationship
management, coverage, change impact, regression planning, CSV export
and the interactive Atlas.

Google Chrome and Firefox are used to verify the core browser
workflows.

## Quality and acceptance testing

The non-functional requirements are verified using performance
benchmarks, persistence checks, accessibility inspections, installation
checks, security verification and representative-user evaluation.

Additional Atlas verification exercises synthetic workspaces and
the textual fallback for oversized graphs.

Acceptance results are recorded only after the corresponding procedure
has been executed. Unverified criteria remain open or are documented
as technical debt when appropriate.

## Continuous integration

The standard Rust checks are formatting, Clippy with warnings denied,
automated tests and release compilation.

These checks are executed locally and through GitHub Actions.

## Testing evidence

The [verification report](verification-report.md) provides a consolidated
explanation of representative implemented tests, execution procedures,
observed results and outstanding acceptance activities.

The detailed test catalogue, raw results and development records
are retained as supporting evidence.

The tests described here verify TestPilot itself. TestPilot does not
automatically execute the managed test cases stored in the workspace.