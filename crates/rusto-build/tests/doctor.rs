#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Deterministic diagnostics against simulated healthy and broken machines.

use rusto_build::doctor::{diagnose, Platform, Report, Status, ANDROID_TARGETS, IOS_TARGETS};
use rusto_build::probe::{Probe, ProbeError};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

#[derive(Default)]
struct Fixture {
    os: String,
    commands: BTreeMap<String, String>,
    env: BTreeMap<String, OsString>,
    dirs: BTreeSet<PathBuf>,
    files: BTreeMap<PathBuf, String>,
}

fn key(program: &OsStr, args: &[&str]) -> String {
    format!(
        "{} {}",
        program.to_string_lossy().replace('\\', "/"),
        args.join(" ")
    )
}

impl Fixture {
    fn output(&mut self, program: impl AsRef<OsStr>, args: &[&str], output: &str) {
        self.commands
            .insert(key(program.as_ref(), args), output.into());
    }
    fn healthy(os: &str) -> Self {
        let mut f = Self {
            os: os.into(),
            ..Self::default()
        };
        f.output("rustc", &["--version"], "rustc 1.99.1 (abc 2026-10-13)");
        f.output("cargo", &["--version"], "cargo 1.99.1 (abc)");
        f.output("dx", &["--version"], "dioxus 0.7.10");
        f.output("cargo", &["ndk", "--version"], "cargo-ndk 4.1.2");
        f.output(
            "rustup",
            &["target", "list", "--installed"],
            &ANDROID_TARGETS
                .iter()
                .chain(IOS_TARGETS)
                .copied()
                .collect::<Vec<_>>()
                .join("\n"),
        );
        let sdk = PathBuf::from("test-sdk");
        f.env.insert("ANDROID_HOME".into(), sdk.as_os_str().into());
        for dir in [
            &sdk,
            &sdk.join("platform-tools"),
            &sdk.join("platforms/android-35"),
            &sdk.join("build-tools/35.0.0"),
            &sdk.join("ndk/28.2.13676358"),
        ] {
            f.dirs.insert(dir.to_owned());
        }
        let exe = |name: &str| {
            if os == "windows" {
                format!("{name}.exe")
            } else {
                name.into()
            }
        };
        let adb = sdk.join("platform-tools").join(exe("adb"));
        f.files.insert(adb.clone(), String::new());
        f.files
            .insert(sdk.join("platforms/android-35/android.jar"), String::new());
        f.files.insert(
            sdk.join("build-tools/35.0.0").join(exe("aapt2")),
            String::new(),
        );
        f.files.insert(
            sdk.join("ndk/28.2.13676358/source.properties"),
            "Pkg.Revision = 28.2.13676358".into(),
        );
        let host = match os {
            "windows" => "windows-x86_64",
            "macos" => "darwin-x86_64",
            _ => "linux-x86_64",
        };
        f.files.insert(
            sdk.join("ndk/28.2.13676358/toolchains/llvm/prebuilt")
                .join(host)
                .join("bin")
                .join(exe("clang")),
            String::new(),
        );
        f.output(
            adb.as_os_str(),
            &["version"],
            "Android Debug Bridge version 1.0.41",
        );
        f.output(
            adb.as_os_str(),
            &["devices", "-l"],
            "List of devices attached\nemulator-5554 device product:sdk model:Pixel\n",
        );
        f.output(
            "java",
            &["-version"],
            "openjdk version \"17.0.14\" 2025-01-21",
        );
        f.output("javac", &["-version"], "javac 17.0.14");
        f.output(
            "xcodebuild",
            &["-version"],
            "Xcode 16.2\nBuild version 16C5032a",
        );
        f.output(
            "xcode-select",
            &["-p"],
            "/Applications/Xcode.app/Contents/Developer",
        );
        f.output(
            "xcrun",
            &["--sdk", "iphoneos", "--show-sdk-path"],
            "/Applications/Xcode.app/SDKs/iPhoneOS.sdk",
        );
        f.output(
            "xcrun",
            &["simctl", "list", "devices", "booted"],
            "== Devices ==\niPhone (Booted)",
        );
        f
    }
    fn devices(&mut self, output: &str) {
        let exe = if self.os == "windows" {
            "adb.exe"
        } else {
            "adb"
        };
        self.output(
            PathBuf::from("test-sdk/platform-tools").join(exe),
            &["devices", "-l"],
            output,
        );
    }
}

impl Probe for Fixture {
    fn run(&self, program: &OsStr, args: &[&str]) -> Result<String, ProbeError> {
        self.commands
            .get(&key(program, args))
            .cloned()
            .ok_or_else(|| ProbeError::Io {
                program: program.to_string_lossy().into_owned(),
                source: std::io::Error::from(std::io::ErrorKind::NotFound),
            })
    }
    fn env(&self, key: &str) -> Option<OsString> {
        self.env.get(key).cloned()
    }
    fn is_dir(&self, path: &Path) -> bool {
        self.dirs.contains(path)
    }
    fn is_file(&self, path: &Path) -> bool {
        self.files.contains_key(path)
    }
    fn directories(&self, path: &Path) -> Vec<PathBuf> {
        self.dirs
            .iter()
            .filter(|p| p.parent() == Some(path))
            .cloned()
            .collect()
    }
    fn read_text(&self, path: &Path) -> Option<String> {
        self.files.get(path).cloned()
    }
    fn os(&self) -> &str {
        &self.os
    }
}

fn status(report: &Report, id: &str) -> Status {
    report
        .checks
        .iter()
        .find(|c| c.id == id)
        .expect("check missing")
        .status
}

#[test]
fn ready_android_on_all_three_hosts() {
    for os in ["windows", "linux", "macos"] {
        let report = diagnose(&Fixture::healthy(os), Platform::Android);
        assert!(report.ready(), "{report:#?}");
        assert!(!report.checks.iter().any(|c| c.id.starts_with("ios.")));
    }
}

#[test]
fn missing_everything_has_actionable_errors_and_no_panic() {
    let report = diagnose(
        &Fixture {
            os: "linux".into(),
            ..Fixture::default()
        },
        Platform::Android,
    );
    assert!(!report.ready());
    assert!(report
        .checks
        .iter()
        .all(|c| c.status == Status::Fail && c.fix.as_ref().is_some_and(|s| !s.is_empty())));
    assert_eq!(status(&report, "android.sdk"), Status::Fail);
    assert_eq!(status(&report, "android.ndk"), Status::Fail);
}

#[test]
fn unsupported_ios_host_fails_without_calling_apple_tools() {
    let report = diagnose(&Fixture::healthy("windows"), Platform::Ios);
    assert_eq!(status(&report, "ios.host"), Status::Fail);
    assert!(!report.checks.iter().any(|c| c.id == "xcode"));
}

#[test]
fn all_includes_ios_only_on_macos() {
    for os in ["windows", "linux", "macos"] {
        let report = diagnose(&Fixture::healthy(os), Platform::All);
        assert!(report.ready(), "{report:#?}");
        assert_eq!(report.checks.iter().any(|c| c.id == "xcode"), os == "macos");
    }
}

#[test]
fn ios_does_not_require_android() {
    let mut fixture = Fixture::healthy("macos");
    fixture.env.clear();
    fixture.dirs.clear();
    fixture.files.clear();
    assert!(diagnose(&fixture, Platform::Ios).ready());
}

#[test]
fn missing_one_target_is_reported_individually() {
    let mut f = Fixture::healthy("linux");
    f.output(
        "rustup",
        &["target", "list", "--installed"],
        "aarch64-linux-android\n",
    );
    let report = diagnose(&f, Platform::Android);
    assert_eq!(
        status(&report, "target.aarch64-linux-android"),
        Status::Pass
    );
    assert_eq!(status(&report, "target.i686-linux-android"), Status::Fail);
}

#[test]
fn old_or_unrecognized_dx_is_rejected() {
    for version in [
        "dioxus 0.6.3",
        "dx 0.8.0",
        "dx 0.7.0-alpha.1",
        "not a version",
    ] {
        let mut f = Fixture::healthy("linux");
        f.output("dx", &["--version"], version);
        assert_eq!(status(&diagnose(&f, Platform::Android), "dx"), Status::Fail);
    }
}

#[test]
fn java_8_and_jre_only_are_rejected() {
    let mut f = Fixture::healthy("linux");
    f.output("java", &["-version"], "java version \"1.8.0_402\"");
    f.commands.remove("javac -version");
    let report = diagnose(&f, Platform::Android);
    assert_eq!(status(&report, "java"), Status::Fail);
    assert_eq!(status(&report, "javac"), Status::Fail);
}

#[test]
fn java_home_overrides_a_healthy_path() {
    let mut f = Fixture::healthy("windows");
    f.env.insert("JAVA_HOME".into(), "broken-jdk".into());
    assert_eq!(
        status(&diagnose(&f, Platform::Android), "java"),
        Status::Fail
    );
}

#[test]
fn missing_unauthorized_and_offline_devices_are_not_ready() {
    for devices in [
        "List of devices attached\n",
        "List of devices attached\nABC unauthorized\n",
        "List of devices attached\nemulator-5554 offline\n",
        "* daemon started successfully *\nList of devices attached\n",
    ] {
        let mut f = Fixture::healthy("linux");
        f.devices(devices);
        assert_eq!(
            status(&diagnose(&f, Platform::Android), "android.devices"),
            Status::Fail
        );
    }
}

#[test]
fn mixed_devices_warn_but_allow_ready_device() {
    let mut f = Fixture::healthy("linux");
    f.devices("List of devices attached\nphone unauthorized\nemulator-5554 device model:Pixel\n");
    let report = diagnose(&f, Platform::Android);
    assert!(report.ready());
    assert_eq!(status(&report, "android.device-warning"), Status::Warning);
}

#[test]
fn adb_daemon_failure_is_not_reported_as_no_devices() {
    let mut f = Fixture::healthy("linux");
    f.commands.remove(&key(
        Path::new("test-sdk/platform-tools/adb").as_os_str(),
        &["devices", "-l"],
    ));
    let report = diagnose(&f, Platform::Android);
    assert_eq!(status(&report, "android.devices"), Status::Fail);
    assert!(report
        .checks
        .iter()
        .find(|c| c.id == "android.devices")
        .unwrap()
        .detail
        .contains("could not run"));
}

#[test]
fn broken_sdk_override_does_not_silently_fall_back() {
    let mut f = Fixture::healthy("linux");
    f.env.insert("ANDROID_HOME".into(), "missing".into());
    f.env.insert("ANDROID_SDK_ROOT".into(), "test-sdk".into());
    let report = diagnose(&f, Platform::Android);
    assert_eq!(status(&report, "android.sdk"), Status::Fail);
    assert_eq!(status(&report, "android.sdk-env"), Status::Fail);
}

#[test]
fn legacy_sdk_variable_is_supported() {
    let mut f = Fixture::healthy("linux");
    f.env.remove("ANDROID_HOME");
    f.env.insert("ANDROID_SDK_ROOT".into(), "test-sdk".into());
    assert!(diagnose(&f, Platform::Android).ready());
}

#[test]
fn ndk_requires_compiler_and_metadata() {
    let mut f = Fixture::healthy("linux");
    f.files
        .remove(Path::new("test-sdk/ndk/28.2.13676358/source.properties"));
    assert_eq!(
        status(&diagnose(&f, Platform::Android), "android.ndk"),
        Status::Fail
    );
}

#[test]
fn explicit_invalid_ndk_is_not_hidden() {
    let mut f = Fixture::healthy("linux");
    f.env.insert("ANDROID_NDK_HOME".into(), "missing".into());
    assert_eq!(
        status(&diagnose(&f, Platform::Android), "android.ndk"),
        Status::Fail
    );
}

#[test]
fn ndk_versions_use_numeric_order() {
    let mut f = Fixture::healthy("linux");
    f.dirs.insert(PathBuf::from("test-sdk/ndk/9.0.0"));
    f.dirs.insert(PathBuf::from("test-sdk/ndk/not-a-version"));
    assert!(diagnose(&f, Platform::Android).ready());
}

#[test]
fn empty_sdk_platform_and_build_tools_directories_are_not_enough() {
    let mut f = Fixture::healthy("linux");
    f.files
        .remove(Path::new("test-sdk/platforms/android-35/android.jar"));
    f.files
        .remove(Path::new("test-sdk/build-tools/35.0.0/aapt2"));
    let report = diagnose(&f, Platform::Android);
    assert_eq!(status(&report, "android.platforms"), Status::Fail);
    assert_eq!(status(&report, "android.build-tools"), Status::Fail);
}

#[test]
fn redirected_windows_localappdata_falls_back_to_profile() {
    let mut f = Fixture::healthy("windows");
    f.env.remove("ANDROID_HOME");
    f.env
        .insert("LOCALAPPDATA".into(), "redirected-sandbox".into());
    f.env.insert("USERPROFILE".into(), "test-user".into());
    let sdk = PathBuf::from("test-user").join("AppData/Local/Android/Sdk");
    f.dirs.insert(sdk.clone());
    f.dirs.insert(sdk.join("platform-tools"));
    assert_eq!(
        status(&diagnose(&f, Platform::Android), "android.sdk"),
        Status::Pass
    );
    f.env
        .insert("ANDROID_HOME".into(), "broken-override".into());
    assert_eq!(
        status(&diagnose(&f, Platform::Android), "android.sdk"),
        Status::Fail
    );
}

#[test]
fn standard_sdk_directories_are_detected() {
    for (os, variable, suffix) in [
        ("windows", "LOCALAPPDATA", "Android/Sdk"),
        ("linux", "HOME", "Android/Sdk"),
        ("macos", "HOME", "Library/Android/sdk"),
    ] {
        let mut f = Fixture::healthy(os);
        f.env.remove("ANDROID_HOME");
        f.env.insert(variable.into(), "test-user".into());
        let sdk = PathBuf::from("test-user").join(suffix);
        f.dirs.insert(sdk.clone());
        f.dirs.insert(sdk.join("platform-tools"));
        assert_eq!(
            status(&diagnose(&f, Platform::Android), "android.sdk"),
            Status::Pass
        );
    }
}
