# Technology selection

I selected the technology stack based on the application's expected
workload, the single-workspace scope, the available development time
and the need to implement an explainable and verifiable analysis engine.

The following comparisons explain the design choices and their
trade-offs. They are qualitative assessments rather than results from
comparative performance benchmarks.

## Programming language

I selected Rust instead of implementing the application in Python.

Python would have allowed faster initial prototyping, particularly
because of its concise syntax and mature web development ecosystem.
However, Rust provides compile-time type checking, memory safety
without a garbage collector and explicit handling of errors and
optional values.

These properties are useful when implementing requirement validation,
graph traversal, relationship management and deterministic ranking.

Compared with Python, Rust introduces additional development effort
when working with ownership, borrowing and lifetime restrictions.
Compilation also adds a step to the development feedback cycle.

I accepted these disadvantages in exchange for compile-time guarantees
and a standalone compiled application.

Related requirements: NFR-03 and NFR-05.

## HTTP framework and runtime

I selected Axum with Tokio rather than implementing HTTP handling
directly or using a larger integrated application framework.

Axum provides routing, request extraction and middleware support while
allowing the web layer to remain separate from the domain logic.

Tokio provides asynchronous request handling. Because rusqlite uses
blocking database operations, these operations are executed separately
from the asynchronous request executor.

A larger framework could provide more built-in functionality, but
features such as account management and extensive framework-specific
infrastructure are not required by the current project scope.

The selected approach requires some additional implementation of
application-specific validation and coordination, but keeps the
component boundaries explicit.

Related requirements: NFR-02 and NFR-05.

## Presentation layer

I selected Askama with HTML, CSS and JavaScript instead of introducing
a separate React frontend.

A React-based implementation would provide a component-oriented
client-side interface, but would also introduce a separate frontend
build, client-side state management and additional communication
between the frontend and backend.

Most TestPilot interactions consist of forms, tables and analysis
results. These can be implemented using server-rendered HTML without
the additional frontend infrastructure.

Askama provides compile-time template checking and integrates with
the Rust application. JavaScript is used where client-side interaction
provides a clear benefit, particularly for the relationship Atlas,
record filtering and compact navigation.

The trade-off is that more complex interactive behaviour must be
implemented explicitly rather than relying on a frontend framework's
component and state management facilities.

Related requirements: NFR-01, NFR-05 and NFR-06.

## Database

I selected SQLite with rusqlite instead of PostgreSQL.

PostgreSQL would be better suited to an application requiring a
dedicated database server, multiple concurrent writers or a larger
multi-user workload.

TestPilot manages a single workspace and is not expected to receive
a large number of concurrent write requests.

SQLite provides relational constraints, transactions and persistent
file-based storage without requiring another running service.

This simplifies local installation, automated testing and container
deployment. The bundled SQLite library also reduces external runtime
dependencies.

The main trade-off is reduced write concurrency compared with a
client-server database. This is acceptable within the current
single-workspace scope.

Related requirements: NFR-02, NFR-03 and NFR-06.

## Automated testing and code quality

I selected Cargo's integrated testing facilities, rustfmt and Clippy
instead of relying primarily on manual verification.

These tools support repeatable unit and integration tests, consistent
formatting and static analysis within the existing Rust toolchain.

Manual verification remains useful for visual behaviour and usability
but does not provide the same repeatability for checking domain logic
and regression cases.

Related requirement: NFR-05.

## Browser verification

Playwright was originally considered during conception. The implemented
browser verification uses Selenium WebDriver with Python.

Selenium provides browser automation for the locally installed Chrome
and Firefox browsers and allows the verification scripts to interact
with the application through its rendered interface.

HTTP integration tests alone cannot verify the behaviour of the
interactive Atlas, browser navigation, client-side filters or CSV
downloads through the graphical interface.

Compared with Playwright, Selenium requires attention to browser and
WebDriver compatibility. Both tools are suitable for browser testing;
no comparative performance benchmark was performed.

Related requirements: NFR-01 and NFR-06.

## Version control and continuous integration

I selected GitHub, GitHub Projects and GitHub Actions instead of
maintaining development records and verification results exclusively
on the local workstation.

GitHub provides version control, issue tracking, pull requests,
release tags and a Kanban board within the same environment.

GitHub Actions executes the configured checks consistently when
changes are integrated.

The main limitation is reliance on an external service for the
hosted project management and CI infrastructure.

Related requirement: NFR-05.

## Container packaging

I selected Docker and Docker Compose instead of requiring users
to configure the native Rust development environment manually.

The multi-stage container build packages the application into a
runtime image, while Compose documents how the container should
be started and how persistent storage should be configured.

Native installation remains available for development.

Container packaging introduces image build time and requires a
compatible Docker environment, but improves installation consistency
and simplifies demonstration of the application.

Related requirements: NFR-03 and NFR-06.

## Hosting

I selected Railway as the hosting platform to minimise
operational costs.

TestPilot is an academic project and is not expected to receive
significant traffic. Paying for dedicated hosting resources would
therefore be difficult to justify.

Compared with managing a dedicated cloud virtual machine, a managed
container platform reduces the amount of infrastructure maintenance
required.

Railway also avoids the need for a separate database service by
supporting persistent storage for the existing SQLite database.

The disadvantages are resource and usage limits and dependence on
the platform's availability and pricing model.

The application was deployed to Railway with persistent storage, access
protection and HTTPS. Initial resource observations are recorded in the
[hosted deployment record](../development-log/017-hosted-deployment.md).
The subsequent security and persistence results are recorded in the
[final acceptance report](../testing/final-acceptance.md).

Related requirements: NFR-03, NFR-04 and NFR-06.

## Dependency versions

The application declares Axum 0.8, Tokio 1, Askama 0.14 and
rusqlite 0.37.

The exact resolved Rust dependency versions are retained in Cargo.lock.

Technical documentation and framework references are listed in
[references.md](../references.md).
