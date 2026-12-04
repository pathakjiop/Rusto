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
| `create`/`android`/`build` rejected | These milestones are not implemented. Only working commands are exposed. |

Cargo may warn about unavailable incremental-cache hard links on Windows.
This is a filesystem limitation. If strict warning checks are affected, set
`CARGO_INCREMENTAL=0` for the local command.
