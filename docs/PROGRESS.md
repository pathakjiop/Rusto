# Implementation progress

## 2026-12-04 — Milestone 1

Implemented:

- Cargo workspace with `rusto-cli` and `rusto-build`, pinned direct dependencies
  and Cargo.lock.
- clap-derived CLI, global verbose/quiet flags, version/help and doctor.
- Read-only Android/iOS environment diagnostics, actionable fixes, stable JSON
  schema and exit codes suitable for automation.
- Direct subprocess execution with bounded output and a per-tool timeout.
- Isolated fixtures for healthy and incomplete toolchains on each host OS;
  real subprocess and CLI contract tests.
- Windows/Linux/macOS quality workflow and dependency license workflow.

### Local validation

- `cargo fmt --all --check`: PASS.
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS.
- `cargo test --workspace --offline --locked`: PASS, 33 tests (20 diagnostic
  fixtures, 4 subprocess tests, 8 CLI tests, 1 compiling rustdoc example).
- `rusto --help`: PASS.
- Live `rusto doctor --platform android --verbose`: correctly exits 1 for this
  incomplete environment, including missing targets/tools and the ADB failure.
- Live JSON check after the Windows SDK discovery fix: SDK, platform, Build-Tools,
  Rust/Cargo and ADB executable checks pass; missing tools and device access fail.
- Cargo dependency metadata reviewed: declared licenses fit deny.toml's allowlist.
  `cargo deny` itself is not installed; its CI job remains unexecuted.

Tests/clippy used `CARGO_INCREMENTAL=0` to avoid this workspace filesystem's
incremental-cache hard-link warning. Hosted CI has not run: the user explicitly
requested local Git, so no remote was created or configured. Linux/macOS behavior
is fixture-tested, but native execution on those hosts is UNTESTED.

### Local Git checkpoint

The initial session could not create `.git/index.lock` because Git metadata was
read-only. The user subsequently saved milestone 1 locally: commit `454ab4d`
(`feat: add tested Rusto CLI foundation`). The next session began with a clean
working tree at that commit.

### Environment findings

- Windows, Rust/Cargo 1.99.1, host target x86_64-pc-windows-msvc.
- Android SDK exists in the standard local application-data directory.
- The packaged terminal redirects LOCALAPPDATA. Doctor now also checks the
  standard SDK path under USERPROFILE; explicit SDK variables still take priority.
- Dioxus CLI, cargo-ndk, Android Rust targets and NDK are missing.
- ADB is installed, but starting its server fails in this execution environment.
- crates.io DNS resolution fails. Existing dependencies can be built from the
  local Cargo cache; Dioxus is not present in that cache.

### Acceptance and next steps

The project follows the ordered milestones in the supplied RUSTO.md.
The user's follow-up requests local Git commits of working code. Local checks
serve as the working checkpoint; Linux/macOS execution remains unverified.

Milestone 2 requires `rusto create demo` followed by a genuine Dioxus host
`cargo check`. Dependency access must work before that gate can pass. Do not
substitute a fake Dioxus stub or a headless counter and label it a mobile app.

Milestone 3 additionally requires a working Android emulator/device and tooling.
Before milestone 4, a real-device UniFFI Rust-to-Kotlin spike remains mandatory.
iOS builds require macOS. No later milestone is marked complete.

## 2026-12-04 — Milestone 2 implementation, acceptance pending

Implemented:

- `rusto create <name>` with package ID/display-name overrides, terminal prompts,
  --yes, --parent, --no-git, and the global quiet/verbose flags.
- Embedded Dioxus 0.7.10 counter template with increment/reset, local CSS,
  Rusto.toml, Cargo.toml, PNG placeholders, .gitignore and project README.
- Validation before writes; cross-platform crate/package names, escaped display
  strings, refusal of existing paths, and explicit partial-write errors.
- Git initialization through the bounded process runner. If Git is unavailable,
  creation succeeds with a warning and preserves the app files.
- A generated-app CI job for all three hosts that explicitly runs a real Dioxus
  host compilation test, including Linux desktop prerequisites.

### Validation

- `cargo test --workspace --offline --locked`: PASS, 54 tests on Windows.
- One network/platform integration test is ignored in the ordinary suite and
  explicitly enabled in the generated-app CI job. One Unix-only symlink test
  is not compiled on Windows.
- `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`: PASS.
- `cargo fmt --all --check`: PASS.
- Live `rusto create milestone2-demo --parent target --yes --no-git --verbose`:
  PASS, nine files created. Output stays under ignored target/.
- Generated app `cargo fmt --check`: PASS.
- Generated app `cargo metadata --no-deps --offline`: PASS in integration tests.
- Generated app `cargo check --offline`: BLOCKED, `no matching package named
  dioxus found`. A fresh crates.io lookup also failed DNS resolution.
- Full dependency metadata across all targets additionally needs uncached
  `errno` (from tempfile's Unix dependencies). Windows tests/build use the cached
  host dependencies; Linux/macOS execution and the license job remain unverified.

The template uses documented Dioxus APIs, but the actual framework compilation
and UI execution have NOT been demonstrated. Milestone 2 remains pending;
milestone 3 has not started. No headless stub replaces the real UI build.

### Remaining acceptance command

On a machine with crates.io access and the Dioxus desktop prerequisites:

```sh
cargo test --locked -p rusto-cli --test create generated_app_compiles_for_host -- --ignored --exact --nocapture
```

It creates a fresh app and runs real `cargo check` with the default desktop
renderer. After this passes, continue to Android build/install/launch.

### Milestone 2 local commit

The commit attempt was blocked again at `git add --all`: this session cannot
create `.git/index.lock` (Permission denied). The repository remains at
`454ab4d`; milestone 2 source/documentation changes are saved but uncommitted.
In a normal terminal with Git write access:

```sh
git add .
git commit -m "feat: add validated project creation and Dioxus starter template"
```
