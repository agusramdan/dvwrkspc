# Single management container

## Status

Accepted

## Context

V1 should be straightforward to deploy.

## Decision

Target a single management container; workspace containers remain separate.

## Rationale

Reduces initial operational complexity.

## Consequences

Multiple management components share a container; privilege boundaries require care.

## Alternatives considered

Separate management microservices.
