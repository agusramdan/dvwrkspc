# Rust database access library

## Status

Proposed

## Context

Version 1 requires persistent SQLite access and migrations.

## Decision

Evaluate SQLx for SQLite access; defer selection until maintainer approval.

## Rationale

SQLx supports SQLite and PostgreSQL, but introduces dependencies and should not drive premature database abstraction.

## Consequences

Implementation depends on maintainer approval and a concrete dependency and security review.

## Alternatives considered

rusqlite, Diesel, and direct SQLite bindings.
