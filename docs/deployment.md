# Container deployment preparation

The container is a local development configuration, not an authorised public deployment. It uses a Rust build stage and a Debian runtime, an unprivileged process and a named volume for SQLite. The host port is bound to loopback. The Rust base image tracks the stable Bookworm tag; the resolved image digest should be recorded for final release reproducibility.

```sh
docker compose build
docker compose run --rm testpilot --seed-demo
docker compose up -d
curl -f http://127.0.0.1:8080/health
docker compose down
docker compose up -d
curl -f http://127.0.0.1:8080/coverage
docker compose down
```

The named volume remains after `down`. Removing it with `down -v` deletes the workspace. `TESTPILOT_PORT` can override the host port. Existing native databases are not mounted or modified. The container configuration has not yet been verified on a clean clone. Public hosting requires a verified HTTPS reverse proxy and access gate for all protected routes, with credentials configured outside Git. Do not expose the development port publicly. Record actual environment versions and results during verification.
