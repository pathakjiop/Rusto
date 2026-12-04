# Rusto

Build Android and iOS apps in Rust, with an Expo-inspired developer experience.
Rusto will use Dioxus for UI and development builds, with native device modules
bridged through UniFFI. It does not provide a scan-and-run preview app.

**Current implementation: milestone 1 — CLI and environment diagnostics.**
`rusto doctor`, `--help`, and `--version` work. App creation, mobile builds and
native modules are not implemented yet. See [progress](docs/PROGRESS.md) for
validation evidence and the next acceptance gate.

## Run locally

Rust 1.88 or newer is required. From this checkout:

```sh
cargo run -p rusto-cli -- --help
cargo run -p rusto-cli -- doctor
cargo run -p rusto-cli -- doctor --platform android --verbose
cargo run -p rusto-cli -- doctor --json
```

For an installed local command:

```sh
cargo install --path crates/rusto-cli --locked
rusto doctor
```

The crates are not published. Do not use `cargo install rusto-cli` from a registry
yet. If dependencies are cached, append `--offline` to Cargo commands.

## What doctor checks

- Rust/Cargo versions and the required Android Rust targets.
- Dioxus CLI 0.7 and cargo-ndk installation/version checks (provisional ranges).
- SDK discovery through environment variables or standard installation paths.
- SDK platform and build tools contents, NDK metadata and host compiler.
- JDK runtime and compiler, respecting `JAVA_HOME`.
- ADB and device states, including unauthorized/offline devices.
- On macOS: iOS Rust targets, Xcode, command-line tools, SDK and simulator query.

It prints repair instructions without installing software or modifying settings.
ADB may start its normal local daemon. Each tool invocation times out after 15
seconds. `--quiet` hides passing checks; `--verbose` shows details. `--json`
always emits the entire structured report, even with `--quiet`.

Exit codes: **0** all required checks pass, **1** a check or I/O operation fails,
**2** invalid command-line arguments. Toolchain readiness is not a guarantee that
an app can build: the native pipeline has its own later acceptance tests.

## Development

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check licenses
```

CI is configured for Windows, Linux and macOS. A separate license job uses
`cargo-deny`. Simulated-machine tests exercise both installed and missing
Android tooling without changing your environment. They do not replace
an actual Android emulator test.

The workspace contains `rusto-cli` (argument parsing and output) and
`rusto-build` (environment probing and diagnosis). Other crates will be introduced
when their milestone starts, rather than shipping empty implementations.

## Documentation

- [Getting started](docs/getting-started.md)
- [Architecture](docs/architecture.md)
- [Progress and blockers](docs/PROGRESS.md)
- [Specification deviations and verified references](docs/DEVIATIONS.md)
- [Troubleshooting](docs/troubleshooting.md)

Licensed under MIT OR Apache-2.0; see [LICENSE](LICENSE).
