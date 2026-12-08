# PostgreSQL management database support in Version 2

## Status

Accepted

## Context

Version 1 uses embedded SQLite; the requirements specify PostgreSQL support in Version 2.

## Decision

Introduce PostgreSQL management database support in Version 2, with a documented migration path. Do not require it for Version 1.

## Rationale

This preserves a simple initial deployment while establishing a future database direction.

## Consequences

Avoid unnecessary coupling to SQLite, but do not introduce speculative multi-database abstractions. Migration and operational details require further design.

## Alternatives considered

Requiring PostgreSQL in Version 1 or retaining SQLite as the only supported database.
