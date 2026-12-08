# dvwrkspc

dvwrkspc is a planned, self-hosted development workspace management server for developers and external AI agents. Its guiding principle is **One Task. One Branch. One Workspace.** The project aims to provide isolated remote development through standard OpenSSH and VS Code Remote SSH, without requiring a proprietary client or a local Docker installation.

The project currently provides an initial Rust server foundation. Workspace management, device enrollment, SSH provisioning, and the management API are planned capabilities; they are not yet implemented.

```mermaid
flowchart LR
    User[Developer / AI agent] --> API[Management server]
    User --> Bastion[OpenSSH bastion]
    API --> DB[(SQLite)]
    API --> Docker[Docker Engine]
    Bastion --> Workspace[Private workspace containers]
    Docker --> Workspace
```

Planned capabilities include device enrollment, SSH key provisioning, workspace lifecycle operations, and an API for external agents. The planned modular monolith uses Rust, embedded SQLite, Docker Compose, Dev Containers, and OpenSSH. Axum and SQLx have been accepted for the initial server foundation. See [architecture](docs/architecture.md), [principles](docs/design-principles.md), [stack](docs/technology-stack.md), [roadmap](ROADMAP.md), and [decisions](docs/adr/README.md).

## License

This project is licensed under the [Apache License 2.0](LICENSE) (SPDX: Apache-2.0). The license permits personal, commercial, enterprise, self-hosted, and managed cloud use, subject to its terms. See the [third-party license review](docs/third-party-licenses.md) and [preliminary license collection](third-party-licenses/README.md) before distributing an artifact.

## Development server

Run `cargo run --locked` from the repository root to start the development server. Configure the server using the following environment variables:

| Variable | Purpose | Default |
| --- | --- | --- |
| `DVWRKSPC_LISTEN` | Listening socket address | `127.0.0.1:3000` |
| `DVWRKSPC_DATABASE_PATH` | SQLite database file | `dvwrkspc.sqlite3` in the working directory |

The database parent directory must exist. The server creates the database file when necessary and applies embedded, versioned migrations before accepting connections. Use persistent storage for the database in a deployment.

`GET /health` returns `ok` when the server responds. It is a liveness check, not a continuous database readiness check. The server does not yet provide authentication or workspace management.

The integration tests verify that a SQLite database and its applied migration record survive a server process restart. This is not a backup or recovery procedure.

## Linux installation from a release archive

Release archives and their publication process have not yet been established. The optional `install.sh` expects an archive named `dvwrkspc-<tag>-<target>.tar.gz`, containing a regular file named `dvwrkspc` at its root. The planned targets are `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`; neither release artifact has been validated. A release must include the project license and applicable third-party license and attribution materials.

Once a release is available, obtain its SHA-256 digest through a trusted channel and run:

```sh
./install.sh --version v1.2.3 --sha256 EXPECTED_SHA256
```

Alternatively, pass a previously downloaded archive with `--archive FILE` instead of `--version`. The installer checks the digest, then installs the binary to `~/.local/bin/dvwrkspc`. Use `--prefix DIRECTORY` to select another location. Existing files are not replaced unless `--force` is supplied. The installer does not verify that a local archive matches the host architecture, configure a service, or install license materials; retain the archive and its notices. A digest obtained from the same compromised source as an archive does not independently establish authenticity.

For a manual installation, verify the same trusted digest before extracting the archive. After inspecting its contents, extract it to a temporary directory and copy the `dvwrkspc` binary to a directory on your `PATH`, retaining the accompanying license and attribution materials. Do not run an archive that fails verification.
