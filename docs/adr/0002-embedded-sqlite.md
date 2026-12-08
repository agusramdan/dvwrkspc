# Use embedded SQLite in V1

## Status

Accepted

## Context

Simple self-hosting should not require a database server.

## Decision

Use SQLite persisted on a Docker volume; consider PostgreSQL in V2.

## Rationale

Reduces operational requirements.

## Consequences

Database-specific details must not leak into business logic.

## Alternatives considered

PostgreSQL in V1.
