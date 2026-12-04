# Getting started with the current checkpoint

This is the CLI foundation, not the full mobile MVP. You can diagnose your
machine now. App scaffolding and mobile execution will be added in order.

1. Install stable Rust with rustup (Rust 1.88 or newer).
2. Open a terminal in this checkout.
3. Run `cargo run -p rusto-cli -- doctor --platform android --verbose`.
4. Follow the printed fix hints and rerun the command.

For Android, install Android Studio and use its SDK Manager to install an SDK
platform, Build-Tools, Platform-Tools and NDK (Side by side). Doctor recognizes
the standard SDK directory. For a custom install, set `ANDROID_HOME` to the SDK.
Set `ANDROID_NDK_HOME` to a particular NDK version directory if needed.

Use JDK 17 or newer and set `JAVA_HOME` consistently with Android Studio. A JRE
alone is insufficient. Later builds will require a JDK compatible with Gradle.

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
cargo install cargo-ndk --locked
cargo install dioxus-cli --version '~0.7' --locked
```

These are manual setup commands that download software, not actions performed
by doctor. The Dioxus/cargo-ndk ranges are provisional until milestone 3 passes.

Start an Android emulator, or connect a phone with USB debugging enabled. Unlock
the phone and accept the USB debugging prompt. `adb devices -l` should show
`device`, rather than `unauthorized` or `offline`.

On macOS, `rusto doctor` also checks Apple tools. `rusto doctor --platform ios`
checks iOS only and fails clearly on Windows/Linux. Install Xcode and complete
its first-run setup before checking Apple targets.

For automation, use `rusto doctor --json` and inspect its exit code. The report
contains `schema_version`, `host`, and `checks`; each check contains `id`, `name`,
`status`, `detail`, and `fix`. Reports may contain local paths and device IDs.
There is no telemetry.
