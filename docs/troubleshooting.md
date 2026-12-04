# Troubleshooting

| Symptom | Action |
| --- | --- |
| crates.io cannot resolve | Restore dependency access. `--offline` only works for cached dependencies. Mobile framework dependencies are not included. |
| Doctor exits 1 | Follow the Fix lines, or the `fix` fields in JSON. |
| Java works, JDK fails | Check `javac -version` and `JAVA_HOME`. A JRE alone is insufficient. |
| SDK folder rejected | Install Platform-Tools, a platform containing android.jar, and Build-Tools with aapt2. |
| NDK folder rejected | Install the full side-by-side NDK including source.properties and the host LLVM compiler. |
| ADB cannot start | Try `adb devices -l` in your terminal; check execution restrictions and other ADB installations. |
| Unauthorized device | Unlock it, accept the RSA prompt, and retry. |
| Offline device | Reconnect it or restart the emulator. |
| Tool timeout | Each command has a 15-second limit. Run it manually to complete first-run setup or investigate. |
| `--fix` rejected | Automatic repair belongs to milestone 9; use manual hints for now. |
| `android`/`build` rejected | Native build milestones are not implemented. |
| Creation says destination exists | Pick another name/parent. Even empty directories are preserved. |
| Creation rejects a package ID | Use dot-separated letters/digits with each segment starting with a letter, e.g. com.example.myapp. |
| Git initialization warns | Your app files exist. Run git init inside the app in a normal terminal, or use --no-git when creating. |
| `--modules camera` is rejected | Starter device modules begin in later milestones; use --modules none. |
| Generated cargo check cannot find dioxus | Creation works offline, but compiling needs Dioxus and its dependencies. Restore crates.io access and rerun cargo check. |

Cargo may warn about unavailable incremental-cache hard links on Windows.
This is a filesystem limitation. If strict warning checks are affected, set
`CARGO_INCREMENTAL=0` for the local command.
