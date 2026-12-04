# Project creation

```sh
rusto create my-app --yes
rusto create my-app --package-id dev.rusto.myapp --display-name "My App" --no-git
rusto create my-app --parent path/to/existing/apps --yes --no-git
```

From the Rusto checkout, prefix the arguments with
`cargo run -p rusto-cli --` if you have not installed the CLI.

## Inputs

| Option | Behavior |
| --- | --- |
| `<name>` | New directory and Cargo package name. ASCII letters/digits/hyphens/underscores, 1-64 characters, starting with a letter or underscore. Rust keywords and Windows device names are rejected. |
| `--package-id` | Shared Android/iOS identifier; dot-separated ASCII segments beginning with letters and containing letters/digits. Default com.example plus the normalized name. |
| `--display-name` | Up to 80 visible characters; Unicode, quotes and braces are escaped safely. Default derived from the crate name. |
| `--parent` | Existing parent directory; defaults to the current directory. |
| `--yes` / `-y` | Accept omitted defaults without prompts. |
| `--no-git` | Do not run git init. |
| `--modules none` | Current starter selection. Device modules remain unavailable. |
| `--quiet` / `--verbose` | Suppress success output, or print generated file names and timing. |

When both stdin/stdout are terminals, omitted package ID/display name values are
prompted. Quiet, --yes and noninteractive execution use defaults. A closed input
stream during an active prompt is an error. Invalid inputs are rejected before
creating the destination.

## Generated files

The embedded template writes Cargo.toml, Rusto.toml, src/main.rs, assets/main.css,
two valid placeholder PNGs, .gitignore, README.md and native/README.md. No package
manager or network request runs during generation. Git is initialized by default;
failure emits a warning while keeping the created project usable. Rusto does not
make the app's initial Git commit automatically.

Existing files/directories, including empty directories and symlinks, are refused.
If a write fails after creating the new directory, partial output is retained
with an explicit error. Inspect it before retrying. No recursive cleanup is run.

## Host validation and mobile boundary

Inside the generated directory:

```sh
cargo check
cargo run
```

This uses real Dioxus 0.7.10 with the desktop feature enabled. The template has a
counter, increment/reset controls and local CSS. The `mobile` feature prepares
the renderer choice for a future native pipeline. No feature silently substitutes
a mock framework or bypasses compiling the UI.

The current machine cannot fetch Dioxus, so host compilation and actual UI
execution are UNVERIFIED. The CI generated-app job installs Linux prerequisites
where needed, creates the template and runs cargo check on all three host OSes.
That job has not run remotely. Milestone 2 remains pending its acceptance check.

Rusto.toml is generated data in this milestone. Native package ID, orientation,
icons and splash configuration are not applied by plain cargo run. There is no
Gradle/Xcode project yet, and the Android target SDK will be pinned only after
the native toolchain is verified. Module selection/glue starts at milestone 4.
