# Final documentation and assessment preparation

## Objective

Prepare the installation and user documentation for the implemented
TestPilot application, reconcile the current repository documentation
with the observed final acceptance results and record the project
reflection before the final release.

## Scope

- Installation and run manual for the source distribution, Docker Compose
  and native Rust installation.
- User manual for local and hosted access, the full workspace workflow,
  the read-only Atlas, analysis and CSV export.
- Reconciliation of current project, architecture and verification
  documentation with the completed hosted and acceptance increments.
- Confirmation of the independent usability procedure and hosted
  demonstration baseline.
- Project reflection, limitations and remaining release activities.
- Documentation walkthrough and standard Rust verification.

## Acceptance criteria

| ID | Acceptance criterion |
|---|---|
| DOC-AC-01 | Installation instructions describe a reproducible clean installation, seed behavior, startup, health check, persistence and safe shutdown. |
| DOC-AC-02 | The user manual covers all eight functional requirements and the Atlas, uses actual interface labels and describes the expected R01 demonstration results. |
| DOC-AC-03 | Hosted instructions identify the HTTPS endpoint, shared access protection and the procedure for providing credentials separately. No active credentials are included. |
| DOC-AC-04 | Current documentation reflects completed implementation and acceptance activities; historical evidence and original requirements remain intact. |
| DOC-AC-05 | The confirmed usability procedure and hosted workspace state are recorded; the timing results and remaining limitations are retained without altering the acceptance criteria. |
| DOC-AC-06 | The project reflection explains methodology, design decisions, feedback, verification, limitations and lessons learned. |
| DOC-AC-07 | Documentation links and commands are reviewed, the documented workflow is checked against the application and standard Rust checks pass. |

## Related requirements

FR-01 through FR-08; NFR-01 through NFR-06.

## Out of scope

Application functionality changes, database migrations, changes to
acceptance thresholds, publication of the stable release and creation
of the final academic submission archive.
