# Architecture overview

TestPilot is a modular Rust web application with server-rendered HTML and a local SQLite database. The browser communicates with Axum handlers, which validate input, call the persistence layer on blocking tasks and render responses with Askama. Domain types represent requirements and test cases without dependencies on HTTP or SQL.

The management views support requirements, test cases and their relationships. A shared relationships page creates and removes test associations and directed dependencies. The persistence layer enforces referential integrity and duplicate prevention; endpoint deletion relies on cascading foreign keys rather than manual cleanup in HTTP handlers. The four-table schema is described in the [data model](data-model.md).

Coverage calculation is implemented as a domain function, using a consistent read snapshot from SQLite. The web layer renders the percentage, gaps and outcome counts. Change impact uses a multi-source breadth-first traversal of dependent requirements, with deterministic shortest explanatory paths. Regression planning reuses impact analysis and ranks the distinct linked tests by maximum affected criticality, latest outcome and test code, while identifying impacted coverage gaps. CSV export remains outstanding. The application does not execute managed tests or integrate with external services. Local development binds to loopback by default; hosted HTTPS, access protection and persistent deployment storage remain outstanding.

See [component mapping](components.md), [UML views](diagrams/) and [technology selection](technology-selection.md).
