# dvwrkspc

A planned self-hosted development workspace management server for people and AI agents: **One Task. One Branch. One Workspace.** It aims to provide isolated remote development with standard OpenSSH and VS Code Remote SSH, without a proprietary client or local Docker installation.

The project is building its initial Rust server foundation. The workspace management capabilities below are planned, not implemented features.

```mermaid
flowchart LR
    User[Developer / AI agent] --> API[Management server]
    User --> Bastion[OpenSSH bastion]
    API --> DB[(SQLite)]
    API --> Docker[Docker Engine]
    Bastion --> Workspace[Private workspace containers]
    Docker --> Workspace
```

Planned capabilities include device enrollment, SSH key provisioning, workspace lifecycle operations, and an API for external agents. The planned modular monolith uses Rust, embedded SQLite, Docker Compose, Dev Containers and OpenSSH; framework choices remain proposals. See [architecture](docs/architecture.md), [principles](docs/design-principles.md), [stack](docs/technology-stack.md), [roadmap](ROADMAP.md), and [decisions](docs/adr/README.md).

## License

Licensed under the [Apache License 2.0](LICENSE) (SPDX: Apache-2.0). Personal, commercial, enterprise, self-hosted and managed cloud use are permitted under its terms.

## Development server

Run `cargo run --locked` to start the development server. `DVWRKSPC_LISTEN` sets the listening socket address (default `127.0.0.1:3000`); `DVWRKSPC_DATABASE_PATH` sets the SQLite file path (default `dvwrkspc.sqlite3` in the working directory). The parent directory must exist. The server creates the file if necessary and applies embedded versioned migrations before listening. Store the database on persistent storage for deployment.

`GET /health` returns `ok` when the server responds. It is a liveness check, not a continuous database readiness check. The server does not yet provide authentication or workspace management.

The integration tests verify that a SQLite database and its applied migration record survive a server process restart. This is not a backup or recovery procedure.
