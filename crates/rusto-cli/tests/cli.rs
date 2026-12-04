#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Public CLI contract tests. Doctor runs with an empty PATH to be deterministic.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rusto"))
        .args(args)
        .env("PATH", "")
        .env_remove("ANDROID_HOME")
        .env_remove("ANDROID_SDK_ROOT")
        .env_remove("ANDROID_NDK_HOME")
        .env_remove("NDK_HOME")
        .env_remove("JAVA_HOME")
        .env_remove("HOME")
        .env_remove("LOCALAPPDATA")
        .env_remove("USERPROFILE")
        .output()
        .expect("rusto should start")
}

#[test]
fn help_lists_only_implemented_commands() {
    let output = run(&["--help"]);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert!(text.contains("doctor"));
    assert!(text.contains("--verbose") && text.contains("--quiet"));
    assert!(!text.contains("publish"));
}

#[test]
fn version_works() {
    let output = run(&["--version"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn doctor_help_includes_global_flags() {
    let output = run(&["doctor", "--help"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    for flag in ["--json", "--platform", "--quiet", "--verbose"] {
        assert!(text.contains(flag));
    }
}

#[test]
fn missing_toolchain_returns_one_and_fixes() {
    let output = run(&["doctor", "--platform", "android"]);
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Fix:") && text.contains("ANDROID_HOME"));
    assert!(output.stderr.is_empty());
}

#[test]
fn doctor_json_is_valid_and_contains_actionable_failures() {
    let output = run(&["doctor", "--platform", "android", "--json"]);
    assert_eq!(output.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["schema_version"], 1);
    assert!(value["checks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|c| c["id"] == "rustc" && c["status"] == "fail" && c["fix"].is_string()));
}

#[test]
fn quiet_suppresses_summary_but_preserves_failures() {
    let output = run(&["doctor", "--quiet", "--platform", "android"]);
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(!text.contains("Rusto doctor"));
    assert!(text.contains("Fix:"));
}

#[test]
fn verbosity_flags_work_before_or_after_subcommand() {
    for args in [
        ["--verbose", "doctor", "--platform", "android"],
        ["doctor", "--verbose", "--platform", "android"],
    ] {
        assert!(String::from_utf8_lossy(&run(&args).stdout).contains("Finished in"));
    }
}

#[test]
fn conflicting_flags_and_unknown_commands_return_usage_error() {
    for args in [
        vec!["doctor", "--quiet", "--verbose"],
        vec!["publish"],
        vec!["doctor", "--platform", "web"],
        vec!["doctor", "--fix"],
    ] {
        assert_eq!(run(&args).status.code(), Some(2));
    }
}
