//! Read-only environment checks with actionable repair instructions.

use crate::probe::Probe;
use semver::{Version, VersionReq};
use serde::Serialize;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Android targets required by the build specification.
pub const ANDROID_TARGETS: &[&str] = &[
    "aarch64-linux-android",
    "armv7-linux-androideabi",
    "x86_64-linux-android",
    "i686-linux-android",
];
/// Apple targets checked only when iOS is requested on macOS.
pub const IOS_TARGETS: &[&str] = &[
    "aarch64-apple-ios",
    "aarch64-apple-ios-sim",
    "x86_64-apple-ios",
];

/// Platforms to diagnose; `All` includes iOS only on macOS.
#[derive(Debug, Clone, Copy)]
pub enum Platform {
    /// Android toolchain and device.
    Android,
    /// Apple toolchain; fails explicitly on non-macOS hosts.
    Ios,
    /// Android, plus iOS when running on macOS.
    All,
}

/// Severity of a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// This check passed.
    Pass,
    /// Non-blocking observation.
    Warning,
    /// Required configuration is missing or unusable.
    Fail,
}

/// A stable diagnostic with a human-readable explanation.
#[derive(Debug, Serialize)]
pub struct Check {
    /// Stable identifier, suitable for scripts.
    pub id: String,
    /// Human-readable name.
    pub name: String,
    /// Result severity.
    pub status: Status,
    /// Evidence explaining the result.
    pub detail: String,
    /// Manual repair suggestion; absent for successful checks.
    pub fix: Option<String>,
}

/// Complete report. JSON consumers should inspect `schema_version`.
#[derive(Debug, Serialize)]
pub struct Report {
    /// Output schema version.
    pub schema_version: u32,
    /// OS on which diagnostics ran.
    pub host: String,
    /// All checks in presentation order.
    pub checks: Vec<Check>,
}

impl Report {
    /// Whether all required checks passed. Warnings are non-blocking.
    pub fn ready(&self) -> bool {
        !self.checks.iter().any(|check| check.status == Status::Fail)
    }

    fn push(
        &mut self,
        id: &str,
        name: &str,
        ok: bool,
        detail: impl Into<String>,
        fix: impl Into<String>,
    ) {
        self.checks.push(Check {
            id: id.into(),
            name: name.into(),
            status: if ok { Status::Pass } else { Status::Fail },
            detail: detail.into(),
            fix: if ok { None } else { Some(fix.into()) },
        });
    }

    fn tool(
        &mut self,
        probe: &impl Probe,
        id: &str,
        program: &OsStr,
        args: &[&str],
        fix: &str,
    ) -> Option<String> {
        let result = probe.run(program, args);
        let output = result.as_ref().ok().cloned();
        self.push(
            id,
            id,
            result.is_ok(),
            match result {
                Ok(s) => s,
                Err(e) => e.to_string(),
            },
            fix,
        );
        output
    }

    fn version_tool(
        &mut self,
        probe: &impl Probe,
        id: &str,
        program: &OsStr,
        args: &[&str],
        requirement: &str,
        fix: &str,
    ) {
        let result = probe.run(program, args);
        let (ok, detail) = match result {
            Ok(output) => {
                let ok = version_in(&output)
                    .zip(VersionReq::parse(requirement).ok())
                    .is_some_and(|(version, req)| req.matches(&version));
                (ok, format!("{} (required: {requirement})", output.trim()))
            }
            Err(e) => (false, e.to_string()),
        };
        self.push(id, id, ok, detail, fix);
    }
}

fn version_in(output: &str) -> Option<Version> {
    output
        .split_whitespace()
        .find_map(|part| Version::parse(part.trim_matches('"').trim_start_matches('v')).ok())
}

fn executable(probe: &impl Probe, root: &Path, name: &str) -> PathBuf {
    root.join(if probe.os() == "windows" {
        format!("{name}.exe")
    } else {
        name.to_owned()
    })
}

fn sdk_path(probe: &impl Probe) -> Option<PathBuf> {
    // Explicit overrides are authoritative, including broken paths: do not hide
    // an invalid ANDROID_HOME by silently selecting a different SDK.
    for key in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Some(path) = probe.env(key) {
            return Some(path.into());
        }
    }
    let default = match probe.os() {
        "windows" => probe
            .env("LOCALAPPDATA")
            .map(|p| PathBuf::from(p).join("Android/Sdk")),
        "macos" => probe
            .env("HOME")
            .map(|p| PathBuf::from(p).join("Library/Android/sdk")),
        _ => probe
            .env("HOME")
            .map(|p| PathBuf::from(p).join("Android/Sdk")),
    };
    default.filter(|path| probe.is_dir(path)).or_else(|| {
        // Packaged Windows terminals can redirect LOCALAPPDATA. Android Studio
        // may still be installed in the user's ordinary profile directory.
        if probe.os() == "windows" {
            probe
                .env("USERPROFILE")
                .map(|p| PathBuf::from(p).join("AppData/Local/Android/Sdk"))
                .filter(|path| probe.is_dir(path))
        } else {
            None
        }
    })
}

fn ndk_path(probe: &impl Probe, sdk: Option<&Path>) -> Option<PathBuf> {
    for key in ["ANDROID_NDK_HOME", "NDK_HOME"] {
        if let Some(path) = probe.env(key) {
            return Some(path.into());
        }
    }
    let mut candidates: Vec<_> = probe
        .directories(&sdk?.join("ndk"))
        .into_iter()
        .filter_map(|path| {
            let version = Version::parse(path.file_name()?.to_str()?).ok()?;
            Some((version, path))
        })
        .collect();
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    candidates.into_iter().next().map(|(_, path)| path)
}

fn java_major(text: &str) -> Option<u32> {
    let version = text.split_whitespace().find(|part| {
        part.starts_with('"') || part.chars().next().is_some_and(|c| c.is_ascii_digit())
    })?;
    let mut numbers = version.trim_matches('"').split(['.', '-', '_']);
    let first: u32 = numbers.next()?.parse().ok()?;
    if first == 1 {
        numbers.next()?.parse().ok()
    } else {
        Some(first)
    }
}

fn targets(report: &mut Report, probe: &impl Probe, required: &[&str]) {
    let result = probe.run(OsStr::new("rustup"), &["target", "list", "--installed"]);
    for target in required {
        let ok = result
            .as_ref()
            .is_ok_and(|output| output.lines().any(|line| line.trim() == *target));
        let detail = if ok {
            "installed".to_owned()
        } else {
            match &result {
                Ok(_) => "not installed".to_owned(),
                Err(e) => e.to_string(),
            }
        };
        report.push(
            &format!("target.{target}"),
            target,
            ok,
            detail,
            format!("rustup target add {target}"),
        );
    }
}

fn android(report: &mut Report, probe: &impl Probe) {
    targets(report, probe, ANDROID_TARGETS);
    report.version_tool(
        probe,
        "cargo-ndk",
        OsStr::new("cargo"),
        &["ndk", "--version"],
        ">=3.5, <5",
        "Install cargo-ndk: cargo install cargo-ndk --locked",
    );
    let sdk = sdk_path(probe);
    let sdk_ok = sdk
        .as_ref()
        .is_some_and(|path| probe.is_dir(path) && probe.is_dir(&path.join("platform-tools")));
    report.push(
        "android.sdk",
        "Android SDK",
        sdk_ok,
        sdk.as_ref()
            .map_or_else(|| "SDK not found".into(), |p| p.display().to_string()),
        "Install Android SDK with Android Studio; set ANDROID_HOME to the SDK directory.",
    );
    if let (Some(home), Some(root)) = (probe.env("ANDROID_HOME"), probe.env("ANDROID_SDK_ROOT")) {
        report.push("android.sdk-env", "SDK environment consistency", home == root,
            "ANDROID_HOME and ANDROID_SDK_ROOT must refer to the same SDK; ANDROID_HOME takes precedence.",
            "Remove obsolete ANDROID_SDK_ROOT or set both variables to the same path.");
    }
    if let Some(sdk) = &sdk {
        let platforms = probe.directories(&sdk.join("platforms"));
        report.push(
            "android.platforms",
            "Android SDK platforms",
            platforms
                .iter()
                .any(|p| probe.is_file(&p.join("android.jar"))),
            format!("{} platform directories found", platforms.len()),
            "Install an Android SDK platform using Android Studio > SDK Manager.",
        );
        let builds = probe.directories(&sdk.join("build-tools"));
        report.push(
            "android.build-tools",
            "Android build tools",
            builds
                .iter()
                .any(|p| probe.is_file(&executable(probe, p, "aapt2"))),
            format!("{} build-tools directories found", builds.len()),
            "Install Android SDK Build-Tools using SDK Manager.",
        );
    }
    let ndk = ndk_path(probe, sdk.as_deref());
    let ndk_ok = ndk.as_ref().is_some_and(|p| {
        let host = match probe.os() {
            "windows" => "windows-x86_64",
            "macos" => "darwin-x86_64",
            _ => "linux-x86_64",
        };
        probe.is_file(&p.join("source.properties"))
            && probe.is_file(&executable(
                probe,
                &p.join("toolchains/llvm/prebuilt").join(host).join("bin"),
                "clang",
            ))
    });
    let ndk_detail = ndk.as_ref().map_or_else(
        || "NDK not found".into(),
        |p| {
            let revision = probe
                .read_text(&p.join("source.properties"))
                .unwrap_or_default();
            format!(
                "{} {}",
                p.display(),
                revision
                    .lines()
                    .find(|l| l.starts_with("Pkg.Revision"))
                    .unwrap_or("(missing metadata)")
            )
        },
    );
    report.push("android.ndk", "Android NDK", ndk_ok, ndk_detail,
        "Install NDK (Side by side) in SDK Manager; set ANDROID_NDK_HOME to its version directory if detection fails.");
    let java_bin = probe
        .env("JAVA_HOME")
        .map(|home| PathBuf::from(home).join("bin"));
    for tool in ["java", "javac"] {
        let program = java_bin
            .as_ref()
            .map_or_else(|| PathBuf::from(tool), |bin| executable(probe, bin, tool));
        let result = probe.run(program.as_os_str(), &["-version"]);
        let ok = result
            .as_ref()
            .is_ok_and(|text| java_major(text).is_some_and(|v| v >= 17));
        report.push(tool, tool, ok, match result { Ok(s) => s, Err(e) => e.to_string() },
            "Install JDK 17 or newer (not only a JRE). Set JAVA_HOME to the JDK used by Android Studio; exact Gradle compatibility is checked at the build milestone.");
    }
    let adb = sdk
        .as_ref()
        .map(|p| executable(probe, &p.join("platform-tools"), "adb"))
        .filter(|p| probe.is_file(p))
        .unwrap_or_else(|| PathBuf::from("adb"));
    let adb_ok = report
        .tool(
            probe,
            "adb",
            adb.as_os_str(),
            &["version"],
            "Install SDK Platform-Tools; add platform-tools to PATH or configure ANDROID_HOME.",
        )
        .is_some();
    if adb_ok {
        match probe.run(adb.as_os_str(), &["devices", "-l"]) {
            Ok(output) => {
                let devices: Vec<_> = output
                    .lines()
                    .filter_map(|line| {
                        let mut parts = line.split_whitespace();
                        let id = parts.next()?;
                        let state = parts.next()?;
                        if id == "List" || id == "*" {
                            None
                        } else {
                            Some((id, state))
                        }
                    })
                    .collect();
                let ready = devices.iter().any(|(_, state)| *state == "device");
                report.push("android.devices", "Android devices", ready,
                    if devices.is_empty() { "No connected devices or emulators".into() } else { devices.iter().map(|(id, state)| format!("{id}: {state}")).collect::<Vec<_>>().join(", ") },
                    "Start an emulator, or enable USB debugging and connect a phone. For unauthorized devices, unlock the phone and accept its RSA prompt; reconnect offline devices.");
                if ready && devices.iter().any(|(_, state)| *state != "device") {
                    report.checks.push(Check { id: "android.device-warning".into(), name: "Unavailable devices".into(), status: Status::Warning,
                        detail: "At least one device is offline, unauthorized, or otherwise unavailable; another is ready.".into(),
                        fix: Some("Unlock and authorize the unavailable phone, or reconnect it.".into()) });
                }
            }
            Err(e) => report.push(
                "android.devices",
                "Android devices",
                false,
                e.to_string(),
                "Run adb devices -l in your terminal and resolve the daemon or connection error.",
            ),
        }
    }
}

/// Run diagnostics without installing software or changing environment settings.
/// ADB may start its standard local daemon when listing connected devices.
pub fn diagnose(probe: &impl Probe, platform: Platform) -> Report {
    let mut report = Report {
        schema_version: 1,
        host: probe.os().into(),
        checks: Vec::new(),
    };
    report.version_tool(
        probe,
        "rustc",
        OsStr::new("rustc"),
        &["--version"],
        ">=1.88",
        "Install/update stable Rust using rustup; ensure cargo/bin is on PATH.",
    );
    report.version_tool(
        probe,
        "cargo",
        OsStr::new("cargo"),
        &["--version"],
        ">=1.88",
        "Install/update stable Rust using rustup.",
    );
    report.version_tool(probe, "dx", OsStr::new("dx"), &["--version"], ">=0.7, <0.8", "Install the Dioxus 0.7 CLI: cargo install dioxus-cli --version '~0.7' --locked. Compatibility is provisional until the Android run milestone.");
    if matches!(platform, Platform::Android | Platform::All) {
        android(&mut report, probe);
    }
    if matches!(platform, Platform::Ios)
        || matches!(platform, Platform::All) && probe.os() == "macos"
    {
        let macos = probe.os() == "macos";
        report.push("ios.host", "iOS host", macos, format!("Host is {}", probe.os()), "Build iOS apps on macOS with Xcode installed; Windows/Linux cannot run Apple's build tools.");
        if macos {
            targets(&mut report, probe, IOS_TARGETS);
            report.tool(
                probe,
                "xcode",
                OsStr::new("xcodebuild"),
                &["-version"],
                "Install Xcode and complete its first-run setup.",
            );
            report.tool(
                probe,
                "xcode-select",
                OsStr::new("xcode-select"),
                &["-p"],
                "Select Xcode's Developer directory in Xcode > Settings > Locations.",
            );
            report.tool(
                probe,
                "xcrun",
                OsStr::new("xcrun"),
                &["--sdk", "iphoneos", "--show-sdk-path"],
                "Install the iOS SDK through Xcode settings.",
            );
            report.tool(
                probe,
                "ios.simulators",
                OsStr::new("xcrun"),
                &["simctl", "list", "devices", "booted"],
                "Install an iOS simulator runtime in Xcode.",
            );
        }
    }
    report
}
