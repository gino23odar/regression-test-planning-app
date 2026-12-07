# Technology selection

The choice is based on the single-workspace workload and the need for explainable, verifiable logic. These are implementation decisions, separate from quality requirements.

| Technology | Why selected for TestPilot | Alternatives/trade-off | Related quality |
|---|---|---|---|
| Rust | Static typing and memory safety support reliable domain modelling and a standalone server. | Python could reduce initial development effort; Rust has a learning/compile-time cost. | NFR-03,05 |
| Axum / Tokio | Small HTTP routing layer and async runtime; supports separating blocking database tasks. | Larger full-stack frameworks add features not required here. | NFR-02,05 |
| Askama / HTML / CSS | Compile-time templates and server-rendered forms avoid a separate frontend build. HTML output is escaped by default. | React would require extra client state and build tooling. | NFR-01,05,06 |
| SQLite / rusqlite | Local file storage, transactions and relational constraints suit modest single-workspace load; bundled library simplifies installation. | PostgreSQL adds a database server; direct SQL requires deliberate migrations and validation. | NFR-02,03,06 |
| Cargo / rustfmt / Clippy | Repeatable dependency resolution, compilation, tests and consistent code checks. | Manual checking is less repeatable. | NFR-05 |
| Playwright (planned) | Browser-level verification of real user flows in Chrome and Firefox. | HTTP tests alone do not test browser interactions. | NFR-01,06 |
| GitHub / GitHub Actions | PR review, issues, Kanban, version tags and repeatable verification. | Manual local-only records are harder to trace. | NFR-05 |
| Docker Compose (planned) | Repeatable build/start and persistent data configuration. | Manual host installation is less reproducible. | NFR-03,06 |
| HTTPS / shared access gate (planned) | Protect hosted demonstration traffic and restrict public modifications without full account management. | Full account system exceeds scope. | NFR-04 |

The foundation declares Axum 0.8, Askama 0.14, rusqlite 0.37 and Tokio 1. Exact resolved versions belong to the dependency lockfile. References: [links](../references.md).
