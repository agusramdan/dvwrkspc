# Project Intent — dvwrkspc

## 1. Vision

Build a lightweight, self-hosted development workspace management platform that enables human developers and AI coding agents to work in isolated, reproducible, and centrally managed remote development environments.

**One Task. One Branch. One Workspace.**

## 2. Problem Statement

Software development increasingly involves multiple concurrent tasks, complex application dependencies, remote infrastructure, and AI coding agents.

Managing development environments manually creates several problems:

- Conflicting application dependencies.
- Inconsistent development environments.
- Complex developer onboarding.
- Manual SSH access management.
- Difficult workspace provisioning and cleanup.
- Interference between concurrent development tasks.
- Unnecessary dependencies on developer devices.
- Difficulty coordinating human developers and AI coding agents.

## 3. Primary Intent

Provide a centralized management platform that simplifies the creation, access, operation, and removal of isolated development workspaces.

The platform should allow developers to focus on software development rather than infrastructure management.

## 4. Target Users

- Individual software developers.
- Software development teams.
- Self-hosted infrastructure operators.
- AI coding agents.
- Organizations managing remote development environments.

## 5. Core Capabilities

### Workspace Management

Provide a complete lifecycle for isolated development workspaces.

A workspace should be associated with a project, repository, branch, or development task.

Support single-container and multi-container development environments using existing container technologies.

### Device and Access Management

Provide centralized device enrollment, SSH public key registration, access authorization, key provisioning, and access revocation.

Private SSH keys must remain on client devices.

### Remote Development

Enable developers to access remote workspaces using standard SSH clients and compatible development tools, including VS Code Remote SSH.

No proprietary client application or local Docker installation should be required.

### AI Agent Enablement

Provide programmatic interfaces that allow external AI coding agents to provision and operate authorized development workspaces.

AI agents must not be mandatory dependencies of the platform.

### Application Testing

Allow developers and AI coding agents to run and test applications within their respective isolated workspaces.

Application dependencies and databases should be defined by project configuration.

## 6. Design Intent

### Lightweight by Design

Minimize infrastructure requirements, operational complexity, and runtime dependencies.

### Self-Hosted First

Allow users to operate the platform on infrastructure they control.

### Manual First, Automation Second

All essential client-side operations must be possible using standard tools and documented manual procedures.

Installers, custom CLI tools, and IDE extensions are optional conveniences.

### Existing Infrastructure First

Reuse mature software and open standards instead of reimplementing existing infrastructure components.

### API First

Expose management capabilities through well-defined programmatic interfaces suitable for web interfaces, automation, and AI coding agents.

### Security by Design

Treat authentication, authorization, workspace isolation, credential management, and auditing as fundamental platform requirements.

### Start Simple, Scale Later

Prioritize a functional, maintainable single-server deployment before introducing distributed infrastructure.

## 7. Initial Technical Direction

- Rust as the primary implementation language.
- Modular monolith architecture.
- Single-container management server.
- Embedded SQLite management database for Version 1.
- PostgreSQL management database support for Version 2.
- Existing OpenSSH implementation for SSH access and bastion connectivity.
- Docker Engine and Docker Compose for container execution.
- Dev Container Specification for development environment configuration.
- Git for source control integration.

The management database must remain independent of application databases running inside workspaces.

Implementation details should be documented separately through Architecture Decision Records.

## 8. Reference Use Case

The initial reference use case is remote Odoo development.

A development task may provision an isolated workspace containing:

- A development container with SSH access and development tools.
- An Odoo application container for execution and testing.
- A PostgreSQL database container.

Each workspace can operate independently on its associated Git branch.

This topology is a reference use case, not a restriction on the types of projects supported by dvwrkspc.

## 9. Non-Goals

dvwrkspc does not intend to:

- Build a new IDE.
- Implement a custom SSH protocol.
- Replace OpenSSH.
- Replace Docker or Docker Compose.
- Replace Git.
- Require proprietary client software.
- Require Kubernetes for initial deployment.
- Build its own AI coding agent.
- Introduce distributed orchestration before it is necessary.

## 10. Success Criteria

The initial product is successful when:

- A management server can be deployed using a single container without an external management database.
- Developers can register devices and SSH public keys securely.
- Authorized users can create and access isolated development workspaces.
- Developers can connect using native SSH and VS Code Remote SSH.
- Multiple development tasks can operate independently.
- Workspace access can be granted and revoked.
- Workspaces can be started, stopped, and removed.
- External AI coding agents can interact with the platform through APIs.
- Host administration remains independent of workspace access.
- Essential client operations do not require proprietary software.

## 11. Evolution

The platform should evolve incrementally based on validated requirements and actual usage.

Future capabilities may include:

- PostgreSQL management database support.
- Multi-host workspace execution.
- HTTP and HTTPS application routing.
- Enterprise authentication.
- Advanced auditing.
- Resource scheduling.
- Optional client-side automation.

Future capabilities must not unnecessarily complicate the initial implementation.

## 12. Intent Governance

This document defines the product's fundamental intent.

Architecture, specifications, implementation plans, and source code should remain aligned with this intent.

Changes to fundamental product intent require explicit maintainer approval.

Technical decisions may evolve through documented Architecture Decision Records.

AI coding agents must not silently redefine the product intent or introduce requirements that conflict with this document.