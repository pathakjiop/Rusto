//! Embedded Dioxus project scaffolding. Creating a project never downloads crates.
//!
//! ```no_run
//! use rusto_build::project::{create_project, ProjectOptions};
//! let options = ProjectOptions::new("hello-rusto")?;
//! let project = create_project(std::path::Path::new("."), &options)?;
//! println!("Created {}", project.directory.display());
//! # Ok::<(), rusto_build::project::ProjectError>(())
//! ```

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Exact Dioxus version used by the embedded starter.
pub const DIOXUS_VERSION: &str = "0.7.10";

/// User-supplied names, validated before any filesystem changes.
#[derive(Clone, Debug)]
pub struct ProjectOptions {
    /// Portable Cargo package name and new directory name.
    pub name: String,
    /// Android application ID / iOS bundle identifier.
    pub package_id: String,
    /// Human-readable app name.
    pub display_name: String,
}

impl ProjectOptions {
    /// Construct safe default names; optional overrides are validated at creation.
    pub fn new(name: impl Into<String>) -> Result<Self, ProjectError> {
        let name = name.into();
        validate_name(&name)?;
        let suffix: String = name
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase();
        let suffix = if suffix.starts_with(|c: char| c.is_ascii_alphabetic()) {
            suffix
        } else {
            format!("app{suffix}")
        };
        let display_name = name
            .split(['-', '_'])
            .filter(|word| !word.is_empty())
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        Ok(Self {
            name,
            package_id: format!("com.example.{suffix}"),
            display_name: if display_name.is_empty() {
                "My App".into()
            } else {
                display_name
            },
        })
    }

    /// Check the complete options, including values changed after construction.
    pub fn validate(&self) -> Result<(), ProjectError> {
        validate_name(&self.name)?;
        validate_package_id(&self.package_id)?;
        if self.display_name.trim().is_empty()
            || self.display_name.chars().count() > 80
            || self.display_name.chars().any(char::is_control)
        {
            return Err(ProjectError::Invalid { field: "display_name", reason: "Use 1-80 visible characters; control characters and blank names are not allowed.".into() });
        }
        Ok(())
    }
}

/// Generated project location and file inventory, excluding Git metadata.
#[derive(Debug)]
pub struct CreatedProject {
    /// Absolute path to the new project.
    pub directory: PathBuf,
    /// Relative names of the files written.
    pub files: Vec<PathBuf>,
}

/// Actionable creation errors. Existing destinations are never changed.
#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    /// A name or identifier failed validation.
    #[error("invalid {field}: {reason}")]
    Invalid {
        /// Name of the invalid input.
        field: &'static str,
        /// Explanation and repair hint.
        reason: String,
    },
    /// Destination is already occupied, including a symlink or empty directory.
    #[error("destination already exists: {0}. Choose another name or parent directory; Rusto will not overwrite it.")]
    Exists(PathBuf),
    /// The parent cannot be accessed or is not a directory.
    #[error("cannot use parent directory {path}: {source}")]
    Parent {
        /// Requested parent.
        path: PathBuf,
        /// Operating system error.
        source: std::io::Error,
    },
    /// A write failed; a partial new project may remain for manual inspection.
    #[error("could not create {path}: {source}. A partial new project may remain; inspect it before retrying. No existing project was overwritten.")]
    Write {
        /// File or directory whose creation failed.
        path: PathBuf,
        /// Operating system error.
        source: std::io::Error,
    },
    /// An embedded template is inconsistent with the renderer.
    #[error("invalid embedded template: {0}; report this Rusto version's template error")]
    Template(String),
}

/// Validate a portable Cargo name, excluding Rust keywords and Windows devices.
pub fn validate_name(name: &str) -> Result<(), ProjectError> {
    let keywords = [
        "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn",
        "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
        "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe",
        "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do",
        "final", "gen", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield",
        "try",
    ];
    let lower = name.to_ascii_lowercase();
    let windows_device = ["con", "prn", "aux", "nul", "conin$", "conout$"]
        .contains(&lower.as_str())
        || (lower.len() == 4
            && (lower.starts_with("com") || lower.starts_with("lpt"))
            && matches!(lower.as_bytes()[3], b'1'..=b'9'));
    let first_ok = name
        .as_bytes()
        .first()
        .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_');
    if name.is_empty()
        || name.len() > 64
        || !first_ok
        || name == "_"
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        || keywords.contains(&name)
        || windows_device
    {
        return Err(ProjectError::Invalid { field: "name", reason: "Use 1-64 ASCII letters, digits, '-' or '_', starting with a letter or underscore. Rust keywords, '_' and Windows device names are reserved. Pass a name, not a path.".into() });
    }
    Ok(())
}

/// Validate the conservative shared Android/iOS identifier format.
/// Underscores and hyphens are excluded so one ID works on both platforms.
pub fn validate_package_id(id: &str) -> Result<(), ProjectError> {
    if id.len() > 255
        || !id.contains('.')
        || !id.split('.').all(|segment| {
            segment
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphabetic)
                && segment.bytes().all(|c| c.is_ascii_alphanumeric())
        })
    {
        return Err(ProjectError::Invalid { field: "package_id", reason: "Use at least two dot-separated ASCII segments, each starting with a letter and containing only letters/digits (for example com.example.myapp); maximum 255 characters.".into() });
    }
    Ok(())
}

const TEXT_FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        include_str!("../../../templates/default/Cargo.toml.tmpl"),
    ),
    (
        "Rusto.toml",
        include_str!("../../../templates/default/Rusto.toml.tmpl"),
    ),
    (
        "src/main.rs",
        include_str!("../../../templates/default/src/main.rs.tmpl"),
    ),
    (
        "assets/main.css",
        include_str!("../../../templates/default/assets/main.css"),
    ),
    (
        ".gitignore",
        include_str!("../../../templates/default/gitignore.tmpl"),
    ),
    (
        "README.md",
        include_str!("../../../templates/default/README.md.tmpl"),
    ),
    (
        "native/README.md",
        include_str!("../../../templates/default/native/README.md"),
    ),
];
const BINARY_FILES: &[(&str, &[u8])] = &[
    (
        "assets/icon.png",
        include_bytes!("../../../templates/default/assets/icon.png"),
    ),
    (
        "assets/splash.png",
        include_bytes!("../../../templates/default/assets/splash.png"),
    ),
];

// Replace tokens in the template only. Never reinterpret user text as a second
// template pass, so a display name containing a token remains literal data.
fn render(template: &str, values: &BTreeMap<&str, String>) -> Result<String, ProjectError> {
    let mut remaining = template;
    let mut rendered = String::new();
    while let Some(start) = remaining.find("{{rusto.") {
        rendered.push_str(&remaining[..start]);
        let token = &remaining[start + 8..];
        let end = token
            .find("}}")
            .ok_or_else(|| ProjectError::Template("unclosed token".into()))?;
        let name = &token[..end];
        rendered.push_str(
            values
                .get(name)
                .ok_or_else(|| ProjectError::Template(format!("unknown token {name}")))?,
        );
        remaining = &token[end + 2..];
    }
    rendered.push_str(remaining);
    Ok(rendered)
}

/// Render the embedded starter into `parent/options.name`.
///
/// All inputs and templates are checked before creating the directory. Existing
/// paths (even empty directories) are refused. Files are opened with create-new
/// semantics. On I/O failure, partial output is retained rather than recursively
/// deleting a directory another process might have started editing.
pub fn create_project(
    parent: &Path,
    options: &ProjectOptions,
) -> Result<CreatedProject, ProjectError> {
    options.validate()?;
    let values = BTreeMap::from([
        ("name", options.name.clone()),
        (
            "name_toml",
            toml::Value::String(options.name.clone()).to_string(),
        ),
        (
            "package_id_toml",
            toml::Value::String(options.package_id.clone()).to_string(),
        ),
        (
            "display_name_toml",
            toml::Value::String(options.display_name.clone()).to_string(),
        ),
        ("display_name_rust", format!("{:?}", options.display_name)),
        ("dioxus_version", DIOXUS_VERSION.to_owned()),
    ]);
    let mut rendered: Vec<(&str, Vec<u8>)> = TEXT_FILES
        .iter()
        .map(|(name, template)| render(template, &values).map(|text| (*name, text.into_bytes())))
        .collect::<Result<_, _>>()?;
    rendered.extend(
        BINARY_FILES
            .iter()
            .map(|(name, bytes)| (*name, bytes.to_vec())),
    );
    let parent = parent
        .canonicalize()
        .map_err(|source| ProjectError::Parent {
            path: parent.to_owned(),
            source,
        })?;
    if !parent.is_dir() {
        return Err(ProjectError::Parent {
            path: parent,
            source: std::io::Error::new(
                std::io::ErrorKind::NotADirectory,
                "Choose an existing directory",
            ),
        });
    }
    let directory = parent.join(&options.name);
    if fs::symlink_metadata(&directory).is_ok() {
        return Err(ProjectError::Exists(directory));
    }
    fs::create_dir(&directory).map_err(|source| {
        if source.kind() == std::io::ErrorKind::AlreadyExists {
            ProjectError::Exists(directory.clone())
        } else {
            ProjectError::Write {
                path: directory.clone(),
                source,
            }
        }
    })?;
    let mut files = Vec::new();
    for (relative, contents) in rendered {
        let path = directory.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| ProjectError::Write {
                path: parent.to_owned(),
                source,
            })?;
        }
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|source| ProjectError::Write {
                path: path.clone(),
                source,
            })?;
        file.write_all(&contents)
            .map_err(|source| ProjectError::Write { path, source })?;
        files.push(PathBuf::from(relative));
    }
    Ok(CreatedProject { directory, files })
}
