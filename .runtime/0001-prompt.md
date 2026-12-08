# Project Initialization: dvwrkspc

Act as a senior Rust software architect and open-source project maintainer.

## Repository

- Project name: dvwrkspc
- Repository: https://github.com/agusramdan/dvwrkspc
- Default branch: main

## Objective

Initialize the documentation and architectural foundation for a lightweight, self-hosted Development Workspace Management Server.

The project has already undergone architectural discussions. Treat the confirmed decisions below as project requirements.

## Product Vision

Build a centralized workspace management server for human developers and AI coding agents.

The primary workflow is:

**One Task. One Branch. One Workspace.**

Developers should be able to access remote development environments using standard OpenSSH clients and VS Code Remote SSH without installing Docker locally or requiring a proprietary client application.

## Confirmed Architectural Decisions

### 1. Programming Language and Architecture

- Use Rust as the primary programming language.
- Start with a modular monolith.
- Avoid premature microservices.
- Prefer simple, maintainable implementations.
- Reuse existing software instead of reinventing infrastructure components.

### 2. Management Database

Version 1:

- Use embedded SQLite.
- Do not require an external database server.
- Persist database files using a Docker volume.
- Keep deployment and development simple.

Version 2:

- Introduce PostgreSQL support.
- Keep business logic sufficiently independent of database-specific implementations.
- Do not implement PostgreSQL support prematurely.

### 3. Deployment

Version 1 should target a single-container management server.

The management container may contain:

- Rust management server.
- Web management portal.
- Embedded SQLite.
- Existing OpenSSH Bastion.
- Required Git, Docker, and Dev Container tooling.

Workspace containers are separate from the management container.

The host's existing SSH server must remain independent and unaffected.

### 4. SSH Bastion

- Reuse the existing OpenSSH Server implementation.
- Do not implement a custom SSH protocol or SSH server.
- Support standard SSH ProxyJump.
- Use a configurable public SSH port, such as 2222.
- Keep workspace SSH endpoints private.
- Enforce workspace-specific forwarding permissions.
- Support native OpenSSH clients and VS Code Remote SSH.
- Persist SSH host identities across container restarts.

### 5. Device Enrollment

Implement centralized device registration and SSH public key management.

The intended capabilities include:

- Register devices.
- Register existing or newly generated SSH public keys.
- Verify possession of the corresponding private key.
- Associate devices with authenticated users.
- Manage device status and access permissions.
- Revoke device access.
- Maintain enrollment and access audit records.

Private SSH keys must remain on client devices.

Device enrollment must never require uploading private SSH keys.

### 6. SSH Public Key Provisioning

The management server should manage SSH public key provisioning for:

- OpenSSH Bastion.
- Authorized development workspaces.

Provisioning must follow workspace access policies.

Support adding and revoking device access without rebuilding workspace containers.

Distinguish between preventing new SSH connections and terminating already established sessions.

Prefer existing OpenSSH mechanisms:

- AuthorizedKeysFile.
- AuthorizedKeysCommand, if needed.
- PermitOpen and per-key forwarding restrictions.

Start with the simplest secure implementation.

### 7. Clientless by Default

A custom client application must not be required.

Required client components should be limited to standard tools appropriate to the user's workflow:

- OpenSSH Client.
- Web browser for management and enrollment.
- VS Code Desktop and Remote SSH extension for VS Code users.

The following components are optional conveniences:

- PowerShell bootstrap script.
- Bash bootstrap script.
- Custom Rust CLI.
- Custom VS Code extension.

Every automated client setup workflow must have a documented manual equivalent.

Manual setup is a first-class supported workflow.

### 8. Workspace Management

Use existing infrastructure:

- Docker Engine.
- Docker Compose.
- Dev Container Specification.
- Official Dev Container CLI.
- Git.

Support workspace lifecycle operations:

- Create.
- Start.
- Stop.
- Restart.
- Delete.
- Inspect.
- List.

A workspace may contain multiple containers.

The reference use case is an Odoo development environment containing:

1. Development container:
   - OpenSSH Server.
   - Git.
   - Development tools.
   - VS Code Remote SSH compatibility.
   - Optional AI coding agents.

2. Application container:
   - Odoo application.
   - Application testing environment.

3. Database container:
   - PostgreSQL.

This three-container model is a reference example, not a mandatory structure for every project.

Workspace topology must be defined by project configuration.

The embedded SQLite management database is independent of application databases inside workspaces.

### 9. Git Integration

The recommended workflow associates a development task with a Git branch and an isolated workspace.

Support independent development activities without dependency or runtime conflicts.

The final choice between Git worktree and independent repository clones has not yet been decided.

Document the alternatives without prematurely selecting one.

### 10. AI Agent Integration

The management server should expose APIs suitable for external AI coding agents.

Potential integrations include:

- Hermes.
- Codex CLI.
- Other external coding agents.

AI agents are consumers of the workspace management API.

They must not become mandatory dependencies of the core server.

Development workspaces must not receive unrestricted access to the host Docker socket.

### 11. HTTP Application Access

Future workspace management may include HTTP/HTTPS access to application containers.

Consider wildcard subdomains and existing reverse proxies such as Traefik.

This is an optional capability, not a mandatory dependency for the initial release.

### 12. Security

Treat security as a core architectural requirement.

Document the following:

- SSH private keys remain on client devices.
- Device enrollment requires authentication and proof of key ownership.
- Workspace access is explicitly authorized.
- SSH forwarding destinations are restricted.
- Workspace network isolation is enforced.
- Management services are protected from workspace containers.
- Docker socket access is highly privileged.
- Host SSH administration is independent of workspace SSH access.
- Access revocation is supported.
- SSH host key verification is required.
- Audit logging is supported.
- Production readiness requires security validation.

Do not claim that security features are implemented until they have been implemented and tested.

## Proposed Technology Stack

The following are recommendations, not immutable requirements:

| Component | Proposed Technology |
|---|---|
| Language | Rust |
| HTTP Framework | Axum |
| Async Runtime | Tokio |
| Database Access | SQLx |
| V1 Database | SQLite |
| V2 Database | PostgreSQL |
| Serialization | Serde |
| Logging | Tracing |
| Docker Integration | Bollard and/or Docker CLI |
| SSH Key Processing | ssh-key |
| SSH Bastion | OpenSSH |
| Web UI | Askama + HTMX |
| API Documentation | Utoipa |
| Optional Reverse Proxy | Traefik |
| Optional CLI | Clap |

Evaluate these choices when implementation begins.

Avoid introducing dependencies without a concrete requirement.

## Design Principles

- Lightweight by Design.
- Self-Hosted First.
- Clientless by Default.
- Manual First, Automation Second.
- API First.
- Open Standards.
- Existing Infrastructure First.
- Isolated Workspaces.
- AI Agent Ready.
- Minimal Dependencies.
- Start Simple, Scale Later.
- Security by Design.

## Phase 0 Deliverables

Inspect the current repository before making changes.

Create or update the following documentation structure:

```text
dvwrkspc/
├── README.md
├── AGENTS.md
├── ROADMAP.md
├── SECURITY.md
├── CONTRIBUTING.md
└── docs/
    ├── architecture.md
    ├── design-principles.md
    ├── technology-stack.md
    ├── workspace-model.md
    ├── workspace-lifecycle.md
    ├── device-enrollment.md
    ├── ssh-bastion.md
    ├── ssh-key-provisioning.md
    ├── client-setup.md
    ├── deployment.md
    ├── ai-agent-integration.md
    └── adr/
        ├── README.md
        ├── 0001-use-rust.md
        ├── 0002-embedded-sqlite.md
        ├── 0003-reuse-openssh.md
        ├── 0004-clientless-by-default.md
        ├── 0005-single-container-deployment.md
        ├── 0006-modular-monolith.md
        └── 0007-devcontainer-and-docker-compose.md
```

### README.md

Keep the README concise and focused on:

- Product vision.
- Motivation.
- Planned capabilities.
- High-level architecture.
- Design principles.
- Technology stack.
- Project status.
- Links to detailed documentation.

Use Mermaid diagrams where appropriate.

Do not advertise planned capabilities as implemented features.

### AGENTS.md

Create persistent repository-level instructions for future AI coding agents.

Include:

- Project objectives.
- Confirmed architectural decisions.
- Development conventions.
- Security requirements.
- Documentation requirements.
- Testing expectations.
- Rules for introducing dependencies.
- Rules for modifying architectural decisions.
- Instructions to read relevant ADRs before implementing features.
- Instructions to avoid overengineering and premature abstractions.
- Instructions to preserve manual client workflows.
- Instructions to distinguish confirmed requirements from proposals.

### Architecture Decision Records

Each ADR should include:

- Title.
- Status.
- Context.
- Decision.
- Rationale.
- Consequences.
- Alternatives considered.

Use Accepted status only for confirmed architectural decisions.

Use Proposed status for unresolved decisions.

### ROADMAP.md

Organize the roadmap into:

- Phase 0: Documentation and architecture.
- Phase 1: Rust server foundation.
- Phase 2: Authentication and device enrollment.
- Phase 3: SSH access and public key provisioning.
- Phase 4: Workspace lifecycle management.
- Phase 5: Web management and developer experience.
- Phase 6: AI agent integration.
- Phase 7: PostgreSQL and scalability.

Include acceptance criteria for each phase.

## Unresolved Decisions

Do not silently finalize the following:

- Project license.
- Authentication provider and user authentication model.
- Final frontend implementation.
- Git worktree versus independent clones.
- Workspace network isolation implementation.
- SSH host key trust distribution.
- Background job management.
- Docker access security model.
- Exact SSH authorization implementation.
- External reverse proxy integration.
- Multi-host orchestration.

Document these as open architectural questions.

## Non-Goals

Do not:

- Implement a custom SSH server.
- Build a proprietary mandatory client.
- Replace Docker, Docker Compose, Git, or Dev Container CLI.
- Introduce Kubernetes as a mandatory dependency.
- Introduce PostgreSQL as a mandatory V1 dependency.
- Implement distributed orchestration in V1.
- Create unnecessary microservices.
- Implement speculative abstractions.
- Add AI agents as mandatory core dependencies.

## Execution Instructions

1. Inspect the repository and existing files.
2. Preserve existing user changes.
3. Review these requirements.
4. Create the Phase 0 documentation.
5. Cross-check documentation for architectural consistency.
6. Validate relative documentation links and Mermaid diagrams where possible.
7. Review the resulting changes.
8. Report unresolved decisions, assumptions, and validation limitations.

Use English for repository documentation.

Do not implement the Rust application during this phase.

Do not choose a license without maintainer approval.

Do not push changes or merge branches without explicit approval.

## Expected Final Report

Provide:

- Summary of completed work.
- Files created or modified.
- Confirmed architectural decisions.
- Remaining architectural questions.
- Validation results.
- Assumptions and limitations.
- Recommended next implementation phase.

The goal is to establish a reliable architectural foundation that future developers and AI coding agents can follow consistently.