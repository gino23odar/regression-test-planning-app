# Final release preparation

## Objective

Prepare the stable TestPilot v1.0.0 release for final assessment while
retaining the original application scope and the completed acceptance
evidence.

I completed the release candidate preparation and verification on
15 December 2026 (Lima time). This increment is associated with
GitHub issue #41.

## Implemented changes

I updated the application package version to 1.0.0 and synchronised
the Cargo lockfile, README and changelog. I retained the dependency
versions and did not change the application functionality or database
schema.

I renamed the Docker Compose configuration from `compose.yaml` to
`compose.yml` to follow the assignment's requested file extension.
The configuration and deployment behaviour remain unchanged.

I exported the installation and user manuals from their Markdown
sources to PDF and checked the resulting documents. Both formats
are available in the repository, with links in the README.

## Verification

| Check | Observed result |
|---|---|
| Rust formatting | Passed |
| Clippy with warnings treated as errors | Passed |
| Rust test suite | Passed |
| Locked release compilation | Passed |
| Clean Docker Compose installation | Passed |
| Container health and unprivileged process checks | Passed |
| Demonstration workflow, CSV export and Atlas | Passed |
| Renewed repository credential review | Passed; no leaks reported |
| Installation and user manual PDF review | Passed |
| Release documentation consistency | Passed |

I repeated the automated Rust checks and tested the Docker Compose
installation in a separate verification workspace. The fictional
payment demonstration produced the expected results for requirements,
test cases, coverage, change impact analysis and regression ranking.
I also checked the CSV export and the Atlas.

I repeated the Git history and tracked-file credential review. No
leaks were reported. Active hosted demonstration credentials remain
outside the repository.

The final acceptance results from the previous increment remain
unchanged. The purpose of these release checks was to confirm that
the version and documentation updates had not introduced a
regression.

No unexpected issues were reported during release candidate
verification.

## Remaining release activities

The release candidate is ready for review and merge. I will publish
the annotated v1.0.0 tag and stable GitHub release from the merged
main revision, then confirm the corresponding Railway deployment.

The academic submission archive will be generated from the release
tag. I will compare the nested source archive against the released
Git tree and supply the evaluation credentials separately from the
public repository.

## Related documentation

- [Release specification](../specifications/020-final-release.md)
- [Final acceptance report](../testing/final-acceptance.md)
- [Requirements traceability](../requirements/traceability.md)
- [Installation manual](../manuals/installation.pdf)
- [User manual](../manuals/user-guide.pdf)
- [Project plan](../project-management/project-plan.md)
