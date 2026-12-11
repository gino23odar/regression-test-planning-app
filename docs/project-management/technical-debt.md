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
persistent SQLite storage. Public deployment requires access
protection and HTTPS configuration.

Hosted access and transport security must be verified before
the application is made publicly accessible.

## Quality evaluation

Independent usability evaluation requires a representative
first-time participant. Developer verification alone does not
satisfy the usability acceptance criterion.

Browser compatibility is documented according to the actual
browsers and versions used during verification.

## Reproducibility

Rust dependencies are resolved through Cargo.lock. The
container base image uses a stable image tag.

Recording the resolved container image digest would improve
the reproducibility of the final release.

## Finalisation

The remaining work includes incorporating development feedback,
completing outstanding acceptance activities, preparing the
hosted application, reviewing installation and usage instructions,
and producing the final project submission.