//! Rusto command-line entry point.

mod create;

use anyhow::Context;
use clap::{Parser, Subcommand, ValueEnum};
use rusto_build::doctor::{diagnose, Platform, Status};
use rusto_build::probe::SystemProbe;
use std::io::{self, Write};
use std::process::ExitCode;
use std::time::Instant;

#[derive(Parser)]
#[command(
    name = "rusto",
    version,
    about = "Build mobile apps in Rust",
    long_about = "Rusto — a Rust mobile development toolkit.\nCreate a Dioxus starter app and diagnose your toolchains. Native mobile builds follow in later milestones."
)]
struct Cli {
    /// Include successful check details and elapsed time
    #[arg(short, long, global = true, conflicts_with = "quiet")]
    verbose: bool,
    /// Suppress successful checks and summary; failures remain visible
    #[arg(short, long, global = true)]
    quiet: bool,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a Dioxus counter app with Rusto configuration
    Create(create::CreateArgs),
    /// Check Rust, mobile toolchains, SDKs and connected devices
    Doctor {
        /// Which toolchain to check (all includes iOS only on macOS)
        #[arg(long, value_enum, default_value = "all")]
        platform: Target,
        /// Emit a machine-readable report (exit 1 when checks fail)
        #[arg(long)]
        json: bool,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Target {
    Android,
    Ios,
    All,
}

fn run(cli: Cli) -> anyhow::Result<ExitCode> {
    match cli.command {
        Commands::Create(args) => {
            create::run(args, cli.verbose, cli.quiet)?;
            Ok(ExitCode::SUCCESS)
        }
        Commands::Doctor { platform, json } => {
            let started = Instant::now();
            let platform = match platform {
                Target::Android => Platform::Android,
                Target::Ios => Platform::Ios,
                Target::All => Platform::All,
            };
            let report = diagnose(&SystemProbe::default(), platform);
            let mut out = io::stdout().lock();
            if json {
                serde_json::to_writer_pretty(&mut out, &report)
                    .context("Could not write diagnostic JSON")?;
                writeln!(out)?;
            } else {
                if !cli.quiet {
                    writeln!(out, "Rusto doctor — {}\n", report.host)?;
                }
                for check in &report.checks {
                    if cli.quiet && check.status == Status::Pass {
                        continue;
                    }
                    let icon = match check.status {
                        Status::Pass => "✔",
                        Status::Warning => "!",
                        Status::Fail => "✘",
                    };
                    writeln!(out, "{icon} {}", check.name)?;
                    if cli.verbose || check.status != Status::Pass {
                        for line in check.detail.lines() {
                            writeln!(out, "    {line}")?;
                        }
                    }
                    if let Some(fix) = &check.fix {
                        writeln!(out, "    Fix: {fix}")?;
                    }
                }
                if !cli.quiet {
                    let failed = report
                        .checks
                        .iter()
                        .filter(|c| c.status == Status::Fail)
                        .count();
                    writeln!(
                        out,
                        "\n{} checks, {failed} failures. {}",
                        report.checks.len(),
                        if report.ready() {
                            "Toolchain checks passed; mobile builds are not implemented yet."
                        } else {
                            "Resolve the failures above, then rerun rusto doctor."
                        }
                    )?;
                    if cli.verbose {
                        writeln!(out, "Finished in {:.2}s", started.elapsed().as_secs_f64())?;
                    }
                }
            }
            Ok(if report.ready() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
