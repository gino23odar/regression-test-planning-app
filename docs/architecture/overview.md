# Architecture overview

Conception v0.3, slide 8: one Rust application, browser over HTTPS in the hosted configuration, with separate web, domain and persistence components and a SQLite file on persistent storage. QA engineers/developers manage requirements, tests and links, review coverage, analyse changes and export a plan; test leads/tutors can review the workflow.

The modular monolith is retained because one workspace does not justify independent services or a separate frontend build. The web layer will coordinate calls to domain logic and persistence; domain algorithms operate on data values and do not depend on HTTP or SQL. Synchronous SQLite work must be run off the async executor. CSV is a downloadable output; no external API or automatic test runner is needed.

PR 01 implements startup/configuration, a web router, shared template, stylesheet and SQLite connection initialization. The domain component and four business tables are not implemented yet; migrations begin in PR 02. The local server binds to 127.0.0.1 by default. Hosted HTTPS, access gate and persistent volume are later work.

See [component mapping](components.md), [UML views](diagrams/) and [technology selection](technology-selection.md).
