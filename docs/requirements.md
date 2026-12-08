# Product Requirements — dvwrkspc

## 1. Purpose

This document defines the functional requirements, non-functional requirements, security requirements, and technical constraints of dvwrkspc.

All requirements must align with the product vision and design intent defined in [INTENT.md](../INTENT.md).

This document defines what the platform must provide without unnecessarily prescribing implementation details.

## 2. Requirement Conventions

Each requirement has a unique identifier.

- FR: Functional Requirement.
- NFR: Non-Functional Requirement.
- SEC: Security Requirement.
- CON: Technical Constraint.

Requirement priorities follow the MoSCoW model:

- MUST: Required for the target release.
- SHOULD: Important but may be deferred.
- COULD: Optional enhancement.
- WON'T: Outside the scope of the target release.

Unless otherwise specified, requirements target Version 1.

All requirements in this document are planned requirements and must not be interpreted as implemented capabilities.

## 3. Actors

| Actor | Responsibility |
|---|---|
| Administrator | Manage platform configuration, users, projects, and infrastructure. |
| Developer | Create, access, and operate authorized workspaces. |
| AI Coding Agent | Interact with authorized workspaces through programmatic interfaces. |
| Client Device | Provide an SSH identity associated with an authenticated user. |
| External System | Integrate with the platform through authorized APIs. |

The exact authorization and role model remains subject to architectural design.

## 4. Functional Requirements

### 4.1. Platform Management

| ID | Priority | Requirement |
|---|---|---|
| FR-PLT-001 | MUST | Provide a centralized workspace management service. |
| FR-PLT-002 | MUST | Support deployment on self-hosted Linux infrastructure. |
| FR-PLT-003 | MUST | Provide configurable server settings. |
| FR-PLT-004 | MUST | Provide service health information. |
| FR-PLT-005 | MUST | Persist management metadata across service restarts. |
| FR-PLT-006 | MUST | Provide a management API. |
| FR-PLT-007 | SHOULD | Provide a web-based management interface. |
| FR-PLT-008 | SHOULD | Provide management database backup and restoration procedures. |
| FR-PLT-009 | COULD | Support external infrastructure integrations. |

### 4.2. Identity and User Management

| ID | Priority | Requirement |
|---|---|---|
| FR-IAM-001 | MUST | Authenticate users before granting access to protected management operations. |
| FR-IAM-002 | MUST | Maintain unique user identities. |
| FR-IAM-003 | MUST | Distinguish administrative and regular user permissions. |
| FR-IAM-004 | MUST | Support enabling and disabling user access. |
| FR-IAM-005 | MUST | Associate devices and workspace permissions with user identities. |
| FR-IAM-006 | SHOULD | Support external identity providers. |
| FR-IAM-007 | COULD | Support organizational and team-based access management. |

### 4.3. Device Enrollment

| ID | Priority | Requirement |
|---|---|---|
| FR-DEV-001 | MUST | Allow authenticated users to register client devices. |
| FR-DEV-002 | MUST | Allow users to register existing SSH public keys. |
| FR-DEV-003 | MUST | Support enrollment using newly generated SSH key pairs. |
| FR-DEV-004 | MUST | Verify possession of the corresponding SSH private key. |
| FR-DEV-005 | MUST | Associate registered devices with authenticated users. |
| FR-DEV-006 | MUST | Maintain device identifiers, public key fingerprints, and enrollment status. |
| FR-DEV-007 | MUST | Allow users or authorized administrators to revoke device access. |
| FR-DEV-008 | MUST | Support manual device enrollment. |
| FR-DEV-009 | SHOULD | Support SSH public key rotation. |
| FR-DEV-010 | SHOULD | Provide device enrollment and access history. |
| FR-DEV-011 | COULD | Provide optional automated enrollment tools. |

### 4.4. SSH Public Key Management

| ID | Priority | Requirement |
|---|---|---|
| FR-KEY-001 | MUST | Maintain a centralized SSH public key registry. |
| FR-KEY-002 | MUST | Validate registered SSH public keys. |
| FR-KEY-003 | MUST | Calculate and store public key fingerprints. |
| FR-KEY-004 | MUST | Provision authorized public keys to the SSH access infrastructure. |
| FR-KEY-005 | MUST | Provision authorized public keys to development workspaces. |
| FR-KEY-006 | MUST | Update workspace access without rebuilding workspace containers. |
| FR-KEY-007 | MUST | Remove revoked public keys from applicable authorization configurations. |
| FR-KEY-008 | MUST | Prevent revoked keys from establishing new SSH connections after revocation is applied. |
| FR-KEY-009 | SHOULD | Provide public key provisioning status. |
| FR-KEY-010 | SHOULD | Detect inconsistencies between desired and applied authorization state. |

Termination of already established SSH sessions is a separate capability from public key revocation.

### 4.5. SSH Access and Bastion

| ID | Priority | Requirement |
|---|---|---|
| FR-SSH-001 | MUST | Reuse the existing OpenSSH implementation. |
| FR-SSH-002 | MUST | Provide centralized SSH access to authorized development workspaces. |
| FR-SSH-003 | MUST | Support standard SSH ProxyJump connectivity. |
| FR-SSH-004 | MUST | Support native OpenSSH clients. |
| FR-SSH-005 | MUST | Support VS Code Remote SSH. |
| FR-SSH-006 | MUST | Support a configurable public SSH port. |
| FR-SSH-007 | MUST | Keep workspace SSH endpoints private by default. |
| FR-SSH-008 | MUST | Preserve SSH host identities across ordinary service and workspace restarts. |
| FR-SSH-009 | MUST | Restrict SSH forwarding to authorized destinations. |
| FR-SSH-010 | MUST | Operate independently of the host administration SSH service. |
| FR-SSH-011 | MUST | Provide a documented manual SSH configuration procedure. |
| FR-SSH-012 | SHOULD | Generate client-compatible SSH configuration. |
| FR-SSH-013 | COULD | Provide administrative termination of active SSH sessions. |

### 4.6. Project Management

| ID | Priority | Requirement |
|---|---|---|
| FR-PRJ-001 | MUST | Allow authorized users to register projects. |
| FR-PRJ-002 | MUST | Associate projects with Git repositories. |
| FR-PRJ-003 | MUST | Associate projects with development environment configurations. |
| FR-PRJ-004 | MUST | Allow multiple workspaces within a project. |
| FR-PRJ-005 | MUST | Support project-specific workspace topology. |
| FR-PRJ-006 | SHOULD | Support project-specific environment settings. |
| FR-PRJ-007 | SHOULD | Support private Git repositories through secure credential management. |
| FR-PRJ-008 | COULD | Support reusable project templates. |

### 4.7. Git Integration

| ID | Priority | Requirement |
|---|---|---|
| FR-GIT-001 | MUST | Support Git-based source repositories. |
| FR-GIT-002 | MUST | Associate workspaces with Git branches. |
| FR-GIT-003 | MUST | Support workspace creation from an existing branch. |
| FR-GIT-004 | MUST | Support workspace creation with a new branch. |
| FR-GIT-005 | MUST | Maintain independent working directories for concurrent workspaces. |
| FR-GIT-006 | MUST | Preserve uncommitted source changes during ordinary workspace restarts. |
| FR-GIT-007 | MUST | Avoid silently deleting uncommitted changes during workspace removal. |
| FR-GIT-008 | SHOULD | Provide repository and branch status information. |
| FR-GIT-009 | COULD | Integrate with Git hosting providers. |

The choice between Git worktrees and independent clones is an architectural decision and is not prescribed by this document.

### 4.8. Workspace Management

| ID | Priority | Requirement |
|---|---|---|
| FR-WS-001 | MUST | Create isolated development workspaces. |
| FR-WS-002 | MUST | Assign a unique identifier to each workspace. |
| FR-WS-003 | MUST | Associate workspaces with projects and Git branches. |
| FR-WS-004 | MUST | Support starting workspaces. |
| FR-WS-005 | MUST | Support stopping workspaces. |
| FR-WS-006 | MUST | Support restarting workspaces. |
| FR-WS-007 | MUST | Support deleting workspaces. |
| FR-WS-008 | MUST | Support listing and inspecting workspaces. |
| FR-WS-009 | MUST | Maintain workspace lifecycle status. |
| FR-WS-010 | MUST | Support multiple concurrent workspaces. |
| FR-WS-011 | MUST | Support single-container and multi-container environments. |
| FR-WS-012 | MUST | Support project-defined container topology. |
| FR-WS-013 | MUST | Support persistent workspace storage. |
| FR-WS-014 | MUST | Preserve workspace data during ordinary stop and restart operations. |
| FR-WS-015 | MUST | Require explicit authorization for destructive workspace operations. |
| FR-WS-016 | MUST | Report provisioning and lifecycle failures. |
| FR-WS-017 | MUST | Detect workspace runtime state after management server restarts. |
| FR-WS-018 | SHOULD | Support workspace resource limits. |
| FR-WS-019 | SHOULD | Provide workspace logs and diagnostic information. |
| FR-WS-020 | SHOULD | Support rebuilding development environments. |
| FR-WS-021 | SHOULD | Support configurable workspace cleanup policies. |
| FR-WS-022 | COULD | Support automatic workspace suspension. |

### 4.9. Development Environment Provisioning

| ID | Priority | Requirement |
|---|---|---|
| FR-ENV-001 | MUST | Support Docker-based development environments. |
| FR-ENV-002 | MUST | Support Docker Compose configurations. |
| FR-ENV-003 | MUST | Support Dev Container configurations. |
| FR-ENV-004 | MUST | Reuse existing container provisioning tools. |
| FR-ENV-005 | MUST | Identify the development container within a workspace. |
| FR-ENV-006 | MUST | Provide SSH connectivity to the development container. |
| FR-ENV-007 | MUST | Support application and database containers as defined by project configuration. |
| FR-ENV-008 | MUST | Isolate workspace-specific container resources and networks. |
| FR-ENV-009 | SHOULD | Support project-defined environment variables. |
| FR-ENV-010 | SHOULD | Support development environment rebuilds. |
| FR-ENV-011 | COULD | Support additional provisioning mechanisms in future releases. |

### 4.10. Workspace Access Control

| ID | Priority | Requirement |
|---|---|---|
| FR-ACL-001 | MUST | Associate workspace access permissions with authenticated identities. |
| FR-ACL-002 | MUST | Restrict workspace access to authorized users and devices. |
| FR-ACL-003 | MUST | Support granting workspace access. |
| FR-ACL-004 | MUST | Support revoking workspace access. |
| FR-ACL-005 | MUST | Apply access policies to SSH public key provisioning. |
| FR-ACL-006 | MUST | Enforce authorization for workspace management operations. |
| FR-ACL-007 | SHOULD | Support sharing workspaces with other authorized users. |
| FR-ACL-008 | COULD | Support team-based workspace access policies. |

### 4.11. Client Experience

| ID | Priority | Requirement |
|---|---|---|
| FR-CLI-001 | MUST | Support client access without a proprietary client application. |
| FR-CLI-002 | MUST | Support remote development without a local Docker installation. |
| FR-CLI-003 | MUST | Provide documented manual client setup procedures. |
| FR-CLI-004 | MUST | Support standard SSH client configuration. |
| FR-CLI-005 | MUST | Support VS Code Desktop with Remote SSH. |
| FR-CLI-006 | SHOULD | Provide workspace connection information through the management interface. |
| FR-CLI-007 | SHOULD | Provide manual device enrollment documentation. |
| FR-CLI-008 | COULD | Provide optional bootstrap scripts. |
| FR-CLI-009 | COULD | Provide an optional management CLI. |
| FR-CLI-010 | COULD | Provide an optional IDE extension. |

Client-side automation must not replace or invalidate supported manual workflows.

### 4.12. AI Agent Integration

| ID | Priority | Requirement |
|---|---|---|
| FR-AI-001 | MUST | Provide programmatic access to workspace management capabilities. |
| FR-AI-002 | MUST | Authenticate AI agents or their delegated identities. |
| FR-AI-003 | MUST | Enforce authorization for agent operations. |
| FR-AI-004 | MUST | Allow authorized agents to provision and operate workspaces. |
| FR-AI-005 | MUST | Keep AI agent dependencies independent of the core management server. |
| FR-AI-006 | SHOULD | Support task-based workspace provisioning. |
| FR-AI-007 | SHOULD | Support integration with external coding agents such as Hermes and Codex. |
| FR-AI-008 | SHOULD | Associate agent activities with audit records. |
| FR-AI-009 | COULD | Provide agent-specific integration adapters. |

### 4.13. Application Access

| ID | Priority | Requirement |
|---|---|---|
| FR-APP-001 | MUST | Allow authorized developers to execute and test applications inside workspaces. |
| FR-APP-002 | MUST | Support communication between containers belonging to the same workspace according to project configuration. |
| FR-APP-003 | SHOULD | Support authorized application access through SSH port forwarding. |
| FR-APP-004 | COULD | Support HTTP and HTTPS application routing. |
| FR-APP-005 | COULD | Support workspace-specific application subdomains. |
| FR-APP-006 | COULD | Integrate with existing reverse proxies. |

### 4.14. Audit and Observability

| ID | Priority | Requirement |
|---|---|---|
| FR-AUD-001 | MUST | Record security-sensitive management operations. |
| FR-AUD-002 | MUST | Record device enrollment and revocation events. |
| FR-AUD-003 | MUST | Record workspace access permission changes. |
| FR-AUD-004 | MUST | Record workspace lifecycle operations. |
| FR-AUD-005 | MUST | Associate audit events with their initiating identities where available. |
| FR-AUD-006 | SHOULD | Provide administrative access to audit records. |
| FR-AUD-007 | SHOULD | Provide configurable audit retention policies. |
| FR-AUD-008 | COULD | Integrate with external monitoring systems. |

## 5. Non-Functional Requirements

### 5.1. Deployment and Operability

| ID | Priority | Requirement |
|---|---|---|
| NFR-OPS-001 | MUST | Support a single-container management deployment. |
| NFR-OPS-002 | MUST | Avoid requiring an external management database in Version 1. |
| NFR-OPS-003 | MUST | Persist management data outside the disposable container filesystem. |
| NFR-OPS-004 | MUST | Provide documented installation and configuration procedures. |
| NFR-OPS-005 | MUST | Support restarting the management service without losing persistent metadata. |
| NFR-OPS-006 | SHOULD | Provide documented backup and recovery procedures. |
| NFR-OPS-007 | SHOULD | Minimize mandatory runtime dependencies. |

### 5.2. Reliability

| ID | Priority | Requirement |
|---|---|---|
| NFR-REL-001 | MUST | Report failed management operations explicitly. |
| NFR-REL-002 | MUST | Prevent concurrent lifecycle operations from corrupting workspace state. |
| NFR-REL-003 | MUST | Maintain consistency between persistent metadata and actual workspace state. |
| NFR-REL-004 | MUST | Recover or report interrupted provisioning operations after service restarts. |
| NFR-REL-005 | SHOULD | Make retryable management operations idempotent where practical. |
| NFR-REL-006 | SHOULD | Support safe cleanup of partially provisioned resources. |

### 5.3. Maintainability

| ID | Priority | Requirement |
|---|---|---|
| NFR-MNT-001 | MUST | Maintain clear module boundaries. |
| NFR-MNT-002 | MUST | Document public management interfaces. |
| NFR-MNT-003 | MUST | Maintain automated tests for critical functionality. |
| NFR-MNT-004 | MUST | Document significant architectural decisions. |
| NFR-MNT-005 | SHOULD | Avoid unnecessary abstractions and dependencies. |
| NFR-MNT-006 | SHOULD | Maintain traceability between requirements, implementation, and tests. |

### 5.4. Compatibility

| ID | Priority | Requirement |
|---|---|---|
| NFR-CMP-001 | MUST | Use standard SSH protocols and client configuration. |
| NFR-CMP-002 | MUST | Support VS Code Remote SSH connectivity. |
| NFR-CMP-003 | MUST | Reuse established Docker and Git interfaces. |
| NFR-CMP-004 | MUST | Document supported infrastructure and tool versions. |
| NFR-CMP-005 | SHOULD | Support standard SSH clients on Linux, macOS, and Windows. |
| NFR-CMP-006 | SHOULD | Minimize platform-specific client requirements. |

### 5.5. Performance and Scalability

| ID | Priority | Requirement |
|---|---|---|
| NFR-PER-001 | MUST | Support multiple concurrent workspaces within available host resources. |
| NFR-PER-002 | MUST | Avoid unnecessarily blocking management requests during long-running provisioning operations. |
| NFR-PER-003 | SHOULD | Minimize management server resource consumption. |
| NFR-PER-004 | SHOULD | Provide measurable workspace provisioning and lifecycle metrics. |
| NFR-PER-005 | COULD | Support multiple execution hosts in future releases. |

Quantitative performance targets must be established through reference workloads and benchmarks.

## 6. Security Requirements

| ID | Priority | Requirement |
|---|---|---|
| SEC-001 | MUST | Never require client SSH private keys to be uploaded to the management server. |
| SEC-002 | MUST | Verify SSH key possession during device enrollment. |
| SEC-003 | MUST | Require authentication for protected management operations. |
| SEC-004 | MUST | Enforce authorization for protected resources and operations. |
| SEC-005 | MUST | Apply deny-by-default workspace access policies. |
| SEC-006 | MUST | Restrict SSH forwarding destinations according to access permissions. |
| SEC-007 | MUST | Prevent unauthorized communication between isolated workspaces. |
| SEC-008 | MUST | Protect management services from unauthorized workspace access. |
| SEC-009 | MUST | Prevent development workspaces from receiving unrestricted host Docker socket access. |
| SEC-010 | MUST | Protect management credentials and infrastructure secrets. |
| SEC-011 | MUST | Avoid exposing secrets through logs, API responses, or audit records. |
| SEC-012 | MUST | Support device and workspace access revocation. |
| SEC-013 | MUST | Require SSH host identity verification. |
| SEC-014 | MUST | Keep host administration access independent of workspace access. |
| SEC-015 | MUST | Validate externally supplied identifiers, paths, and configuration inputs. |
| SEC-016 | MUST | Prevent unauthorized access to host filesystem resources. |
| SEC-017 | MUST | Treat project-defined container configurations as potentially privileged inputs. |
| SEC-018 | MUST | Restrict who may provision environments requiring elevated privileges. |
| SEC-019 | MUST | Protect externally exposed management interfaces using encrypted transport. |
| SEC-020 | MUST | Document the security implications of management server access to the Docker Engine. |
| SEC-021 | MUST | Enforce workspace isolation for both human developers and AI agents. |
| SEC-022 | SHOULD | Support credential rotation. |
| SEC-023 | SHOULD | Support configurable authentication and enrollment rate limits. |
| SEC-024 | SHOULD | Protect audit records against unauthorized modification. |
| SEC-025 | SHOULD | Provide dependency and container image security validation procedures. |

Container isolation must not be represented as an absolute security boundary against arbitrary hostile workloads.

The supported trust model and workload restrictions must be documented before production deployment.

## 7. Technical Constraints

| ID | Priority | Constraint |
|---|---|---|
| CON-001 | MUST | Rust is the primary implementation language. |
| CON-002 | MUST | Version 1 uses an embedded SQLite management database. |
| CON-003 | MUST | Version 1 supports a single-container management deployment. |
| CON-004 | MUST | Reuse OpenSSH rather than implementing a custom SSH server. |
| CON-005 | MUST | Support Docker Engine as the initial container runtime. |
| CON-006 | MUST | Support Docker Compose for multi-container workspaces. |
| CON-007 | MUST | Support the Dev Container Specification. |
| CON-008 | MUST | Use Git for source control integration. |
| CON-009 | MUST | Keep management database storage independent of workspace application databases. |
| CON-010 | MUST | Keep custom client-side software optional. |
| CON-011 | MUST | Preserve documented manual client workflows. |
| CON-012 | MUST | Avoid mandatory distributed orchestration infrastructure in Version 1. |
| CON-013 | SHOULD | Use a modular monolith for the initial architecture. |
| CON-014 | MUST — V2 | Introduce PostgreSQL management database support. |

Specific Rust libraries and frameworks are architectural decisions rather than product requirements.

## 8. Reference Use Case

### Odoo Development Workspace

The initial reference workload is an Odoo 13 development environment.

Each workspace may contain:

| Container | Responsibility |
|---|---|
| Development | SSH, source code, Git, development tools, and optional AI agents. |
| Application | Odoo application execution and testing. |
| Database | PostgreSQL application database. |

The reference workflow is:

1. An administrator registers an Odoo project.
2. A developer registers and verifies a client device.
3. The developer selects or creates a Git branch.
4. The platform provisions an isolated workspace.
5. The platform applies workspace access permissions.
6. The developer connects using native SSH or VS Code Remote SSH.
7. The developer modifies source code and tests the Odoo application.
8. An authorized AI coding agent may operate within the workspace.
9. The workspace may be stopped and resumed.
10. The workspace may be removed when the task is complete.

The Odoo reference topology is not mandatory for other projects.

## 9. Version Scope

### Version 1

Version 1 focuses on:

- Single-server deployment.
- Single-container management service.
- Embedded SQLite.
- User and device management.
- SSH public key provisioning.
- OpenSSH Bastion connectivity.
- Project and Git integration.
- Workspace lifecycle management.
- Docker Compose and Dev Container support.
- Native SSH and VS Code Remote SSH.
- Programmatic workspace management.
- Security and audit requirements.

### Version 2

Version 2 introduces:

- PostgreSQL management database support.
- A documented migration path from SQLite.

Additional scalability features remain subject to future requirements.

### Outside Version 1 Scope

- Mandatory Kubernetes infrastructure.
- Mandatory external management database.
- Custom SSH server implementation.
- Proprietary mandatory client applications.
- Distributed workspace scheduling.
- Mandatory multi-host execution.
- Built-in AI coding agent implementation.

## 10. Acceptance Scenarios

### AC-001: Management Server Deployment

Given a supported Linux host with the required container infrastructure,

When the administrator deploys dvwrkspc,

Then the management service starts without requiring an external management database.

### AC-002: Device Enrollment

Given an authenticated developer with a locally generated SSH key pair,

When the developer registers the public key and verifies key possession,

Then the device becomes eligible for authorized workspace access.

The private key remains on the client device.

### AC-003: Workspace Provisioning

Given a registered project and a valid development environment configuration,

When an authorized developer requests a workspace for a Git branch,

Then the platform provisions the configured environment and reports its lifecycle status.

### AC-004: Native SSH Access

Given an enrolled device and an authorized running workspace,

When the developer connects using a standard SSH client through the bastion,

Then the connection reaches the authorized development container.

### AC-005: VS Code Remote SSH

Given an enrolled device and a valid SSH configuration,

When the developer connects using VS Code Remote SSH,

Then the developer can access the development workspace without installing Docker locally.

### AC-006: Concurrent Workspace Isolation

Given two workspaces associated with different development tasks,

When both workspaces operate concurrently,

Then their source working directories, runtime resources, and workspace-specific application data remain independent.

Unauthorized cross-workspace access must be prevented.

### AC-007: Access Revocation

Given a device with existing workspace access,

When an authorized user revokes that access,

Then the platform applies the updated authorization state and prevents new SSH connections using the revoked authorization.

Existing SSH sessions are handled according to the documented session revocation policy.

### AC-008: Workspace Persistence

Given a workspace containing uncommitted source changes and persistent data,

When the workspace is stopped and restarted,

Then the source changes and persistent data remain available.

### AC-009: AI Agent Access

Given an authenticated and authorized external AI coding agent,

When the agent requests an allowed workspace operation through the management API,

Then the platform performs the operation according to the agent's permissions.

### AC-010: Workspace Removal

Given an existing workspace,

When an authorized user explicitly requests its removal,

Then the platform removes the applicable workspace resources according to the documented data retention policy.

Uncommitted source changes must not be silently discarded.

### AC-011: Management Server Recovery

Given existing workspaces and persistent management metadata,

When the management service restarts,

Then it restores its metadata and determines the actual state of managed workspaces.

### AC-012: Host SSH Independence

Given an existing host administration SSH service,

When dvwrkspc is deployed, restarted, or stopped,

Then the host administration SSH service remains independently accessible.

## 11. Open Requirements and Decisions

The following topics require further clarification:

- User authentication mechanisms.
- Identity provider integration.
- User and team authorization model.
- Device identity and SSH key relationship.
- SSH host key trust distribution.
- Active SSH session termination.
- Workspace network isolation model.
- Supported workload trust model.
- Docker privilege and configuration policies.
- Git worktree versus independent clones.
- Private repository credential management.
- Workspace storage and deletion policies.
- Resource quota and scheduling policies.
- Management API conventions.
- Background operation management.
- Audit retention requirements.
- Supported operating system and infrastructure versions.
- Quantitative performance targets.
- Frontend technology.

Unresolved decisions must not be silently treated as confirmed requirements.

## 12. Requirement Governance

Requirements must remain consistent with INTENT.md.

Each implementation task should reference the applicable requirement identifiers.

Significant changes to requirements must be documented and reviewed.

Technical decisions should be recorded in Architecture Decision Records.

A requirement may only be considered implemented when its applicable acceptance criteria have been satisfied and validated.

AI coding agents must not silently change requirement priorities, product scope, or confirmed technical constraints.
