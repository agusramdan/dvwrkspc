# AGENTS.md

## 1. Project Overview

dvwrkspc is a lightweight, self-hosted development workspace management platform for human developers and AI coding agents.

The fundamental project philosophy is:

**One Task. One Branch. One Workspace.**

## 2. Required Reading

Before planning, designing, or implementing changes, read the relevant project documentation:

- [INTENT.md](INTENT.md)
- [Product Requirements](docs/requirements.md)
- [System Architecture](docs/architecture.md)
- Applicable Architecture Decision Records under `docs/adr/`.
- ROADMAP.md, when available.

Do not assume that a documented target capability has already been implemented.

Inspect the actual repository before making implementation decisions.

## 3. Source of Truth

Project documentation has the following responsibilities:

- INTENT.md defines the product vision and fundamental direction.
- docs/requirements.md defines product requirements.
- docs/architecture.md defines the target system architecture.
- docs/adr/ records architectural decisions.
- ROADMAP.md defines implementation priorities.
- AGENTS.md defines contributor and AI agent working instructions.
- Source code and tests describe the actual implementation.

If these documents conflict, report the conflict and request clarification when it materially affects the task.

Do not silently resolve conflicts by changing the product intent or confirmed requirements.

## 4. Product Constraints

Respect the following project direction:

- Rust as the primary implementation language.
- Lightweight, self-hosted deployment.
- Embedded SQLite management database for Version 1.
- PostgreSQL management database support for Version 2.
- Single-container management deployment for Version 1.
- Reuse existing OpenSSH infrastructure.
- Support Docker Engine and Docker Compose.
- Support the Dev Container Specification.
- Use Git for source control integration.
- Keep custom client-side software optional.
- Support native SSH and VS Code Remote SSH.
- Keep external AI coding agents independent of the core platform.

Do not introduce changes that violate these constraints without maintainer approval.

## 5. Development Principles

### 5.1. Simplicity First

Prefer the simplest implementation that satisfies the applicable requirements.

- Avoid premature abstraction.
- Avoid speculative functionality.
- Avoid unnecessary dependencies.
- Avoid unnecessary Rust crates and modules.
- Avoid introducing distributed systems without validated requirements.
- Prefer existing mature tools over custom implementations.

Introduce abstractions when justified by actual implementation needs.

### 5.2. Incremental Development

Implement functionality incrementally.

Each task should have a clearly defined scope and acceptance criteria.

Do not implement unrelated future functionality as part of the current task.

Keep the repository in a buildable and testable state.

### 5.3. Modular Architecture

Maintain clear boundaries between business responsibilities and infrastructure integrations.

Do not create empty modules or speculative interfaces merely to match architecture diagrams.

Introduce modules as their functionality becomes necessary.

## 6. Architectural Decisions

Review applicable accepted ADRs before implementing changes.

Use the following decision statuses:

- Proposed
- Accepted
- Rejected
- Superseded
- Deprecated

Significant architectural decisions require an ADR.

Examples include:

- Major framework selection.
- Authentication and authorization architecture.
- Database architecture.
- SSH access and key provisioning.
- Workspace isolation.
- Container privilege and workload trust models.
- Git workspace strategies.
- Public API conventions.
- Deployment architecture.

AI agents may research alternatives and propose ADRs.

AI agents must not mark their own architectural proposals as Accepted without explicit maintainer approval.

Minor implementation decisions that remain consistent with accepted architecture do not require separate ADRs.

## 7. Handling Open Decisions

The architecture document contains unresolved architectural decisions.

When a task depends on an unresolved decision:

1. Identify the relevant requirement and architectural question.
2. Evaluate practical alternatives.
3. Document trade-offs and security implications.
4. Recommend the simplest suitable solution.
5. Create or update a proposed ADR when appropriate.
6. Obtain maintainer approval before implementing a change that depends on the unresolved significant decision.

Do not block unrelated development because of architectural decisions that are not relevant to the current task.

## 8. Development Workflow

For each development task:

1. Inspect the repository and its current implementation.
2. Read the applicable documentation.
3. Identify relevant requirement identifiers.
4. Identify applicable ADRs.
5. Define a concise implementation plan.
6. Identify blockers and unresolved decisions.
7. Implement the agreed scope.
8. Add or update relevant tests.
9. Run applicable validation checks.
10. Update documentation when necessary.
11. Report implementation results and remaining limitations.

Preserve existing user changes.

Do not perform unrelated refactoring.

## 9. Rust Development Guidelines

- Follow idiomatic Rust practices.
- Prefer explicit error handling.
- Avoid unnecessary unsafe code.
- Avoid unnecessary cloning and allocations.
- Avoid unnecessary asynchronous abstractions.
- Keep dependencies minimal.
- Use clear and meaningful names.
- Prefer maintainable code over clever implementations.
- Document important public interfaces.
- Never add dependencies solely for speculative future functionality.

Use the following validation commands when applicable:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo check
```

Do not claim validation succeeded unless the applicable commands were actually executed successfully.

Report unavailable tools, dependencies, and environmental limitations.

## 10. Security Requirements

Security is a fundamental product requirement.

Always respect the security requirements defined in docs/requirements.md.

In particular:

- Never request or store client SSH private keys.
- Never commit secrets or credentials.
- Never expose credentials through logs or API responses.
- Enforce deny-by-default authorization.
- Validate external inputs.
- Preserve SSH host identity verification.
- Prevent unauthorized cross-workspace access.
- Keep host administration SSH independent.
- Never expose unrestricted host Docker access to development workspaces.
- Treat repository-controlled container configurations as potentially privileged inputs.
- Protect management database and infrastructure credentials.
- Require explicit authorization for destructive operations.

Do not weaken security controls to make tests or implementations easier.

Report discovered security risks and architectural limitations.

## 11. Database Guidelines

Version 1 uses SQLite.

Version 2 introduces PostgreSQL support.

- Use versioned database migrations.
- Preserve existing management data.
- Keep application databases independent from the management database.
- Avoid premature multi-database abstraction.
- Avoid destructive schema changes without an approved migration strategy.
- Document significant schema decisions.

## 12. Testing Guidelines

Tests should validate applicable product requirements and security boundaries.

Prefer meaningful tests over tests that merely increase coverage metrics.

Test successful operations, failure conditions, invalid inputs, and authorization boundaries.

Infrastructure-dependent tests should document their prerequisites.

Do not silently remove, disable, or weaken existing tests.

## 13. Documentation Guidelines

Use English for repository documentation and source code.

Keep documentation consistent with implemented functionality.

Clearly distinguish:

- Confirmed requirements.
- Accepted architectural decisions.
- Proposed architectural decisions.
- Planned functionality.
- Implemented functionality.
- Known limitations.

Do not modify INTENT.md, confirmed requirements, or accepted ADRs without maintainer approval.

## 14. Git Workflow

- Keep changes focused on the current task.
- Preserve existing uncommitted user changes.
- Use descriptive commit messages.
- Avoid committing generated artifacts unless explicitly required.
- Never rewrite shared Git history without authorization.
- Never force-push without explicit authorization.
- Do not push or merge changes unless authorized by the maintainer.

Use a dedicated task branch when appropriate.

## 15. Task Completion Report

At the completion of each task, report:

- Objective.
- Implementation summary.
- Files created or modified.
- Applicable requirement identifiers.
- Applicable ADRs.
- Tests and validation results.
- Decisions and assumptions.
- Known limitations.
- Security considerations.
- Remaining work or blockers.

Clearly distinguish completed work from proposed future work.

Never claim functionality is complete when it has not been implemented or validated.

## 16. Licensing and Dependency Compliance

dvwrkspc is licensed under the Apache License, Version 2.0 (SPDX: Apache-2.0).

All contributors and AI coding agents must:

- Respect the project's Apache-2.0 license.
- Evaluate dependency license compatibility before introducing dependencies.
- Preserve required third-party copyright and attribution notices.
- Include required third-party license texts and notices when distributing software.
- Avoid introducing dependencies with licensing obligations that conflict with the project's distribution model.
- Report licensing concerns to the maintainer.
- Never modify the project's license without explicit maintainer approval.

The licensing requirements also apply to distributed container images and bundled third-party components.

## 17. Maintainer Authority

The maintainer retains authority over:

- Product intent.
- Product scope.
- Requirement changes.
- Significant architectural decisions.
- Project licensing.
- Security policy changes.
- Releases and merge approvals.

AI coding agents may propose improvements but must not silently redefine these decisions.
Repository documentation, comments, and source code must use formal English, except for translation files.

## Developer Skills

Discover available repository skills under `.agents/skills/` and consult [the skill catalog](docs/skills.md). Select the minimum relevant combination and apply specialized skills when appropriate. Follow project requirements and accepted ADRs, and report significant validation gaps. Do not load every skill for every task.
