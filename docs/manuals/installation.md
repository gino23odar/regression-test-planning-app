# TestPilot - Installation and run manual

Phase 3  Installation and run manual

This manual explains how to access the hosted demonstration or run an independent local installation from the supplied source. Docker Compose is the recommended local route. Use the repository source corresponding to the submitted release; the source archive supplied with the assessment already contains that version.

## 1. Installation using Docker Compose

### Requirements

- Git, Docker Engine (or Docker Desktop) and Docker Compose v2.
- An available local TCP port (8080 by default), disk space for the container image and database, and an internet connection for the initial build.
- A web browser. No separate database server, Node.js installation or frontend build is needed.

Check that Docker is running and the required commands are available:

```sh
git --version
docker --version
docker compose version
```

### Obtain and build the application

If you received the release source archive, extract it and open a terminal in the directory containing `compose.yaml`; skip the clone commands. Otherwise clone the repository. For a version-specific installation, use the source archive of the matching published release rather than an older development tag.

```sh
git clone https://github.com/gino23odar/regression-test-planning-app.git
cd regression-test-planning-app
docker compose build
```

The supplied `Dockerfile` compiles the Rust application using the locked dependency versions. The Compose configuration maps the web service to the local host and stores SQLite data in a named volume.

### Initialise and start

To evaluate TestPilot with fictional payment-workflow records, initialise the demonstration workspace before starting the service:

```sh
docker compose run --rm testpilot --seed-demo
docker compose up -d
```

Omit the first command if an empty workspace is preferred. The seed command exits after initialization and does not overwrite a nonempty workspace.

Open **http://127.0.0.1:8080** in a browser. Use the Overview page to confirm that the application has started. The user manual explains the demonstration workflow.

## 2. Running directly with Rust

### Prerequisites and setup

Install stable Rust with Cargo, Git and a compatible C compiler. On Ubuntu, install the native build dependencies:

```sh
sudo apt update
sudo apt install build-essential pkg-config git
rustup component add rustfmt clippy
rustc --version
cargo --version
```

The `rustup` command assumes Rust was installed using rustup. See https://rustup.rs/ for Rust installation. SQLite is bundled through rusqlite.

From the checked-out repository, start the application:

```sh
cargo run --locked
```

The default database is initialized automatically. Open http://127.0.0.1:8080 and stop the server with Ctrl+C.

### Separate demonstration database

```sh
TESTPILOT_DB=data/demo.db cargo run --locked -- --seed-demo
TESTPILOT_DB=data/demo.db cargo run --locked
```

This uses a separate database from the normal workspace. These commands use a POSIX shell, as on Ubuntu or WSL. Run them from the project root.

### Configuration

| Setting | Default / purpose |
|---|---|
| `TESTPILOT_ADDR` | `127.0.0.1:8080` for a native run; container binds to `0.0.0.0:8080`. |
| `TESTPILOT_DB` | `data/testpilot.db` for a native run; `/app/data/testpilot.db` in the container. |
| `TESTPILOT_PORT` | Host-side Compose port, default `8080`. |
| `TESTPILOT_AUTH_REQUIRED` | `0` locally; `1` required on Railway. |
| `TESTPILOT_DEMO_USER` | Required when authentication is enabled; printable ASCII without spaces or colons. |
| `TESTPILOT_DEMO_PASSWORD` | Required when authentication is enabled; at least 24 printable ASCII characters without whitespace. |
| `TESTPILOT_PUBLIC_ORIGIN` | Exact scheme, host and optional port; no trailing slash. HTTPS required for Railway. |
| `TESTPILOT_SEED_DEMO` | Container-only startup seeding option; defaults to `0`. |

The native application reads its settings from the process environment; `.env.example` documents them. Relative database paths are resolved from the working directory. The application does not automatically load `.env` files. The supplied Compose service does not pass arbitrary host environment variables into the container; `TESTPILOT_PORT` is used to interpolate the host port. The Compose host port remains bound to loopback. To use a different host port:

```sh
TESTPILOT_PORT=8081 docker compose up -d
```

Open http://127.0.0.1:8081 in that case.

## 3. Operation and troubleshooting

### Check, restart and stop

```sh
docker compose ps
docker compose logs testpilot
curl -f http://127.0.0.1:8080/health
docker compose restart testpilot
docker compose down
```

Use the same `TESTPILOT_PORT` when checking or operating a non-default Compose installation. The health endpoint returns `ok` when the process is responding; it is not a full database readiness check. Use the Overview page to check workspace access. Normal `docker compose down` retains the named volume. Do not use `docker compose down -v` unless intentionally removing the workspace. Do not commit runtime database files to GitHub.

### Common problems

| Symptom | Action |
|---|---|
| Port already in use | Stop the other service or select `TESTPILOT_PORT=8081` and use that port in the browser. |
| Docker unavailable | Start Docker and confirm `docker compose version` works. |
| Build fails | Inspect build output; check internet connectivity and toolchain prerequisites. |
| Database cannot be opened | Check the configured path, writable parent directory and volume permissions. |
| Empty workspace | Seed the intended empty database or enter records manually. Existing nonempty data is preserved. |
| Atlas does not render | Enable JavaScript or use Relationships for a non-graph view. Large graphs can use the text fallback. |

### Developer verification (optional)

From the repository root, with the Rust development tools installed:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --locked --release
```

## 4. Hosted demonstration

Open [TestPilot on Railway](https://web-based-req-and-trace-risk-based-reg-plan.up.railway.app) in Google Chrome or Firefox. The browser displays an HTTP Basic Authentication prompt. Use the shared demonstration credentials supplied privately with the assessment. No installation is required.

The hosted instance uses a single Railway service and persistent SQLite storage. The application listens on `0.0.0.0:8080` inside the container, while Railway provides public HTTPS. The application runs as UID 10001. Railway was selected to avoid unnecessary hosting expenditure for an academic application with low anticipated traffic.

If the first request is slow, allow time for the service to start. If a request returns HTTP 401, verify the shared demonstration credentials. If a modification returns HTTP 403, open the canonical HTTPS URL directly and retry from its own interface. If the service is unavailable, use the local installation procedure. Do not disable authentication to troubleshoot the hosted workspace.

For administrative configuration, see [deployment documentation](../deployment.md). Actual credentials must be stored outside the public repository. The shared demo is not an individual account system.

## 5. Verification environment

During final acceptance, a clean x86_64 installation was verified using Docker 29.1.2 and Docker Compose v5.0.0. The core browser scenarios passed in Google Chrome 159.0.8154.58 and Firefox 158.0. These are the recorded verification environments, not an exhaustive compatibility claim. See the [final acceptance report](../testing/final-acceptance.md).

For the workflow after installation, use the [user manual](user-guide.md).

Repository: https://github.com/gino23odar/regression-test-planning-app
