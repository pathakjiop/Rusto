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

### Local Git checkpoint blocked

`git init` succeeded, but staging failed with `Unable to create
'.git/index.lock': Permission denied`. This session's filesystem policy makes
the project's `.git` directory read-only. No commit was created. All source and
documentation files remain in the project folder; build output is ignored.

From a normal terminal with write access to this repository, save the verified
checkpoint with:

```sh
git add .
git commit -m "feat: add tested Rusto CLI foundation and environment diagnostics"
```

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
