# dvwrkspc

A planned self-hosted development workspace management server for people and AI agents: **One Task. One Branch. One Workspace.** It aims to provide isolated remote development with standard OpenSSH and VS Code Remote SSH, without a proprietary client or local Docker installation.

The project is at architecture phase: only a Rust Hello World scaffold exists. The capabilities below are plans, not implemented features.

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
