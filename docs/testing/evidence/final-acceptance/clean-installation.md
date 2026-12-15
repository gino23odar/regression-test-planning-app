# Clean installation verification

Date: 15 December 2026  
Requirement: NFR-06 (TC-028)  
Acceptance criterion: FIN-AC-10

## Environment

I tested the supplied Docker Compose installation from a separate
repository checkout under /tmp, using a new Compose project and volume.
This avoided reusing the existing development database or modifying the
hosted workspace.

| Item | Observed value |
|---|---|
| Repository revision | `6ac53460b2f71b8ed3883b0a66e2aa477b085f70` |
| Architecture | x86_64 |
| Docker | 29.1.2 (build 890dcca) |
| Docker Compose | v5.0.0 |
| Compose project | `testpilot-pr18-clean` |
| Local address | `http://127.0.0.1:8082` |
| Container image platform | linux/amd64 |

## Procedure and results

| Check | Observed result | Status |
|---|---|---|
| Build from clean checkout without build cache | Build completed in 47.8 s, including the locked Rust release build. | Pass |
| Initialize a new database with demo data | Compose created a new volume; the seed command reported `Demo workspace created.` | Pass |
| Start the service | The container started and mapped host port 8082 to container port 8080. | Pass |
| Request the health endpoint | HTTP 200 OK. | Pass |
| Inspect application startup | Log reported the server listening on `0.0.0.0:8080` inside the container. | Pass |
| Check the running process user | Startup log and the container's `id` command reported UID 10001 (testpilot). | Pass |
| Remove the isolated installation | The Compose container and its dedicated volume were removed successfully. | Pass |

The build produced an 83.8 MB image.

## Reproduction

From a fresh checkout of the tested revision:

```bash
docker compose -p testpilot-pr18-clean build --no-cache
docker compose -p testpilot-pr18-clean run --rm testpilot --seed-demo
TESTPILOT_PORT=8082 docker compose -p testpilot-pr18-clean up -d
curl -i http://127.0.0.1:8082/health
docker compose -p testpilot-pr18-clean ps
docker compose -p testpilot-pr18-clean logs testpilot
docker compose -p testpilot-pr18-clean exec testpilot id
docker compose -p testpilot-pr18-clean images
```

For the disposable test installation only, remove its container and
volume after verification:

```bash
docker compose -p testpilot-pr18-clean down -v
```

## Conclusion

FIN-AC-10 passed. I was able to build, seed and start TestPilot using the
provided configuration without relying on the existing development
workspace. The service responded successfully and ran as a non-root user.

This exercise documents installation on the tested Docker environment.
It does not constitute independent verification on other operating
systems or CPU architectures. Browser compatibility and persistence
across application restarts are recorded separately in
[browsers.json](browsers.json), [quality.json](quality.json) and the
hosted restart evidence in this directory.
