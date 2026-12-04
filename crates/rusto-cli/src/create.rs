//! `rusto create`: prompts, project scaffolding and optional Git initialization.

use anyhow::{bail, Context};
use clap::Args;
use rusto_build::probe::{Probe, SystemProbe};
use rusto_build::project::{create_project, ProjectOptions};
use std::ffi::OsStr;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::PathBuf;
use std::time::Instant;

#[derive(Args)]
pub(crate) struct CreateArgs {
    /// New Cargo package / directory name (not a path)
    name: String,
    /// Application ID for Android and iOS, e.g. com.example.myapp
    #[arg(long)]
    package_id: Option<String>,
    /// Name shown in the starter screen
    #[arg(long)]
    display_name: Option<String>,
    /// Existing directory in which to create the new app
    #[arg(long, default_value = ".")]
    parent: PathBuf,
    /// Skip initializing a Git repository
    #[arg(long)]
    no_git: bool,
    /// Use defaults for omitted options without prompting
    #[arg(short = 'y', long)]
    yes: bool,
    /// Starter modules (only 'none' is available until native-module milestones)
    #[arg(long, value_delimiter = ',', default_value = "none")]
    modules: Vec<String>,
}

fn prompt(
    reader: &mut impl BufRead,
    writer: &mut impl Write,
    label: &str,
    default: &str,
) -> anyhow::Result<String> {
    write!(writer, "{label} [{default}]: ")?;
    writer.flush()?;
    let mut input = String::new();
    if reader.read_line(&mut input)? == 0 {
        bail!("Input closed before setup finished. Use --yes to accept defaults, or pass --package-id and --display-name.");
    }
    let input = input.trim();
    Ok(if input.is_empty() {
        default.to_owned()
    } else {
        input.to_owned()
    })
}

pub(crate) fn run(args: CreateArgs, verbose: bool, quiet: bool) -> anyhow::Result<()> {
    let started = Instant::now();
    if args.modules != ["none"] {
        bail!("Native starter modules are not available yet. Use --modules none; secure-storage begins in milestone 4, and the remaining modules in milestone 5. No project was created.");
    }
    let mut options = ProjectOptions::new(args.name)?;
    let interactive =
        !args.yes && !quiet && io::stdin().is_terminal() && io::stdout().is_terminal();
    let mut reader = io::stdin().lock();
    let mut writer = io::stdout().lock();
    options.package_id = match args.package_id {
        Some(value) => value,
        None if interactive => prompt(&mut reader, &mut writer, "Package ID", &options.package_id)?,
        None => options.package_id,
    };
    options.display_name = match args.display_name {
        Some(value) => value,
        None if interactive => prompt(
            &mut reader,
            &mut writer,
            "Display name",
            &options.display_name,
        )?,
        None => options.display_name,
    };
    let project = create_project(&args.parent, &options).context("Project creation failed")?;
    if !args.no_git {
        let result = match project.directory.to_str() {
            Some(path) => SystemProbe::default()
                .run(OsStr::new("git"), &["-C", path, "init", "--quiet"])
                .map(|_| ())
                .map_err(|error| error.to_string()),
            None => Err("the project path cannot be passed to Git as Unicode".into()),
        };
        if let Err(error) = result {
            eprintln!("warning: Project files were created, but Git initialization failed: {error}. Run `git init` inside the new project, or use --no-git next time.");
        }
    }
    if !quiet {
        writeln!(
            writer,
            "Created {} at {}",
            options.name,
            project.directory.display()
        )?;
        writeln!(
            writer,
            "\nOpen that directory, then run:\n  cargo check\n  cargo run"
        )?;
        writeln!(writer, "\nThe first build needs crates.io access and Dioxus desktop prerequisites.\nMobile builds and native modules follow in later milestones.")?;
        if verbose {
            for file in &project.files {
                writeln!(writer, "  + {}", file.display())?;
            }
            writeln!(
                writer,
                "Created {} files in {:.2}s",
                project.files.len(),
                started.elapsed().as_secs_f64()
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::prompt;
    use std::io::Cursor;

    #[test]
    fn prompts_accept_defaults_and_trim_custom_input() -> anyhow::Result<()> {
        let mut output = Vec::new();
        assert_eq!(
            prompt(
                &mut Cursor::new(b"\n"),
                &mut output,
                "Package ID",
                "com.example.demo"
            )?,
            "com.example.demo"
        );
        assert_eq!(
            prompt(
                &mut Cursor::new(b"  com.acme.demo  \r\n"),
                &mut output,
                "Package ID",
                "default"
            )?,
            "com.acme.demo"
        );
        assert!(String::from_utf8(output)?.contains("Package ID [com.example.demo]:"));
        Ok(())
    }

    #[test]
    fn eof_does_not_silently_accept_defaults() {
        assert!(prompt(&mut Cursor::new(b""), &mut Vec::new(), "Name", "demo").is_err());
    }
}
