# Final release and submission preparation

## Objective

Prepare the stable TestPilot release and the final academic portfolio
submission after completing functional development, hosted deployment,
final acceptance and documentation verification.

The final release must identify the exact version of the application
that can be evaluated locally and through the hosted demonstration.

## Scope

- Set the application release version to 1.0.0 and synchronize the
  Cargo package metadata, lockfile, README and changelog.
- Retain the existing application behavior, dependency versions,
  database schema, original requirements and historical evidence.
- Provide the Docker Compose configuration using the .yml extension
  specified in the assignment.
- Include PDF copies of the completed installation and user manuals.
- Verify the release candidate, documentation, repository content
  and demonstration workflow.
- Merge the verified candidate and tag the final main revision.
- Confirm the hosted application is deployed from that revision.
- Prepare the academic abstract, separate access file and submission
  archives using the assignment's required folder structure.

## Acceptance criteria

| ID | Acceptance criterion |
|---|---|
| REL-FIN-01 | Application version, lockfile and release documentation identify v1.0.0 consistently. |
| REL-FIN-02 | The repository includes the Docker Compose configuration and PDF installation and user manuals corresponding to the release. |
| REL-FIN-03 | Formatting, Clippy, Rust tests and locked release build pass; a local container installation and demonstration workflow pass. |
| REL-FIN-04 | Repository files and available Git history are reviewed for credentials; active demonstration credentials remain outside the public repository. |
| REL-FIN-05 | A GitHub release tag identifies the verified merged main commit and the hosted application is checked after deployment. |
| REL-FIN-06 | The submitted inner source ZIP contains the same tracked paths and file contents as the released Git commit. |
| REL-FIN-07 | The outer ZIP follows the four-directory structure required by the assignment; the phase 1 and 2 results, two-page abstract and private access TXT are prepared for final submission. |

## Verification

Reuse the established automated checks and the documented fictional
payment workflow. Do not replace historical acceptance results with
release checks or record a result until the corresponding procedure
has been carried out.

Record the release candidate verification in the development log.
After merging, verify the tagged commit, published release, hosted
application and generated submission archives before uploading the
portfolio. The repository and source archive must not be modified
after final submission.

## Related documentation

- [Final acceptance specification](018-final-acceptance.md)
- [Final documentation specification](019-final-documentation.md)
- [Final acceptance report](../testing/final-acceptance.md)
- [Installation manual](../manuals/installation.md)
- [User manual](../manuals/user-guide.md)

## Out of scope

Additional business functionality, architecture changes and changes
to the original acceptance criteria.
