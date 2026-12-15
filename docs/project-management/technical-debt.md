# Known limitations and remaining work

The development baseline implements the functional scope defined
during conception. The following limitations describe the current
application and the remaining acceptance activities.

## Application scope

The application manages a single project workspace. It does not
provide individual user accounts, collaborative editing, external
test management integrations or automated test execution.

Test cases retain the latest manually recorded outcome rather
than a complete execution history.

These limitations follow the original project scope and are not
considered missing functional requirements.

## Deployment

The application includes a local container configuration and
persistent SQLite storage. The Railway deployment uses HTTPS,
shared demonstration credentials and request origin validation.
The final hosted security and restart checks passed.

The hosted workspace uses one shared account and is not intended
for multi-user production use. Availability depends on Railway
and the available hosting allowance. I will monitor the service
throughout the evaluation period.

## Quality evaluation

The final automated checks passed: 112 Rust tests, static analysis,
the release build, the specified performance benchmark and local
and hosted restart comparisons. The Google Chrome and Firefox
core browser scenarios also passed.

Three representative QA engineers completed the regression planning
and CSV export task in 58, 94 and 141 seconds. Two met the original
120-second target. The junior participant exceeded the target by
21 seconds, indicating an opportunity to investigate improvements
to onboarding and discoverability. The small sample does not
support general conclusions about all users. All three participants
were confirmed to be first-time users, completed independently and
consented to anonymised recording. NFR-01 passed within the
verified scope.

The accessible-name inspection identified no unnamed controls in
the sampled interface states. This is not an exhaustive accessibility
audit. Browser compatibility is limited to the documented environments.
The local performance benchmark does not measure concurrent-user
capacity or hosted network latency.

Further usability evaluation, broader accessibility testing and
concurrent load testing would improve the quality assessment.
The original acceptance targets remain unchanged.

See the [final acceptance report](../testing/final-acceptance.md).

## Reproducibility

Rust dependencies are resolved through Cargo.lock. The
container base image uses a stable image tag.

Recording the resolved container image digest would improve
the reproducibility of the final release.

## Finalisation

The development feedback corrections, hosted deployment and final
verification activities have been addressed. The final status is
recorded in the [traceability matrix](../requirements/traceability.md).

The [installation manual](../manuals/installation.md),
[user manual](../manuals/user-guide.md) and [project reflection](reflection.md)
describe the implemented application and its limitations. The remaining
finalisation work concerns checking the packaged source and documents,
preparing the final submission and publishing the stable release.
I will also verify continued access to the hosted demonstration before
submission.

The existing limitations are retained rather than extending the
functional scope during the finalisation phase.
