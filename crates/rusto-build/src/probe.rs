//! Bounded, shell-free tool execution and injectable environment access.

use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Errors querying a tool. A timeout never counts as an installed, working tool.
#[derive(Debug, thiserror::Error)]
pub enum ProbeError {
    /// The executable could not start, or its output could not be read.
    #[error("could not run {program}: {source}")]
    Io {
        /// Attempted executable.
        program: String,
        /// Underlying operating system error.
        source: std::io::Error,
    },
    /// The subprocess did not exit within the limit.
    #[error("{0} timed out; check that the tool runs in your terminal")]
    Timeout(String),
    /// The tool ran but returned a failure status.
    #[error("{program} exited unsuccessfully: {detail}")]
    Failed {
        /// Attempted executable.
        program: String,
        /// Captured tool error, bounded to a small size.
        detail: String,
    },
}

/// All external inputs used by the doctor; tests supply isolated fixtures.
pub trait Probe {
    /// Run an executable directly, without a shell, returning stdout and stderr.
    fn run(&self, program: &OsStr, args: &[&str]) -> Result<String, ProbeError>;
    /// Read a nonempty environment variable without mutating process state.
    fn env(&self, key: &str) -> Option<OsString>;
    /// Test a directory's existence.
    fn is_dir(&self, path: &Path) -> bool;
    /// Test a regular file's existence.
    fn is_file(&self, path: &Path) -> bool;
    /// List immediate child directories, or an empty list when inaccessible.
    fn directories(&self, path: &Path) -> Vec<PathBuf>;
    /// Read a small metadata file.
    fn read_text(&self, path: &Path) -> Option<String>;
    /// Host OS name, matching Rust's `std::env::consts::OS`.
    fn os(&self) -> &str;
}

/// Real machine access. Each tool has a 15-second timeout by default.
pub struct SystemProbe {
    /// Maximum duration of each tool invocation.
    pub timeout: Duration,
}

impl Default for SystemProbe {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(15),
        }
    }
}

// Drain pipes continuously so a verbose subprocess cannot fill a pipe and hang.
// Only retain the first 64 KiB. Detached readers cannot hold up a timed-out call.
fn capture(mut reader: impl Read + Send + 'static) -> mpsc::Receiver<std::io::Result<Vec<u8>>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut captured = Vec::new();
        let mut buffer = [0; 4096];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => {
                    let _ = tx.send(Ok(captured));
                    break;
                }
                Ok(n) => {
                    let keep = n.min(65536usize.saturating_sub(captured.len()));
                    captured.extend_from_slice(&buffer[..keep]);
                }
                Err(e) => {
                    let _ = tx.send(Err(e));
                    break;
                }
            }
        }
    });
    rx
}

impl Probe for SystemProbe {
    fn run(&self, program: &OsStr, args: &[&str]) -> Result<String, ProbeError> {
        let label = program.to_string_lossy().into_owned();
        let io_error = |source| ProbeError::Io {
            program: label.clone(),
            source,
        };
        let mut command = Command::new(program);
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }
        let mut child = command.spawn().map_err(io_error)?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| io_error(std::io::Error::other("stdout pipe missing")))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| io_error(std::io::Error::other("stderr pipe missing")))?;
        let stdout = capture(stdout);
        let stderr = capture(stderr);
        let deadline = Instant::now() + self.timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20))
                }
                Ok(None) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(ProbeError::Timeout(label));
                }
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(io_error(e));
                }
            }
        };
        let mut output = String::new();
        for receiver in [stdout, stderr] {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let bytes = receiver
                .recv_timeout(remaining)
                .map_err(|_| ProbeError::Timeout(label.clone()))?
                .map_err(io_error)?;
            output.push_str(&String::from_utf8_lossy(&bytes));
            output.push('\n');
        }
        if status.success() {
            Ok(output.trim().to_owned())
        } else {
            Err(ProbeError::Failed {
                program: label,
                detail: if output.trim().is_empty() {
                    format!("{status}; the tool produced no diagnostic output")
                } else {
                    output.trim().chars().take(1000).collect()
                },
            })
        }
    }

    fn env(&self, key: &str) -> Option<OsString> {
        std::env::var_os(key).filter(|value| !value.is_empty())
    }
    fn is_dir(&self, path: &Path) -> bool {
        path.is_dir()
    }
    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }
    fn directories(&self, path: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(path)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect()
    }
    fn read_text(&self, path: &Path) -> Option<String> {
        let file = std::fs::File::open(path).ok()?;
        let mut text = String::new();
        file.take(65536).read_to_string(&mut text).ok()?;
        Some(text)
    }
    fn os(&self) -> &str {
        std::env::consts::OS
    }
}
