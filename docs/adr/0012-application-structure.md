# Initial application structure

## Status

Accepted

## Context

The server needs a small, maintainable initial structure.

## Decision

Use a small binary with configuration, HTTP health handling, and SQLite initialization; introduce modules only as needed.

## Rationale

A small structure limits speculative abstraction while keeping responsibilities clear.

## Consequences

Keep the initial structure small and introduce modules when justified. Review dependencies and security as functionality grows.

## Alternatives considered

A single source file, a multi-crate workspace, or a layered framework.
