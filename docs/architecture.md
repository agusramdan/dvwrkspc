# System Architecture — dvwrkspc

## 1. Purpose

This document defines the system architecture of dvwrkspc.

It describes how the product intent and requirements are translated into system components, responsibilities, integration boundaries, deployment models, and operational workflows.

Related documents:

- [Project Intent](../INTENT.md)
- [Product Requirements](requirements.md)
- Architecture Decision Records (ADR)

This document describes the target architecture, not the current implementation status.

## 2. Architectural Goals

The architecture must support:

- Lightweight self-hosted deployment.
- Isolated and reproducible development workspaces.
- Centralized workspace lifecycle management.
- Centralized device enrollment and SSH access management.
- Native SSH and VS Code Remote SSH connectivity.
- Programmatic access for external AI coding agents.
- Minimal mandatory infrastructure dependencies.
- Incremental evolution without premature distributed architecture.

The primary development workflow is:

**One Task. One Branch. One Workspace.**

## 3. Architecture Principles

### 3.1. Modular Monolith First

The initial management server should be implemented as a Rust modular monolith.

Business capabilities are organized into modules with explicit responsibilities.

Modules should not become independently deployed services unless justified by validated operational requirements.

### 3.2. Separation of Responsibilities

The system is divided into three logical planes:

- Control Plane.
- Access Plane.
- Execution Plane.

Logical separation does not require separate deployment units.

### 3.3. Existing Infrastructure First

The platform integrates existing infrastructure components instead of reimplementing their functionality.

These components include:

- OpenSSH.
- Docker Engine.
- Docker Compose.
- Dev Container tooling.
- Git.

### 3.4. Manual First, Automation Second

Essential client workflows must remain accessible through standard tools and documented manual procedures.

Optional client automation must not become a mandatory dependency.

### 3.5. Security by Design

Authentication, authorization, workspace isolation, credential protection, and auditing are fundamental architectural concerns.

Security boundaries must be explicit and validated through testing.

### 3.6. Incremental Evolution

Version 1 prioritizes a single-server deployment.

Future scalability requirements must not introduce unnecessary complexity into the initial implementation.

## 4. System Context

```mermaid
flowchart LR
    Developer[Developer]
    Admin[Administrator]
    Agent[External AI Agent]
    GitRemote[Git Repository]

    subgraph Platform["dvwrkspc Platform"]
        Control[Control Plane]
        Access[Access Plane]
        Execution[Execution Plane]
    end

    Runtime[Docker Engine]
    Workspace[Development Workspace]

    Developer -->|HTTPS Management| Control
    Admin -->|HTTPS Management| Control
    Agent -->|Management API| Control
    Developer -->|SSH ProxyJump| Access
    Agent -->|Authorized SSH Access| Access

    Control --> Access
    Control --> Execution
    Execution --> GitRemote
    Execution --> Runtime
    Runtime --> Workspace
    Access -->|SSH| Workspace
```

External actors interact with the platform through documented management interfaces and standard SSH connectivity.

The platform manages development environments but does not replace the developer's IDE, Git hosting provider, or AI coding agent.

## 5. Control Plane

The Control Plane is responsible for management operations, business rules, authorization, and persistent management state.

It is implemented primarily in Rust.

### 5.1. Management Interface

Responsibilities:

- Expose management APIs.
- Validate incoming requests.
- Authenticate callers.
- Enforce operation-level authorization.
- Return operation results and status information.
- Provide a web-based management interface.

The web interface and external automation should use the same underlying application services.

### 5.2. Identity Management

Responsibilities:

- Manage user identities.
- Authenticate users and external actors.
- Manage account status.
- Associate identities with devices and permissions.
- Support administrative authorization.

The authentication provider and detailed identity model remain open architectural decisions.

### 5.3. Device Management

Responsibilities:

- Register client devices.
- Associate devices with authenticated users.
- Manage SSH public key registration.
- Verify possession of registered keys.
- Manage enrollment and revocation state.

The platform must not require client SSH private keys to be uploaded.

### 5.4. Project Management

Responsibilities:

- Maintain project definitions.
- Associate projects with Git repositories.
- Associate projects with development environment configurations.
- Maintain project-specific settings.
- Define supported workspace configurations.

### 5.5. Workspace Management

Responsibilities:

- Create workspace records.
- Associate workspaces with projects and Git branches.
- Manage workspace lifecycle operations.
- Maintain desired and observed workspace state.
- Coordinate Git and container provisioning.
- Coordinate access provisioning.
- Reconcile workspace state after service restarts.

### 5.6. Authorization

Responsibilities:

- Evaluate user, device, and agent permissions.
- Enforce workspace access policies.
- Enforce management operation permissions.
- Determine authorized SSH identities.
- Prevent unauthorized access by default.

Authorization decisions must be enforced by both management interfaces and applicable SSH access infrastructure.

### 5.7. SSH Key Provisioning

Responsibilities:

- Translate authorized access policies into OpenSSH-compatible authorization state.
- Provision public keys to the bastion.
- Provision public keys to authorized development containers.
- Remove revoked authorization entries.
- Detect and report provisioning failures.
- Support reconciliation of desired and applied authorization state.

Key provisioning must not require rebuilding development containers.

### 5.8. Operation Management

Workspace provisioning and lifecycle operations may require significant execution time.

The platform should support:

- Tracking long-running operations.
- Reporting operation progress and results.
- Preventing conflicting operations on the same workspace.
- Reporting failures.
- Recovering or reporting interrupted operations.

The initial implementation should use the simplest reliable operation management mechanism.

An external message broker is not required for Version 1.

### 5.9. Audit and Events

Responsibilities:

- Record security-sensitive operations.
- Record enrollment and revocation events.
- Record workspace lifecycle operations.
- Record access policy changes.
- Associate events with initiating identities.

Audit records must not contain private keys, access tokens, or other sensitive credentials.

## 6. Access Plane

The Access Plane provides remote development connectivity through existing OpenSSH infrastructure.

dvwrkspc does not implement its own SSH protocol or SSH server.

### 6.1. SSH Bastion

The bastion provides a centralized SSH entry point for authorized workspace access.

Responsibilities:

- Authenticate registered SSH identities.
- Support standard SSH ProxyJump.
- Restrict forwarding destinations.
- Prevent unauthorized workspace access.
- Preserve stable SSH host identities.

The public SSH port is configurable.

The host administration SSH service remains independent.

### 6.2. SSH Connectivity Model

```mermaid
flowchart LR
    Client["OpenSSH Client / VS Code"]
    Bastion["OpenSSH Bastion"]
    DevA["Workspace A SSHD"]
    DevB["Workspace B SSHD"]

    Client -->|Public SSH Port| Bastion
    Bastion -->|Authorized Private SSH| DevA
    Bastion -->|Authorized Private SSH| DevB
```

Workspace SSH endpoints must not be directly exposed to the public internet by default.

The bastion must only permit connections to authorized workspace destinations.

The development container must independently authenticate authorized SSH identities.

### 6.3. Public Key Authorization

The Control Plane owns the desired authorization state.

OpenSSH enforces the applied authorization state.

Candidate implementation mechanisms include:

- AuthorizedKeysFile.
- AuthorizedKeysCommand.
- Per-key permitopen restrictions.
- OpenSSH server forwarding restrictions.

The initial implementation should prefer simple, auditable, dynamically updateable authorization configurations.

The exact mechanism must be documented in an ADR.

### 6.4. Dynamic Access Revocation

When a device or workspace permission is revoked:

1. The Control Plane updates the desired authorization state.
2. Applicable SSH authorization configurations are updated.
3. The provisioning result is recorded.
4. New connections using revoked authorization are rejected.

The platform must distinguish between revocation of new connections and termination of existing SSH sessions.

A revocation operation must not be reported as successfully applied when provisioning has failed.

### 6.5. SSH Host Identity

SSH host identities must remain stable across ordinary restarts.

The platform must provide a trustworthy mechanism for distributing or verifying bastion and workspace SSH host keys.

Disabling SSH host key verification is not an acceptable default.

### 6.6. Client Configuration

The platform should provide connection information compatible with standard OpenSSH configuration.

Manual configuration is a first-class supported workflow.

Optional bootstrap installers may automate:

- Local SSH key generation.
- Device enrollment.
- SSH client configuration.
- Trusted host key configuration.

Private keys remain on the client device.

## 7. Execution Plane

The Execution Plane integrates existing tools to provision and operate development environments.

### 7.1. Git Integration

Responsibilities:

- Access registered repositories.
- Resolve existing branches.
- Create new branches when authorized.
- Prepare independent workspace source directories.
- Preserve developer changes.
- Detect uncommitted changes before destructive operations.

The choice between Git worktrees and independent clones remains open.

Repository credentials must be handled through an explicitly designed credential management mechanism.

### 7.2. Docker Integration

Responsibilities:

- Inspect container runtime capabilities.
- Create and manage workspace resources.
- Inspect actual container state.
- Start and stop workspace containers.
- Manage applicable workspace networks and storage.
- Remove resources according to workspace retention policies.

The management server requires privileged infrastructure access to perform these operations.

This privilege must not be inherited by development containers or AI coding agents.

### 7.3. Docker Compose Integration

Docker Compose provides multi-container workspace orchestration.

Each workspace should have an independent Compose project identity.

Container names, networks, volumes, and other resources must avoid unintended conflicts between workspaces.

Project-defined shared or external resources must be subject to explicit authorization policies.

### 7.4. Dev Container Integration

The platform supports development environment definitions based on the Dev Container Specification.

The official Dev Container CLI is the preferred initial provisioning integration.

The platform should reuse its capabilities rather than independently implementing the complete specification.

Project configuration determines the development container and associated services.

The supported specification features and compatibility limitations must be documented.

### 7.5. Provisioning Security

Repository-controlled Docker Compose files, Dockerfiles, Dev Container configurations, lifecycle commands, and build scripts must be treated as potentially privileged inputs.

The platform must define and enforce a supported workload trust model.

Unrestricted user-controlled container configuration must not be assumed safe merely because it runs inside Docker.

## 8. Workspace Architecture

### 8.1. Workspace Definition

A workspace is an independently managed development environment associated with:

- A unique workspace identifier.
- A project.
- A source repository.
- A Git branch.
- An optional development task.
- An environment configuration.
- Access policies.
- Runtime resources.
- Persistent storage.

### 8.2. Workspace Topology

A workspace may contain one or more containers.

The development container is the primary remote development access endpoint.

Additional containers are determined by project configuration.

The initial reference workload is Odoo 13.

```mermaid
flowchart TD
    Bastion[OpenSSH Bastion]

    subgraph Workspace["Odoo Development Workspace"]
        Dev["Development Container"]
        App["Odoo Application Container"]
        DB[("PostgreSQL Application Database")]
        Source[("Workspace Source Storage")]
        Data[("Application Data Storage")]

        Dev --> App
        App --> DB
        Dev --> Source
        App --> Source
        DB --> Data
    end

    Bastion -->|SSH| Dev
```

The exact source sharing and application storage configuration is project-specific.

The Odoo topology is a reference example, not a mandatory topology for all projects.

### 8.3. Workspace Isolation

Each workspace must maintain independent runtime resources unless sharing is explicitly configured and authorized.

Isolation includes:

- Source working directories.
- Container identities.
- Container networks.
- Persistent volumes.
- Application data.
- Access authorization.
- Resource consumption.

A shared bastion connectivity mechanism must not create unrestricted cross-workspace network access.

Container isolation alone must not be treated as a sufficient security boundary for arbitrary hostile workloads.

### 8.4. Workspace Persistence

Ordinary stop and restart operations must preserve:

- Source code changes.
- Persistent workspace data.
- Workspace metadata.
- Applicable SSH host identities.

Workspace deletion must follow explicit retention and destructive-operation policies.

## 9. Workspace Lifecycle

### 9.1. Proposed Lifecycle States

```mermaid
stateDiagram-v2
    [*] --> Pending
    Pending --> Provisioning
    Provisioning --> Running
    Provisioning --> Failed
    Running --> Stopping
    Stopping --> Stopped
    Stopping --> Failed
    Stopped --> Starting
    Starting --> Running
    Starting --> Failed
    Failed --> Provisioning
    Running --> Deleting
    Stopped --> Deleting
    Failed --> Deleting
    Deleting --> Deleted
    Deleting --> Failed
    Deleted --> [*]
```

These states represent an initial conceptual model.

The final state machine must define allowed transitions, concurrency rules, failure recovery, and operation-specific retry behavior.

### 9.2. Desired and Observed State

The platform should distinguish:

- Desired workspace state.
- Observed runtime state.
- Current management operation.
- Applied access authorization state.

Persistent metadata records management intent.

Docker runtime inspection provides observed container state.

The platform must reconcile discrepancies rather than assuming that persistent metadata always reflects actual runtime conditions.

### 9.3. Workspace Creation

```mermaid
sequenceDiagram
    actor Client
    participant API as Management API
    participant ACL as Authorization
    participant WM as Workspace Manager
    participant DB as Management Database
    participant Git as Git Integration
    participant Runtime as Container Integration
    participant SSH as SSH Provisioning

    Client->>API: Request workspace creation
    API->>ACL: Authorize request
    ACL-->>API: Authorization result
    API->>WM: Create workspace operation
    WM->>DB: Persist workspace and operation
    API-->>Client: Return operation identifier
    WM->>Git: Prepare source directory
    WM->>Runtime: Provision environment
    Runtime-->>WM: Runtime result
    WM->>SSH: Apply workspace authorization
    SSH-->>WM: Provisioning result
    WM->>DB: Update observed state
    Client->>API: Query operation status
    API-->>Client: Return workspace status
```

The sequence illustrates the successful path.

Failures must be recorded and handled explicitly.

A workspace must not be reported as ready for SSH access until the required runtime and authorization configuration have been applied successfully.

## 10. Device Enrollment Architecture

```mermaid
sequenceDiagram
    actor User
    participant Device as Client Device
    participant API as Management API
    participant Enrollment as Enrollment Service
    participant DB as Management Database

    User->>API: Authenticate
    User->>Device: Generate or select SSH key
    Device->>API: Submit public key
    API->>Enrollment: Request enrollment
    Enrollment->>DB: Store pending enrollment
    Enrollment-->>Device: Return verification challenge
    Device->>Device: Sign challenge locally
    Device->>API: Submit signed challenge
    API->>Enrollment: Verify key possession
    Enrollment->>DB: Activate verified device
    Enrollment-->>User: Enrollment result
```

Enrollment must verify possession of the corresponding private key.

Verification challenges must be bound to the enrollment context, expire, and resist replay.

Device enrollment does not automatically grant access to every workspace.

Workspace access is determined separately by authorization policies.

The challenge format and signing mechanism must be defined through a dedicated architectural decision.

## 11. Data Architecture

### 11.1. Management Database

Version 1 uses embedded SQLite.

The management database stores platform metadata and management state.

It does not store workspace application databases.

The database must be persisted outside the disposable container filesystem.

Version 2 introduces PostgreSQL management database support and a documented migration path.

### 11.2. Conceptual Data Model

```mermaid
erDiagram
    USER ||--o{ DEVICE : owns
    DEVICE ||--o{ SSH_PUBLIC_KEY : registers
    PROJECT ||--o{ REPOSITORY : references
    PROJECT ||--o{ WORKSPACE : contains
    REPOSITORY ||--o{ WORKSPACE : provides_source
    WORKSPACE ||--o{ WORKSPACE_ACCESS : has
    USER ||--o{ WORKSPACE_ACCESS : receives
    WORKSPACE ||--o{ OPERATION : tracks
    WORKSPACE ||--o{ RUNTIME_RESOURCE : owns
    USER ||--o{ AUDIT_EVENT : initiates
```

The model represents conceptual relationships rather than a finalized database schema.

Agent identities, device-specific access policies, enrollment challenges, and other supporting entities must be refined during implementation design.

### 11.3. Management Data Categories

The management database may contain:

- Users and identities.
- Devices.
- SSH public keys.
- Enrollment records.
- Projects and repositories.
- Workspaces.
- Access policies.
- Runtime resource references.
- Management operations.
- Audit events.
- Platform settings.

### 11.4. Database Evolution

Business logic should remain sufficiently independent of database-specific details to support future PostgreSQL adoption.

Version 1 should not implement speculative database abstraction layers or maintain two database backends prematurely.

Database schema migrations must be versioned.

## 12. Application Architecture

### 12.1. Logical Layers

The Rust management server should separate:

- Interface layer.
- Application services.
- Domain responsibilities.
- Infrastructure integrations.

```mermaid
flowchart TD
    Interface["HTTP API / Web Interface"]
    Application["Application Services"]
    Domain["Domain Rules and Policies"]
    Infrastructure["Infrastructure Integrations"]

    Interface --> Application
    Application --> Domain
    Application --> Infrastructure
    Infrastructure --> Domain
```

The exact module boundaries should follow implemented capabilities.

The architecture does not require a separate Rust crate for every module.

### 12.2. Proposed Source Structure

```text
src/
├── main.rs
├── config.rs
├── error.rs
├── api/
├── auth/
├── devices/
├── projects/
├── workspaces/
├── access/
├── operations/
├── audit/
└── infrastructure/
    ├── database/
    ├── git/
    ├── docker/
    ├── devcontainer/
    └── openssh/
```

This structure is a proposed starting point.

Modules should be introduced when their functionality is implemented.

Empty modules, unnecessary traits, and speculative abstractions should be avoided.

## 13. Deployment Architecture

### 13.1. Version 1

Version 1 targets a single Linux host and a single management container.

```mermaid
flowchart TD
    Client[External Clients]

    subgraph Host["Linux Host"]
        HostSSH["Host Administration SSHD"]
        Docker["Docker Engine"]

        subgraph Management["dvwrkspc Management Container"]
            Rust["Rust Management Server"]
            SSH["OpenSSH Bastion"]
            Tools["Git / Docker / Dev Container Tools"]
            SQLite[("Embedded SQLite")]
        end

        Storage[("Persistent Management Storage")]
        WA["Workspace A Containers"]
        WB["Workspace B Containers"]

        Rust --> SQLite
        SQLite --> Storage
        Rust --> Tools
        Tools --> Docker
        Docker --> WA
        Docker --> WB
        SSH --> WA
        SSH --> WB
    end

    Client -->|Management HTTPS| Rust
    Client -->|Workspace SSH| SSH
    Client -->|Independent Host Administration| HostSSH
```

The management container may include the existing OpenSSH bastion implementation and required provisioning tools.

The Docker Engine runs independently on the host.

Workspace containers are not nested inside the management container.

The process supervision mechanism and bastion placement must be finalized through architectural decisions.

### 13.2. Persistent Storage

Management storage must preserve applicable:

- SQLite database files.
- Management configuration.
- Bastion SSH host identities.
- Workspace metadata.
- Managed authorization configuration.
- Required operational state.

Workspace source directories and application data are managed separately.

Secrets and credentials require appropriate filesystem permissions and storage protection.

### 13.3. Network Architecture

The deployment should distinguish:

- Public management access.
- Public bastion SSH access.
- Private workspace connectivity.
- Workspace-internal application networks.
- Independent host administration access.

Workspace application and database ports should not be publicly exposed by default.

The final network topology must enforce authorization and prevent unintended cross-workspace connectivity.

### 13.4. Version 2

Version 2 introduces PostgreSQL as a supported management database.

Additional capabilities may include:

- Independent bastion deployment.
- Multiple management instances.
- Multiple execution hosts.
- Distributed operation scheduling.

These additional capabilities require separate requirements and architectural decisions.

PostgreSQL support does not automatically imply distributed deployment.

## 14. AI Agent Architecture

External AI coding agents interact with dvwrkspc through authorized interfaces.

```mermaid
flowchart LR
    Agent["Hermes / Codex / External Agent"]
    API["Management API"]
    WM["Workspace Manager"]
    Bastion["SSH Bastion"]
    Workspace["Authorized Workspace"]

    Agent -->|Authenticated API| API
    API --> WM
    WM -->|Provision and Manage| Workspace
    Agent -->|Authorized SSH| Bastion
    Bastion --> Workspace
```

AI agents may:

- Request authorized workspace creation.
- Query workspace status.
- Start and stop authorized workspaces.
- Access authorized development environments.
- Execute development and testing tasks within workspace permissions.

AI agents must not:

- Receive unrestricted host Docker access.
- Bypass workspace authorization.
- Modify platform security policies without authorization.
- Become mandatory dependencies of the management server.

The exact agent identity and credential model remains an open decision.

## 15. Application Access

The initial architecture supports application execution and testing within workspaces.

Authorized SSH port forwarding may provide access to application services.

Future HTTP and HTTPS application routing may integrate existing reverse proxies.

Potential capabilities include:

- Workspace-specific application URLs.
- Wildcard subdomains.
- HTTPS termination.
- Application access authorization.

A reverse proxy is not a mandatory Version 1 dependency.

## 16. Security Architecture

### 16.1. Trust Boundaries

The architecture distinguishes the following trust boundaries:

- External clients.
- Management interfaces.
- Management application and database.
- SSH bastion.
- Host container runtime.
- Individual development workspaces.
- External Git and identity providers.

Access across these boundaries must be explicitly authorized.

### 16.2. Credential Management

- Client SSH private keys remain on client devices.
- Public keys are registered and provisioned by the management server.
- Git credentials and API tokens require controlled access.
- Credentials must not be exposed through logs or audit records.
- SSH host keys must be persisted and verified.

### 16.3. Infrastructure Privileges

Access to the host Docker Engine is highly privileged and may effectively grant host-level control.

The management server is therefore a privileged infrastructure component.

Docker API access, host filesystem access, privileged container settings, and user-supplied provisioning configurations must be governed by explicit security policies.

### 16.4. Authorization Enforcement

Authorization must be enforced at applicable boundaries:

- Management API operations.
- Workspace lifecycle operations.
- Device enrollment.
- SSH bastion forwarding.
- Development container authentication.
- Workspace network connectivity.
- Infrastructure configuration.

### 16.5. Security Validation

Production readiness requires validation of:

- Authentication and authorization.
- Device enrollment and key possession verification.
- SSH forwarding restrictions.
- Dynamic access revocation.
- Cross-workspace isolation.
- Credential protection.
- Privileged infrastructure access.
- Destructive operation safeguards.

## 17. Observability and Recovery

The platform should provide:

- Structured application logs.
- Health and readiness information.
- Workspace operation status.
- Runtime diagnostics.
- Audit records.
- Explicit provisioning failure information.

On management server startup, the platform should:

1. Initialize configuration.
2. Open the management database.
3. Apply applicable database migrations.
4. Inspect managed runtime resources.
5. Reconcile persistent and observed state.
6. Detect interrupted operations.
7. Reconcile SSH authorization state.
8. Report readiness according to documented criteria.

Recovery must not silently delete workspace resources or uncommitted source changes.

## 18. Proposed Technology Stack

| Responsibility | Technology | Status |
|---|---|---|
| Implementation language | Rust | Confirmed direction |
| Application architecture | Modular monolith | Accepted |
| V1 management database | SQLite | Confirmed direction |
| V2 management database | PostgreSQL | Confirmed direction |
| SSH access | OpenSSH | Confirmed direction |
| Container runtime | Docker Engine | Confirmed direction |
| Multi-container environments | Docker Compose | Confirmed direction |
| Environment specification | Dev Container | Confirmed direction |
| Source control | Git | Confirmed direction |
| HTTP framework | Axum | Accepted |
| Async runtime | Tokio | Proposed |
| Database access | SQLx | Accepted |
| Serialization | Serde | Proposed |
| Logging | Tracing | Proposed |
| Docker integration | Docker CLI and/or Bollard | Proposed |
| Dev Container integration | Official Dev Container CLI | Preferred |
| Web interface | Askama and HTMX | Proposed |
| API documentation | Utoipa | Optional |
| Reverse proxy | Traefik | Optional |

Proposed technologies must be evaluated before adoption.

Dependencies should be introduced only when required by implemented functionality.

## 19. Requirements Traceability

| Architecture Component | Requirement References |
|---|---|
| Management Interface | FR-PLT, NFR-OPS |
| Identity Management | FR-IAM |
| Device Management | FR-DEV |
| SSH Key Provisioning | FR-KEY |
| Access Plane | FR-SSH, FR-ACL |
| Project Management | FR-PRJ |
| Git Integration | FR-GIT |
| Workspace Management | FR-WS |
| Environment Provisioning | FR-ENV |
| Client Experience | FR-CLI |
| AI Agent Integration | FR-AI |
| Application Access | FR-APP |
| Audit and Events | FR-AUD |
| Security Architecture | SEC |
| Deployment Architecture | CON, NFR-OPS |
| Recovery and Operations | NFR-REL, NFR-PER |

Detailed implementation tasks and tests should reference individual requirement identifiers.

## 20. Open Architectural Decisions

The following decisions require further design and approval:

- Authentication provider and identity model.
- Agent authentication and delegated authorization.
- User, device, and workspace permission model.
- Device enrollment verification protocol.
- SSH bastion placement and process supervision.
- Dynamic SSH authorization implementation.
- SSH host key trust distribution.
- Active SSH session revocation.
- Workspace network isolation.
- Supported workload trust model.
- Docker privilege restrictions.
- Git worktree versus independent clones.
- Repository credential management.
- Workspace storage and retention policies.
- Operation scheduling and recovery.
- API conventions.
- Database schema.
- Frontend implementation.
- Application routing.
- Resource limits.
- Project license.

Unresolved decisions must not be silently treated as accepted architecture.

## 21. Architecture Governance

This architecture must remain aligned with INTENT.md and the product requirements.

Significant architectural decisions must be recorded through ADRs.

Accepted decisions require maintainer approval.

Implementation may refine module boundaries and internal details without introducing unnecessary complexity.

AI coding agents must not silently:

- Change confirmed product constraints.
- Introduce mandatory infrastructure dependencies.
- Replace standard client workflows with proprietary mechanisms.
- Weaken security boundaries.
- Introduce distributed architecture prematurely.

Architecture documentation must evolve with validated implementation decisions.