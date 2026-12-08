# Task: Establish Developer Skill Foundation

## Project

- Name: dvwrkspc
- Repository: https://github.com/agusramdan/dvwrkspc
- Primary language: Rust
- License: Apache-2.0

## Role

Act as a senior software engineer, software architect, and AI agent skill designer.

Establish a comprehensive, reusable developer skill collection that enables Codex to perform professional software development throughout the software development lifecycle.

## 1. Repository Discovery

Before making changes:

- Inspect the current repository.
- Read AGENTS.md.
- Read INTENT.md.
- Read docs/requirements.md.
- Read docs/architecture.md.
- Read ROADMAP.md if available.
- Read applicable ADRs.
- Inspect existing skills and development conventions.
- Identify available built-in skills, including $skill-creator.

Preserve existing user changes and existing valid skills.

Do not assume that planned functionality has already been implemented.

## 2. Objective

Create a repository-scoped collection of Agent Skills covering:

- Requirements analysis.
- Development planning.
- Software architecture.
- Software implementation.
- Code simplification.
- Code review.
- Refactoring.
- Debugging.
- Testing.
- Security.
- Database development.
- Infrastructure integration.
- Documentation.
- Continuous integration.
- Software delivery and maintenance.

The skills must help Codex work as a responsible, independent software developer while respecting maintainer authority.

## 3. Skill Creation Standard

Use the currently supported Codex Agent Skills specification.

Consult the official documentation and use $skill-creator when available.

Store repository-scoped skills under:

`.agents/skills/<skill-name>/SKILL.md`

Each skill must have valid YAML front matter containing at least:

- name
- description

The description must clearly identify when the skill should be used.

Each skill should define, as applicable:

- Purpose.
- Activation conditions.
- Required inputs.
- Workflow.
- Engineering principles.
- Constraints.
- Validation procedures.
- Expected output.
- Completion criteria.
- Common failure modes.

Use lowercase kebab-case skill names.

Prefer concise, actionable instructions over lengthy theoretical explanations.

Use progressive disclosure. Place extensive technical references in optional reference files rather than unnecessarily expanding SKILL.md.

Create scripts, templates, assets, and additional references only when they provide measurable practical value.

Do not create empty directories or placeholder resources.

## 4. Skill Design Principles

All skills must follow these principles:

- Correctness before optimization.
- Security by design.
- Simplicity over unnecessary abstraction.
- Maintainability over cleverness.
- Evidence over assumptions.
- Explicit validation over unsupported claims.
- Incremental development.
- Minimal necessary dependencies.
- Respect for established standards.
- Reuse mature software where practical.
- Preserve existing behavior unless explicitly requested otherwise.
- Preserve existing user changes.

Do not duplicate general repository policies across every skill.

Repository-specific instructions belong in AGENTS.md and project documentation.

Reusable engineering workflows belong in skills.

Skills must not override accepted requirements, architectural decisions, security policies, or maintainer authority.

## 5. Software Engineering Skills

### 5.1. requirements-analysis

Priority: P0

Responsibilities:

- Analyze product intent and requirements.
- Identify ambiguities and inconsistencies.
- Define measurable acceptance criteria.
- Identify functional and non-functional requirements.
- Maintain requirement traceability.
- Distinguish confirmed requirements from assumptions.
- Identify scope boundaries and dependencies.

### 5.2. task-planning

Priority: P0

Responsibilities:

- Break down development tasks into manageable steps.
- Identify dependencies and blockers.
- Define implementation scope.
- Establish validation and completion criteria.
- Avoid unnecessary implementation planning for trivial changes.
- Adjust plans when evidence invalidates assumptions.

### 5.3. software-architecture

Priority: P0

Responsibilities:

- Evaluate architectural alternatives.
- Define module responsibilities and boundaries.
- Identify trust boundaries.
- Evaluate operational complexity.
- Document architectural trade-offs.
- Propose ADRs when appropriate.
- Avoid premature distributed architecture.
- Respect accepted architectural decisions.

Do not accept significant architectural decisions without maintainer approval.

### 5.4. code-simplification

Priority: P0

Apply the Ponytail engineering philosophy.

Responsibilities:

- Remove unnecessary abstraction.
- Reduce unnecessary dependencies.
- Eliminate speculative functionality.
- Prefer concrete implementations when appropriate.
- Avoid premature optimization.
- Simplify control flow.
- Avoid excessive layering.
- Preserve required behavior, public contracts, and security guarantees.

Do not confuse fewer lines of code with better software.

### 5.5. code-review

Priority: P0

Responsibilities:

- Review correctness.
- Identify regressions.
- Identify security risks.
- Review error handling.
- Review concurrency behavior.
- Identify maintainability problems.
- Verify requirement coverage.
- Evaluate test adequacy.

Report findings by severity and include relevant file and line references.

Distinguish confirmed defects from possible risks.

### 5.6. refactoring

Priority: P1

Responsibilities:

- Improve code structure without unintentionally changing behavior.
- Identify duplicated logic.
- Simplify responsibilities.
- Improve naming and readability.
- Preserve public interfaces unless changes are approved.
- Establish regression protection before significant refactoring.
- Validate behavior after changes.

### 5.7. debugging

Priority: P0

Responsibilities:

- Reproduce reported problems.
- Collect relevant evidence.
- Inspect logs and error messages.
- Develop and test hypotheses.
- Identify root causes.
- Implement targeted fixes.
- Add regression tests.
- Verify the actual problem is resolved.

Avoid speculative changes without supporting evidence.

### 5.8. technical-documentation

Priority: P0

Responsibilities:

- Maintain technical documentation.
- Write clear architecture documentation.
- Create and update ADRs.
- Document public interfaces.
- Maintain operational instructions.
- Document configuration and prerequisites.
- Distinguish planned functionality from implemented functionality.
- Keep documentation consistent with source code.

## 6. Rust Development Skills

### 6.1. rust-developer

Priority: P0

Responsibilities:

- Implement idiomatic Rust applications.
- Prefer safe Rust.
- Apply ownership and borrowing correctly.
- Use appropriate data structures.
- Prefer enums and structured types where useful.
- Implement meaningful error handling.
- Avoid unnecessary cloning and allocation.
- Avoid unnecessary traits, macros, and generics.
- Maintain clear module boundaries.
- Follow Cargo conventions.
- Introduce dependencies only when justified.

### 6.2. rust-async

Priority: P1

Responsibilities:

- Implement asynchronous Rust correctly.
- Avoid blocking asynchronous executor threads.
- Manage task cancellation.
- Apply appropriate timeouts.
- Bound concurrency.
- Handle partial failures.
- Manage shared state safely.
- Avoid unnecessary task spawning.
- Prevent resource leaks.
- Respect the accepted asynchronous runtime.

### 6.3. rust-testing

Priority: P0

Responsibilities:

- Create unit tests.
- Create integration tests.
- Create regression tests.
- Test error conditions.
- Test boundary conditions.
- Test concurrency where applicable.
- Use deterministic test strategies.
- Minimize unnecessary mocking.
- Validate observable behavior.

### 6.4. rust-performance

Priority: P2

Responsibilities:

- Establish performance baselines.
- Identify bottlenecks through measurement.
- Analyze unnecessary allocations.
- Evaluate CPU and memory consumption.
- Evaluate asynchronous contention.
- Design reproducible benchmarks.
- Optimize only demonstrated bottlenecks.
- Compare measurements before and after optimization.

Do not sacrifice correctness or security for performance.

## 7. Backend and Database Skills

### 7.1. api-development

Priority: P1

Responsibilities:

- Design maintainable HTTP APIs.
- Define request and response models.
- Validate inputs.
- Enforce authentication and authorization.
- Use consistent error responses.
- Consider API compatibility.
- Design pagination where required.
- Apply idempotency where appropriate.
- Document API contracts.
- Test API behavior and authorization boundaries.

Do not impose unnecessary API frameworks or standards.

### 7.2. database-development

Priority: P1

Responsibilities:

- Design relational database schemas.
- Define appropriate constraints.
- Use parameterized queries.
- Apply transactions.
- Preserve data integrity.
- Manage indexes based on actual query patterns.
- Handle concurrency appropriately.
- Evaluate database-specific behavior.
- Avoid premature database abstraction.

For dvwrkspc, respect SQLite for Version 1 and PostgreSQL support for Version 2.

### 7.3. database-migration

Priority: P1

Responsibilities:

- Create versioned database migrations.
- Evaluate compatibility.
- Preserve existing data.
- Identify destructive schema changes.
- Define migration validation.
- Document backup and recovery requirements.
- Plan migration rollback or forward recovery where appropriate.
- Validate migration behavior against representative data.

Never perform destructive database operations without appropriate authorization.

### 7.4. frontend-development

Priority: P2

Responsibilities:

- Build maintainable web interfaces.
- Support responsive layouts.
- Apply accessibility principles.
- Validate user inputs.
- Represent loading, success, failure, and empty states.
- Preserve secure session handling.
- Avoid unnecessary frontend dependencies.
- Follow the project's accepted frontend architecture.

Do not select a frontend framework without following the applicable architectural decision process.

## 8. Infrastructure Development Skills

### 8.1. docker-development

Priority: P1

Responsibilities:

- Create maintainable Dockerfiles.
- Configure Docker Compose environments.
- Manage container lifecycle.
- Manage persistent storage.
- Configure container health checks.
- Evaluate network isolation.
- Apply least-privilege principles.
- Protect secrets.
- Evaluate image provenance and security.
- Document deployment prerequisites.

Do not grant unnecessary container privileges or unrestricted Docker socket access.

### 8.2. linux-development

Priority: P1

Responsibilities:

- Integrate with Linux system facilities.
- Manage process lifecycles.
- Handle filesystem permissions.
- Handle signals and graceful shutdown.
- Execute external processes safely.
- Manage subprocess output and failures.
- Validate paths and filesystem boundaries.
- Avoid unsafe shell interpolation.
- Consider portability where relevant.

### 8.3. openssh-integration

Priority: P1

Responsibilities:

- Integrate existing OpenSSH implementations.
- Support standard SSH client configurations.
- Support authorized ProxyJump connectivity.
- Manage public key authorization.
- Preserve SSH host identity verification.
- Evaluate forwarding restrictions.
- Validate access revocation behavior.
- Distinguish new connection revocation from active session termination.

Do not implement custom SSH protocols or cryptographic mechanisms.

### 8.4. devcontainer-development

Priority: P1

Responsibilities:

- Work with the Dev Container Specification.
- Integrate existing Dev Container tooling.
- Support single-container and multi-container environments.
- Validate environment definitions.
- Consider lifecycle hooks.
- Evaluate workspace storage and networking.
- Document supported specification features.
- Identify configuration and privilege risks.

Do not treat arbitrary repository-controlled development environment configurations as inherently trusted.

### 8.5. git-workflow

Priority: P0

Responsibilities:

- Inspect repository state before changes.
- Preserve existing user changes.
- Work with branches and worktrees.
- Create focused changes.
- Review diffs.
- Prepare descriptive commits.
- Prepare pull request descriptions.
- Identify merge conflicts.
- Preserve shared Git history.

Do not push, force-push, merge, or rewrite shared history without appropriate authorization.

## 9. Security and Quality Skills

### 9.1. security-review

Priority: P0

Responsibilities:

- Identify trust boundaries.
- Review authentication and authorization.
- Review credential handling.
- Review input validation.
- Review filesystem access.
- Review process execution.
- Review container privilege boundaries.
- Review workspace isolation.
- Identify dependency and supply-chain risks.
- Document residual security risks.
- Recommend appropriate mitigations.

Perform security validation only against authorized environments.

Do not weaken security controls to simplify implementation.

### 9.2. authentication-authorization

Priority: P1

Responsibilities:

- Design secure identity handling.
- Evaluate authentication mechanisms.
- Implement authorization policies.
- Apply deny-by-default principles.
- Enforce least privilege.
- Manage session and token lifecycles.
- Support credential revocation.
- Evaluate delegated identities.
- Test authorization boundaries.
- Reuse established security libraries.

Avoid custom cryptographic implementations.

### 9.3. dependency-management

Priority: P0

Responsibilities:

- Evaluate whether new dependencies are necessary.
- Inspect dependency maintenance status.
- Evaluate compatibility.
- Review dependency feature flags.
- Minimize dependency footprint.
- Evaluate security advisories.
- Manage dependency upgrades.
- Review transitive dependencies.
- Preserve reproducible dependency resolution.
- Evaluate licensing obligations.

Do not introduce unnecessary packages or tools.

### 9.4. license-compliance

Priority: P0

Responsibilities:

- Respect the project's declared license.
- Evaluate dependency licensing obligations.
- Identify required attribution notices.
- Identify third-party license requirements.
- Evaluate software and container image distribution obligations.
- Document licensing concerns.
- Preserve copyright notices.

The dvwrkspc project license is Apache-2.0.

Do not modify the project license without maintainer approval.

Do not make unsupported claims about legal compatibility.

### 9.5. test-engineering

Priority: P0

Responsibilities:

- Define test strategies.
- Map tests to requirements.
- Establish acceptance tests.
- Identify missing regression coverage.
- Evaluate integration test requirements.
- Test failure scenarios.
- Test security boundaries.
- Identify unreliable tests.
- Define reproducible validation procedures.

Do not create tests solely to increase coverage metrics.

## 10. Operations and Delivery Skills

### 10.1. observability

Priority: P1

Responsibilities:

- Implement structured logging.
- Define health and readiness checks.
- Provide meaningful diagnostics.
- Track operation failures.
- Evaluate metrics requirements.
- Preserve useful error context.
- Avoid logging sensitive information.
- Support operational troubleshooting.

Avoid introducing unnecessary monitoring infrastructure.

### 10.2. ci-cd

Priority: P1

Responsibilities:

- Design reproducible build pipelines.
- Automate formatting and lint checks.
- Automate testing.
- Validate application and container builds.
- Evaluate dependency security checks.
- Apply least-privilege pipeline permissions.
- Protect CI credentials.
- Document infrastructure requirements.

Do not deploy, publish artifacts, or change external infrastructure without authorization.

### 10.3. release-engineering

Priority: P2

Responsibilities:

- Maintain software versioning.
- Evaluate release readiness.
- Prepare changelogs.
- Validate release artifacts.
- Evaluate upgrade compatibility.
- Verify licensing and attribution requirements.
- Document release procedures.
- Prepare rollback and recovery procedures.

Do not publish releases without maintainer authorization.

## 11. Skill Overlap Management

The preceding list defines required capability coverage, not an unconditional requirement to create 29 separate skill directories.

Evaluate overlapping responsibilities.

Combine closely related skills when doing so improves activation accuracy, maintainability, and reuse.

Keep specialized skills separate when they support genuinely different workflows.

For example:

- Rust testing focuses on Rust-specific test implementation.
- Test engineering focuses on overall validation strategy.
- Code review identifies problems.
- Refactoring improves existing code.
- Code simplification reduces unnecessary complexity.

Reuse existing suitable skills when available.

Do not create redundant persona-only skills that add no actionable workflow.

Document any consolidation and demonstrate that all requested capabilities remain covered.

## 12. External Skill Reuse

Before importing external skills:

- Inspect their source.
- Verify provenance.
- Evaluate maintenance status.
- Inspect bundled scripts and executable resources.
- Evaluate security implications.
- Evaluate licensing obligations.
- Identify unnecessary external dependencies.

Prefer trusted, maintained sources.

Use the installed skill creator and existing approved skills when available.

Do not install unknown external packages or execute unreviewed third-party scripts automatically.

Create original skills when suitable existing skills are unavailable.

## 13. Skill Catalog

Create a concise skill catalog at:

`docs/skills.md`

For each skill, document:

- Name.
- Purpose.
- Priority.
- Activation conditions.
- Skill directory.
- Related skills.
- Whether it is original, reused, or adapted.

Document recommended skill combinations for:

- Feature development.
- Bug fixing.
- Architecture design.
- Code review.
- Database development.
- Security review.
- Infrastructure development.
- Release preparation.

The catalog must reflect the actual skills created or discovered.

Do not claim unavailable skills are installed.

## 14. AGENTS.md Integration

Review AGENTS.md and add a concise Developer Skills section.

The section should instruct Codex to:

- Discover available repository skills.
- Select skills relevant to the current task.
- Use only the minimum necessary combination of skills.
- Apply specialized skills when appropriate.
- Report significant validation gaps.
- Follow repository requirements and accepted ADRs.

Do not load every skill for every task.

Do not duplicate skill contents in AGENTS.md.

Preserve unrelated instructions in AGENTS.md.

## 15. Validation Standards

Validate every created skill.

Check:

- Required SKILL.md exists.
- YAML front matter is valid.
- Skill name is unique.
- Name matches its directory.
- Description clearly identifies activation conditions.
- Instructions define an actionable workflow.
- References point to existing resources.
- No broken internal links.
- No unnecessary duplication.
- No conflicting project policies.
- No unsupported assumptions about installed tools.
- No unnecessary executable scripts.
- No embedded secrets.
- No unauthorized external actions.

Use the available skill validation tooling when provided.

Perform representative activation and workflow checks where possible.

For example:

- Implement a small Rust feature.
- Review an existing change.
- Investigate a failing test.
- Propose an architecture decision.
- Review a database migration.
- Review a Docker Compose configuration.
- Evaluate release readiness.

These examples are skill-validation scenarios, not authorization to modify application code or external infrastructure.

Clearly distinguish static validation from actual Codex activation testing.

## 16. Rust Validation Guidelines

Rust-related skills should support the applicable project validation commands:

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

Adapt commands to the actual repository, available tools, and feature compatibility.

Do not introduce mandatory validation tools solely for this skill collection.

Do not claim commands succeeded unless they were executed successfully.

## 17. Project Constraints

Respect the established dvwrkspc direction:

- Rust implementation.
- Apache-2.0 license.
- SQLite for Version 1.
- PostgreSQL support for Version 2.
- Lightweight single-container management deployment.
- Reuse existing OpenSSH.
- Docker Engine and Docker Compose.
- Dev Container Specification.
- Git integration.
- Native SSH connectivity.
- Optional client automation.
- Independent external AI coding agents.
- Incremental development.
- Minimal operational complexity.

Treat proposed technologies as proposals until accepted through the appropriate project decision process.

Keep these project-specific constraints in project documentation rather than duplicating them in generic skills.

## 18. Scope Restrictions

This task is limited to creating and integrating developer skills.

Do not:

- Implement the Rust application.
- Implement future product features.
- Change product intent.
- Change confirmed requirements.
- Change accepted ADRs.
- Select unresolved architectural technologies.
- Introduce unnecessary runtime dependencies.
- Modify global Codex configuration.
- Install skills globally.
- Overwrite existing valid skills without authorization.
- Change CI/CD pipelines.
- Push or merge changes without authorization.
- Publish releases.

Repository-local skill creation and the documentation changes described in this task are authorized.

## 19. Definition of Done

The task is complete when:

- Required developer capabilities are covered.
- Reusable skills are created or suitable existing skills are identified.
- Skill definitions follow the supported Codex specification.
- Skills have clear, focused activation descriptions.
- Skills contain actionable workflows.
- Skill overlap is minimized.
- Project instructions remain consistent.
- docs/skills.md documents available skills.
- AGENTS.md contains appropriate skill-selection guidance.
- Available validation checks have been executed.
- Limitations and unresolved issues are documented.

## 20. Final Report

Provide a report containing:

1. Executive summary.
2. Skills created.
3. Existing skills reused.
4. Skills consolidated or omitted and reasons.
5. Capability coverage matrix.
6. Repository directory structure.
7. Files created or modified.
8. AGENTS.md changes.
9. Validation results.
10. Recommended skill combinations.
11. Security and licensing considerations.
12. Assumptions and decisions.
13. Known limitations.
14. Remaining issues and blockers.

Report the actual results, not merely the proposed plan.

Begin by inspecting the repository, then proceed with creating and validating the skills within the authorized scope.

Do not stop after providing recommendations.