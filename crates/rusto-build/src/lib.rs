//! Toolchain diagnostics used by the Rusto CLI.
//!
//! Diagnostics are separated from process execution so they can be tested on
//! machines both with and without Android or Apple tooling.
//!
//! ```no_run
//! use rusto_build::doctor::{diagnose, Platform};
//! use rusto_build::probe::SystemProbe;
//! let report = diagnose(&SystemProbe::default(), Platform::Android);
//! for check in report.checks {
//!     println!("{}: {}", check.id, check.detail);
//! }
//! ```

pub mod doctor;
pub mod probe;
pub mod project;
