# Rust database access library

## Status

Accepted

## Context

Version 1 requires persistent SQLite access and migrations.

## Decision

Use SQLx with SQLite and versioned migrations in Version 1. PostgreSQL support and migration remain future work.

## Rationale

SQLx supports SQLite and PostgreSQL, but introduces dependencies and should not drive premature database abstraction.

## Consequences

Review dependencies and their licenses. SQLite and PostgreSQL differ; future migration requires separate design and testing.

## Alternatives considered

rusqlite, Diesel, and direct SQLite bindings.
