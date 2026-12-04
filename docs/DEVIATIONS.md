# Specification deviations and decisions

Reviewed 2026-12-04 against the user-supplied RUSTO.md.

## Local Git and acceptance evidence

The original spec requires green hosted CI before milestone 2. The user then
requested local Git and commits of everything in a working state. We keep local
checkpoint evidence separate from unexecuted Linux/macOS CI. No GitHub repository
was created and no code was pushed. The cross-platform workflow is provided.

## Dependency versions and network

crates.io could not be resolved from this workspace. CLI dependency versions
were selected from installed Cargo registry sources, compiled offline and locked
in Cargo.lock. They are not claimed to be the newest releases. Dioxus and UniFFI
are not runtime dependencies at milestone 1. Exact mobile dependency versions
must be pinned and validated in the later milestones.

The provisional doctor ranges are Rust >=1.88, Dioxus CLI >=0.7,<0.8, and
cargo-ndk >=3.5,<5. These are environment checks, not a certified compatibility
matrix. JDK >=17 is a minimum check; the selected Gradle version may impose an
upper bound. No Gradle/AGP version, target SDK, or page-size compliance is certified.

## Progress styling

The requested indicatif and console/owo-colors crates are not in the local cache.
Doctor uses plain Unicode status marks without a spinner or color. No build
command is implemented yet. Add these dependencies when available and needed.

## SDK and NDK discovery

Doctor also detects standard Android Studio SDK paths and side-by-side NDKs.
Explicit environment overrides remain authoritative, including invalid paths.
NDK versions are sorted numerically. `NDK_HOME` is recognized alongside
`ANDROID_NDK_HOME`, because the Dioxus mobile guide uses it.
On Windows, a redirected LOCALAPPDATA falls back to the usual SDK path under
USERPROFILE, if present. The live diagnostic exposed this packaged-terminal case;
regression tests cover the fallback and preserve explicit SDK override priority.

## UniFFI syntax (future milestone)

The current upstream `next` docs describe `#[uniffi::export(rust, foreign)]` and
mark `with_foreign` as a deprecated alias. This is a finding, not an implemented
bridge. Confirm the selected release before using it. The async guide places
`uniffi::export` before `async_trait` and describes foreign async support. The
specification's real-device bridge spike remains required.

## Official references read

- Dioxus mobile setup: https://dioxuslabs.com/learn/0.7/guides/platforms/mobile/
- UniFFI traits: https://mozilla.github.io/uniffi-rs/next/proc_macro/traits.html
- UniFFI async: https://mozilla.github.io/uniffi-rs/next/futures.html
- cargo-ndk: https://github.com/bbqsrc/cargo-ndk
- Android JDK selection: https://developer.android.com/build/jdks
- AGP releases: https://developer.android.com/build/releases/about-agp

Recheck versions and actual CLI help before introducing mobile build invocations.
No unverified mobile build invocation is run by this checkpoint.

## Milestone 2 implementation

The user requested the next step after committing milestone 1 locally. Project
creation is implemented and tested offline. Milestone 2 is **not accepted**:
genuine Dioxus compilation is blocked by missing cached dependencies and failed
crates.io DNS. No Android/native milestone was started past that gate.

- The starter pins Dioxus 0.7.10 after checking its published source, documented
  feature flags, counter pattern and signal methods. A desktop renderer is the
  default for the specification's host check; mobile is a separate feature.
- Starter device modules are explicitly deferred to milestones 4/5. Only
  --modules none is accepted. No nonfunctional demo buttons or dependencies are
  generated for unimplemented modules.
- native/ contains a status README rather than unverified Gradle/Xcode projects.
  Rusto.toml omits target_sdk until the native build toolchain is validated.
  Package ID/orientation/icon/splash settings are not yet applied to native apps.
- The template is embedded in rusto-build. Published-crate packaging is still
  disabled; package layout must be adjusted before registry publication.
- Names use Cargo's portable ASCII subset. Package IDs use the intersection of
  Android and Apple's accepted formats, excluding underscores and hyphens.
- Git init failure is a warning after successful creation; the app files remain
  usable and the user can initialize Git manually.
- Directory creation is exclusive, not an overwrite/merge. On I/O failure,
  partial output is kept for inspection instead of recursively deleting files.

Additional primary references checked for milestone 2:

- Dioxus 0.7.10 APIs: https://docs.rs/dioxus/0.7.10/dioxus/
- Published features: https://docs.rs/crate/dioxus/0.7.10/source/Cargo.toml
- Signal mutation APIs: https://docs.rs/dioxus/latest/dioxus/prelude/dioxus_signals/struct.Signal.html
- Host dependencies: https://dioxuslabs.com/learn/0.7/getting_started/
- Cargo naming: https://doc.rust-lang.org/cargo/reference/manifest.html#the-name-field
- Android IDs: https://developer.android.com/build/configure-app-module#set-application-id
- Apple IDs: https://developer.apple.com/documentation/bundleresources/information-property-list/cfbundleidentifier
