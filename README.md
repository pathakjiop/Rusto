<p align="center">
  <img src="docs/assets/hero.svg" alt="Rusto — Build Android and iOS apps in Rust" width="100%">
</p>

<p align="center">
  <a href="docs/getting-started.md">Getting Started</a> &nbsp;&middot;&nbsp;
  <a href="docs/project-creation.md">Project Creation</a> &nbsp;&middot;&nbsp;
  <a href="docs/architecture.md">Architecture</a> &nbsp;&middot;&nbsp;
  <a href="docs/PROGRESS.md">Progress</a> &nbsp;&middot;&nbsp;
  <a href="docs/DEVIATIONS.md">Deviations</a> &nbsp;&middot;&nbsp;
  <a href="docs/troubleshooting.md">Troubleshooting</a>
</p>

---

Rusto is a local CLI toolkit for building Android and iOS applications in Rust, using Dioxus for UI and UniFFI for native device modules. It takes an Expo-inspired project and toolchain workflow without relying on a scan-and-run preview app.

> [!NOTE]
> **Current implementation: environment diagnostics and project creation.**
> `rusto create` generates a Dioxus 0.7.10 counter app with configuration, styles, and assets. The scaffolder is tested, while compiling the generated app locally remains blocked by unavailable Dioxus dependencies. Milestone 2 is not yet accepted; mobile builds and native modules are not implemented. See [progress](docs/PROGRESS.md).

## Architecture

<p align="center">
  <img src="docs/assets/architecture.svg" alt="Rusto workspace architecture and milestone boundary" width="100%">
</p>

The workspace currently ships `rusto-cli` (argument parsing, prompts, and output formatting) and `rusto-build` (bounded subprocess probing, toolchain diagnostics, and embedded template generation). Additional crates (`rusto-core`, `rusto-module-api`, `rusto-codegen`) will be added when their milestones begin rather than shipping empty stubs.

## Run locally

Rust **1.88** or newer is required. From this checkout:

```sh
cargo run -p rusto-cli -- --help
cargo run -p rusto-cli -- doctor
cargo run -p rusto-cli -- doctor --platform android --verbose
cargo run -p rusto-cli -- doctor --json
cargo run -p rusto-cli -- create my-app --yes --no-git
```

Install the local binary directly from source:

```sh
cargo install --path crates/rusto-cli --locked
rusto doctor
```

The crates are not published to crates.io yet—do not run `cargo install rusto-cli` from a registry. Append `--offline` to Cargo commands when dependencies are already cached.

## Create an app

```sh
rusto create my-app --package-id com.example.myapp --display-name "My App" --yes
cd my-app
cargo check
cargo run
```

Creation runs offline using the template embedded in the CLI. The generated project pins Dioxus `0.7.10` and defaults to its `desktop` renderer for host validation; the first build requires crates.io access and host desktop prerequisites. Android/iOS execution and applying `Rusto.toml` native settings follow in later milestones.

| Behavior | Details |
| --- | --- |
| Prompts | Interactive terminals prompt for omitted `--package-id` and `--display-name`. `--yes`, `--quiet`, or piped input accept defaults. |
| Paths & Git | `--parent <dir>` targets an existing parent directory; `--no-git` skips `git init`. Existing destinations are always refused. |
| Modules | Starter device modules are deferred; only `--modules none` is accepted. |

See the [project creation guide](docs/project-creation.md) for full flag and validation rules.

## Toolchain diagnostics

<p align="center">
  <img src="docs/assets/doctor-matrix.svg" alt="Rusto doctor diagnostic coverage and exit codes" width="100%">
</p>

`rusto doctor` inspects your host without installing software or modifying environment settings (ADB may start its local daemon). Every tool invocation enforces a 15-second timeout.

- `--quiet` hides passing checks; `--verbose` prints full details and elapsed time.
- `--json` always emits the structured report (`schema_version`, `host`, `checks`), even with `--quiet`.
- Exit codes: **0** all required checks pass, **1** a check or I/O operation fails, **2** invalid CLI arguments.
- Toolchain readiness does not guarantee an app will build; the native pipeline has separate milestone acceptance checks.

## Verification and CI

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check licenses
```

CI runs across Windows, Linux, and macOS alongside a dedicated `cargo-deny` license job. Simulated-machine fixture tests cover both healthy and incomplete Android/iOS environments without mutating your host.

The generated-app CI job explicitly runs the otherwise ignored integration test, which executes a real `cargo check` inside a freshly scaffolded app (requiring network access and host desktop prerequisites):

```sh
cargo test --locked -p rusto-cli --test create generated_app_compiles_for_host -- --ignored --exact --nocapture
```

## Documentation

| Guide | Covers |
| --- | --- |
| [Getting started](docs/getting-started.md) | Prerequisites, SDK/JDK setup, and first run |
| [Project creation](docs/project-creation.md) | `rusto create` flags, generated files, and validation |
| [Architecture](docs/architecture.md) | Crate boundaries, subprocess probing, and planned milestones |
| [Progress and blockers](docs/PROGRESS.md) | Verified checks, environment findings, and milestone gates |
| [Specification deviations](docs/DEVIATIONS.md) | Verified references and deviations from the initial spec |
| [Troubleshooting](docs/troubleshooting.md) | Common SDK, NDK, ADB, and offline Cargo issues |

Licensed under **MIT OR Apache-2.0**. See [LICENSE](LICENSE), [LICENSE-MIT](LICENSE-MIT), and [LICENSE-APACHE](LICENSE-APACHE).
