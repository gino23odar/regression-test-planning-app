# Architecture overview

TestPilot is a modular monolith with a browser interface and a local SQLite file. The hosted configuration will use HTTPS, access protection and persistent storage. QA engineers and developers manage requirements and tests and use the planned analytical workflow; test leads can review the output.

The application currently provides both management workflows. Axum routes accept form data and invoke domain validation. Repositories execute parameterised SQL on short-lived connections inside Tokio blocking tasks. Askama renders HTML responses. The two web modules share the database task boundary and response/error helpers. Domain types and status rules remain independent of the web and storage libraries.

The planned analysis logic will operate on requirement, dependency and test data without coupling to HTTP or SQL. CSV is a downloadable output; no external API or automated test runner is required. The local server binds to 127.0.0.1 by default.

See the [data model](data-model.md), [component mapping](components.md), [UML views](diagrams/) and [technology selection](technology-selection.md).
