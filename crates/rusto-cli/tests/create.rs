#![allow(clippy::unwrap_used, clippy::expect_used)]
//! End-to-end project creation, including a separate real-framework CI gate.

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn create(parent: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rusto"))
        .current_dir(parent)
        .arg("create")
        .args(args)
        .env("PATH", "")
        .stdin(Stdio::null())
        .output()
        .expect("rusto should start")
}

#[test]
fn help_exposes_create_options_and_global_flags() {
    let output = Command::new(env!("CARGO_BIN_EXE_rusto"))
        .args(["create", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    for flag in [
        "--package-id",
        "--display-name",
        "--parent",
        "--modules",
        "--no-git",
        "--yes",
        "--verbose",
        "--quiet",
    ] {
        assert!(text.contains(flag), "{flag}");
    }
}

#[test]
fn creates_app_noninteractively_without_git_or_network() {
    let root = tempfile::tempdir().unwrap();
    let output = create(root.path(), &["demo", "--yes", "--no-git"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(root.path().join("demo/src/main.rs").is_file());
    assert!(!root.path().join("demo/.git").exists());
    assert!(String::from_utf8_lossy(&output.stdout).contains("cargo check"));
}

#[test]
fn explicit_metadata_is_written_and_parent_flag_is_honored() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir(root.path().join("apps")).unwrap();
    let output = create(
        root.path(),
        &[
            "my-app",
            "--parent",
            "apps",
            "--package-id",
            "dev.rusto.sample",
            "--display-name",
            "My custom app",
            "--no-git",
        ],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let config: toml::Value = fs::read_to_string(root.path().join("apps/my-app/Rusto.toml"))
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(
        config["app"]["display_name"].as_str(),
        Some("My custom app")
    );
    assert_eq!(
        config["app"]["package_id"].as_str(),
        Some("dev.rusto.sample")
    );
}

#[test]
fn unavailable_git_warns_but_keeps_the_created_app() {
    let root = tempfile::tempdir().unwrap();
    let output = create(root.path(), &["demo", "--yes"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Git initialization failed"));
    assert!(root.path().join("demo/Cargo.toml").is_file());
}

#[test]
fn piped_input_uses_defaults_without_waiting_for_prompts() {
    let root = tempfile::tempdir().unwrap();
    let output = create(root.path(), &["demo", "--no-git"]);
    assert!(output.status.success());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("Package ID ["));
}

#[test]
fn quiet_and_verbose_output_have_distinct_contracts() {
    let root = tempfile::tempdir().unwrap();
    let quiet = create(root.path(), &["silent", "--quiet", "--no-git"]);
    assert!(quiet.status.success() && quiet.stdout.is_empty() && quiet.stderr.is_empty());
    let verbose = create(root.path(), &["detailed", "--verbose", "--no-git"]);
    assert!(verbose.status.success());
    assert!(String::from_utf8_lossy(&verbose.stdout).contains("Created 9 files in"));
}

#[test]
fn rejects_invalid_input_and_future_modules_without_writing_files() {
    let root = tempfile::tempdir().unwrap();
    for args in [
        vec!["../escape", "--no-git"],
        vec!["demo", "--package-id", "bad-id", "--no-git"],
        vec!["demo", "--modules", "camera", "--no-git"],
    ] {
        let output = create(root.path(), &args);
        assert_eq!(output.status.code(), Some(1));
        assert!(!output.stderr.is_empty());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
    }
}

#[test]
fn repeat_create_preserves_a_modified_project() {
    let root = tempfile::tempdir().unwrap();
    assert!(create(root.path(), &["demo", "--no-git"]).status.success());
    let source = root.path().join("demo/src/main.rs");
    fs::write(&source, "// User edits").unwrap();
    let output = create(root.path(), &["demo", "--no-git"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("already exists"));
    assert_eq!(fs::read_to_string(source).unwrap(), "// User edits");
}

#[test]
fn generated_manifest_is_accepted_by_real_cargo_without_resolving_dependencies() {
    let root = tempfile::tempdir().unwrap();
    assert!(create(root.path(), &["demo", "--no-git"]).status.success());
    let output = Command::new("cargo")
        .current_dir(root.path().join("demo"))
        .args([
            "metadata",
            "--no-deps",
            "--offline",
            "--format-version",
            "1",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(metadata["packages"][0]["name"], "demo");
    assert_eq!(metadata["packages"][0]["dependencies"][0]["name"], "dioxus");
}

#[test]
#[ignore = "Requires crates.io access and Dioxus desktop prerequisites; run explicitly in CI"]
fn generated_app_compiles_for_host() {
    let root = tempfile::tempdir().unwrap();
    assert!(
        create(root.path(), &["acceptance-app", "--no-git", "--yes"])
            .status
            .success()
    );
    let output = Command::new("cargo")
        .current_dir(root.path().join("acceptance-app"))
        .arg("check")
        .env("CARGO_TARGET_DIR", root.path().join("build-output"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "Real Dioxus host compilation failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
