# Rust HTTP framework

## Status

Proposed

## Context

An HTTP framework is needed for the management API.

## Decision

Evaluate Axum as the initial candidate; defer selection until maintainer approval.

## Rationale

Axum integrates with the Rust asynchronous ecosystem; a framework adds dependencies and operational considerations.

## Consequences

Implementation depends on maintainer approval and a concrete dependency and security review.

## Alternatives considered

Actix Web, other frameworks, and a minimal HTTP implementation.
