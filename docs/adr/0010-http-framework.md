# Rust HTTP framework

## Status

Accepted

## Context

An HTTP framework is needed for the management API.

## Decision

Use Axum with the Tokio runtime for the management HTTP API.

## Rationale

Axum integrates with the Rust asynchronous ecosystem; a framework adds dependencies and operational considerations.

## Consequences

The server depends on Axum and Tokio. Review dependency licenses and security when updating them. Authentication and authorization require separate design and must not be assumed to be provided by the framework.

## Alternatives considered

Actix Web, other frameworks, and a minimal HTTP implementation.
