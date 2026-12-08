# Reuse OpenSSH

## Status

Accepted

## Context

Standard secure remote access is required.

## Decision

Use existing OpenSSH with ProxyJump and restricted forwarding.

## Rationale

Reuses mature infrastructure and standard clients.

## Consequences

Authorization, trust distribution and isolation still need design and validation.

## Alternatives considered

A custom SSH server.
