# Architecture

## Implemented

`rusto-cli` parses clap commands and renders text or JSON diagnostics. It uses
anyhow for CLI errors. `rusto-build` defines the diagnostic report, platform
checks and a replaceable `Probe` interface.

`SystemProbe` reads environment variables/filesystem metadata and invokes tools
directly without a shell. Subprocesses have null stdin, bounded output, a timeout
and hidden windows on Windows. Failures become typed thiserror errors. Fixtures
never invoke real tools or change global environment variables, allowing tests
to run concurrently.

Checks distinguish between a tool being present and usable. Doctor verifies
`javac`, NDK compiler files, installed platform/build-tool contents and ADB
device state. Warnings do not cause a failure exit code; required failures do.

`rusto-build::project` embeds the default template, validates portable project
identity, renders user strings as data, then creates files using exclusive
create semantics. Existing destinations are refused. It leaves partial output
for inspection on write errors, rather than risking deletion of concurrent
user changes. `rusto-cli::create` handles terminal prompts and optional Git
initialization through the existing bounded process runner.

The generated app uses a real Dioxus counter component and a desktop renderer
by default. A separate mobile feature is prepared but unvalidated. A new app's
empty `[workspace]` keeps Cargo from treating it as part of an enclosing repo.
Host compilation is a separate integration test, not implied by successful
file generation or Cargo metadata parsing.

## Planned, not implemented

1. Milestone 2 remaining gate: compile the generated Dioxus app for the host.
2. Milestone 3: Android build/install/launch.
3. Milestone 4: real-device native bridge spike, `rusto-core`, `rusto-module-api`,
   `rusto-codegen` and secure storage.
4. Later: other modules, development loop, iOS and releases.

Native providers will be registered by generated Kotlin/Swift startup code and
called through UniFFI from Rust. No registration code exists yet. Codegen must
not claim bindings are wired until the real-device spike proves it. Generated
native files will be separate from user-owned sources.
