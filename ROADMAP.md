# Roadmap

Phase 1 foundation acceptance checks have passed and the changes are awaiting manual review. Later phases remain planned.

- **Phase 0 — Documentation and architecture:** consistent architecture, security boundaries, ADRs, and explicit open questions reviewed.
- **Phase 1 — Rust server foundation (ready for manual review):** server builds and runs, configuration and health endpoint tested, SQLite persistence and migrations verified.
- **Phase 2 — Authentication and device enrollment:** chosen authentication and proof of key ownership tested; device registration, association, revocation and audit records work.
- **Phase 3 — SSH access and public key provisioning:** authorized ProxyJump works with verified host keys; unauthorized forwarding and revoked new connections are denied; session behavior tested.
- **Phase 4 — Workspace lifecycle management:** create, start, stop, restart, delete, inspect and list workspaces with isolation and failure recovery tested.
- **Phase 5 — Web management and developer experience:** portal supports core workflows; manual SSH and VS Code setup documented and tested.
- **Phase 6 — AI agent integration:** documented authenticated API supports external agents with scoped permissions and audit tests.
- **Phase 7 — PostgreSQL and scalability:** PostgreSQL support and migration strategy tested; scalability decisions supported by evidence.

## Phase 1 minimum scope and acceptance

Using the accepted HTTP framework, database access library, and application structure, establish a minimal Rust management server with configurable settings, a health endpoint, SQLite initialization, and versioned migrations. Relevant requirements include FR-PLT-001 through FR-PLT-005. Do not expose protected management operations before authentication and authorization are designed.

Acceptance requires a repeatable build; documented configuration and startup; a health request that returns the expected response; automated checks for configuration failures and health behavior; and a migration and persistence check across a restart. Run formatting, lint, and tests where available, and document limitations. The current foundation provides the health endpoint, configuration, SQLite initialization, and migration checks; workspace management remains future work.
