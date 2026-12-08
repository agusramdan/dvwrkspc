# Developer skill catalog

Repository-local skills are original. Select the smallest relevant combination; read each linked skill before use. Priorities describe expected project relevance, not an instruction to load skills automatically.

| Skill | Purpose and activation | Priority | Related skills | Coverage |
| --- | --- | --- | --- | --- |
| [requirements-planning](../.agents/skills/requirements-planning/SKILL.md) | Analyze requirements or plan a nontrivial development task. | P0 | software-architecture | Requirements analysis; task planning |
| [software-architecture](../.agents/skills/software-architecture/SKILL.md) | Evaluate or propose software architecture and significant design decisions. | P0 | security-review | Software architecture |
| [code-simplification](../.agents/skills/code-simplification/SKILL.md) | Reduce unnecessary complexity while preserving behavior and security. | P0 | refactoring | Code simplification; Ponytail principles |
| [code-review](../.agents/skills/code-review/SKILL.md) | Review a code or configuration change for actionable defects. | P0 | test-engineering | Code review |
| [refactoring](../.agents/skills/refactoring/SKILL.md) | Restructure existing code without intended behavior changes. | P1 | code-simplification | Refactoring |
| [debugging](../.agents/skills/debugging/SKILL.md) | Investigate a reproducible failure or unexpected behavior. | P0 | rust-testing | Debugging |
| [rust-development](../.agents/skills/rust-development/SKILL.md) | Implement or maintain Rust code including asynchronous tasks. | P0 | rust-testing | Rust developer; Rust async |
| [rust-testing](../.agents/skills/rust-testing/SKILL.md) | Write or assess Rust unit, integration, regression or concurrency tests. | P0 | test-engineering | Rust testing |
| [performance-analysis](../.agents/skills/performance-analysis/SKILL.md) | Investigate a measured performance or resource-use problem. | P2 | rust-development | Rust performance |
| [api-development](../.agents/skills/api-development/SKILL.md) | Design, implement or review an HTTP API. | P1 | security-review | API development |
| [database-development](../.agents/skills/database-development/SKILL.md) | Design or change relational database schemas, queries or versioned migrations. | P1 | rust-testing | Database development; database migration |
| [frontend-development](../.agents/skills/frontend-development/SKILL.md) | Build or review a user-facing web interface. | P2 | api-development | Frontend development |
| [container-development](../.agents/skills/container-development/SKILL.md) | Develop or review Docker, Compose or Dev Container configurations. | P1 | security-review | Docker development; Dev Container development |
| [linux-integration](../.agents/skills/linux-integration/SKILL.md) | Implement or review Linux processes, filesystem access or subprocesses. | P1 | security-review | Linux development |
| [openssh-integration](../.agents/skills/openssh-integration/SKILL.md) | Implement or review OpenSSH bastion, key provisioning or ProxyJump integration. | P1 | security-review | OpenSSH integration |
| [git-workflow](../.agents/skills/git-workflow/SKILL.md) | Inspect repository state or prepare a commit, branch or pull request. | P0 | code-review | Git workflow |
| [security-review](../.agents/skills/security-review/SKILL.md) | Assess security or design authentication and authorization. | P0 | dependency-licensing | Security review; authentication and authorization |
| [dependency-licensing](../.agents/skills/dependency-licensing/SKILL.md) | Add, update or review dependencies and their license obligations. | P0 | operations-delivery | Dependency management; license compliance |
| [test-engineering](../.agents/skills/test-engineering/SKILL.md) | Plan or evaluate a test strategy and acceptance coverage. | P0 | rust-testing | Test engineering |
| [engineering-documentation](../.agents/skills/engineering-documentation/SKILL.md) | Write or update technical, operational or architecture documentation. | P0 | software-architecture | Technical documentation |
| [operations-delivery](../.agents/skills/operations-delivery/SKILL.md) | Design or review observability, CI pipelines or release readiness. | P1 | dependency-licensing | Observability; CI/CD; release engineering |

## Suggested combinations

- Feature development: requirements-planning, rust-development, test-engineering.
- Bug fixing: debugging, rust-testing.
- Architecture design: requirements-planning, software-architecture, security-review.
- Code review: code-review, security-review, test-engineering as applicable.
- Database development: database-development, rust-testing, dependency-licensing.
- Security review: security-review and the relevant infrastructure skill.
- Infrastructure development: container-development or openssh-integration, linux-integration, security-review.
- Release preparation: operations-delivery, dependency-licensing, git-workflow.

## Consolidation and external skills

Closely related workflows are consolidated in the coverage column. All listed repository skills are original and self-contained. The available Ponytail code-simplification skill is an optional external alternative; it is not bundled or guaranteed to be available in other environments. No external skill or script was imported.
