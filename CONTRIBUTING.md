# Contributing

Before contributing, read the [project intent](INTENT.md), [product requirements](docs/requirements.md), [architecture](docs/architecture.md), applicable [architecture decision records](docs/adr/README.md), and [agent instructions](AGENTS.md). Discuss substantial changes with the maintainers and document significant decisions. Keep changes focused, preserve existing behavior unless a change is intended, and introduce dependencies only when justified.

## Validation

Run the checks relevant to your change from the repository root. For Rust changes, the standard checks are:

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
```

Describe the checks performed and any failures, skipped checks, or limitations in your contribution.

## Licensing

The project is licensed under the [Apache License 2.0](LICENSE). Review dependency licenses before adding them, and preserve applicable third-party copyright and attribution notices. Consult the [third-party license review](docs/third-party-licenses.md) when preparing a distribution. A Contributor License Agreement is not required at this stage.
