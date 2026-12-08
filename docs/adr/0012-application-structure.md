# Initial application structure

## Status

Proposed

## Context

The server needs a small, maintainable initial structure.

## Decision

Propose a small binary with configuration, HTTP health handling, and SQLite initialization; introduce modules only as needed.

## Rationale

A small structure limits speculative abstraction while keeping responsibilities clear.

## Consequences

Implementation depends on maintainer approval and a concrete dependency and security review.

## Alternatives considered

A single source file, a multi-crate workspace, or a layered framework.
