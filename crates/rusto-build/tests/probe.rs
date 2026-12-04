//! Real subprocess boundary tests, independent of Android tooling.

use rusto_build::probe::{Probe, ProbeError, SystemProbe};
use std::ffi::OsStr;
use std::time::Duration;

#[test]
fn captures_successful_tool_output() {
    let result = SystemProbe::default().run(OsStr::new("rustc"), &["--version"]);
    assert!(result.is_ok_and(|s| s.starts_with("rustc ")));
}

#[test]
fn missing_program_returns_error() {
    assert!(matches!(
        SystemProbe::default().run(OsStr::new("rusto-nonexistent-executable-539ab0"), &[]),
        Err(ProbeError::Io { .. })
    ));
}

#[test]
fn nonzero_exit_is_failure_even_when_tool_prints_output() {
    assert!(matches!(
        SystemProbe::default().run(OsStr::new("rustc"), &["--rusto-invalid-argument"]),
        Err(ProbeError::Failed { .. })
    ));
}

#[test]
fn timeout_is_bounded() {
    let probe = SystemProbe {
        timeout: Duration::ZERO,
    };
    let started = std::time::Instant::now();
    let result = probe.run(OsStr::new("rustc"), &["--version"]);
    // A zero-timeout call can finish before try_wait on a fast host; both results
    // are legitimate. It must never hang or return an unrelated error.
    assert!(matches!(result, Err(ProbeError::Timeout(_)) | Ok(_)));
    assert!(started.elapsed() < Duration::from_secs(5));
}
