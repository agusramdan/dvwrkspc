# Use Dev Containers and Docker Compose

## Status

Accepted

## Context

Workspace topologies can contain several services.

## Decision

Use Docker Engine, Compose, Git and the official Dev Container CLI.

## Rationale

Reuse established tools and project configuration.

## Consequences

Docker access is privileged and requires a security model.

## Alternatives considered

Custom container orchestration.
