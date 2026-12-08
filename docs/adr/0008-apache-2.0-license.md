# Use Apache License 2.0

## Status

Accepted

## Context

The project needs clear open-source terms for personal, commercial, enterprise, self-hosted and managed cloud use.

## Decision

License the open-source core under Apache License 2.0 (SPDX: Apache-2.0). No Contributor License Agreement is required at this stage. Do not add proprietary or source-available terms or further licensing restrictions to the core.

## Rationale

Apache-2.0 is a permissive open-source license that supports the intended uses and includes an express patent license.

## Consequences

Distributions must comply with the license, including applicable attribution and notice requirements. Preserve required third-party notices and review dependency license compatibility before introducing dependencies. The Cargo package declares the SPDX identifier.

## Alternatives considered

Other permissive and copyleft licenses, proprietary terms and source-available licensing were considered; the maintainer selected Apache-2.0 for the core.
