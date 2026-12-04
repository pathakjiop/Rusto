#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Filesystem, validation and escaping contracts for the embedded starter.

use rusto_build::project::{
    create_project, validate_name, validate_package_id, ProjectError, ProjectOptions,
    DIOXUS_VERSION,
};
use std::fs;

#[test]
fn defaults_produce_portable_app_identity() {
    let options = ProjectOptions::new("hello-rusto").unwrap();
    assert_eq!(options.package_id, "com.example.hellorusto");
    assert_eq!(options.display_name, "Hello Rusto");
    for name in ["_123", "__", "Demo_App", "my--app"] {
        ProjectOptions::new(name).unwrap().validate().unwrap();
    }
}

#[test]
fn rejects_path_traversal_keywords_and_reserved_device_names() {
    for name in [
        "",
        ".",
        "..",
        "../escape",
        "a/b",
        "a\\b",
        "C:app",
        "5app",
        "a b",
        "fn",
        "Self",
        "async",
        "gen",
        "_",
        "nul",
        "CON",
        "com1",
        "LPT9",
        "trailing.",
        "日本語",
        "a\n",
    ] {
        assert!(validate_name(name).is_err(), "accepted {name:?}");
    }
    assert!(validate_name(&"a".repeat(65)).is_err());
    assert!(validate_name(&"a".repeat(64)).is_ok());
}

#[test]
fn package_ids_fit_both_platforms() {
    for id in ["com.example.app", "dev.Rusto.demo2"] {
        validate_package_id(id).unwrap();
    }
    for id in [
        "demo",
        "com..app",
        ".com.app",
        "com.app.",
        "com.1app",
        "com.my_app",
        "com.my-app",
        "com.日本語",
        "com.app\n",
        "com.app\"\n[other]",
    ] {
        assert!(validate_package_id(id).is_err(), "accepted {id:?}");
    }
}

#[test]
fn writes_real_dioxus_project_with_assets_and_isolated_workspace() {
    let parent = tempfile::tempdir().unwrap();
    let project = create_project(parent.path(), &ProjectOptions::new("demo-app").unwrap()).unwrap();
    assert_eq!(project.files.len(), 9);
    let cargo: toml::Value = fs::read_to_string(project.directory.join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(cargo["package"]["name"].as_str(), Some("demo-app"));
    assert_eq!(
        cargo["dependencies"]["dioxus"]["version"].as_str(),
        Some(format!("={DIOXUS_VERSION}").as_str())
    );
    assert_eq!(cargo["features"]["default"][0].as_str(), Some("desktop"));
    assert_eq!(
        cargo["features"]["mobile"][0].as_str(),
        Some("dioxus/mobile")
    );
    assert!(cargo["workspace"].is_table());
    let config: toml::Value = fs::read_to_string(project.directory.join("Rusto.toml"))
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(
        config["app"]["package_id"].as_str(),
        Some("com.example.demoapp")
    );
    assert!(config["modules"].as_table().unwrap().is_empty());
    for asset in ["icon", "splash"] {
        let path = config["app"][asset].as_str().unwrap();
        let png = fs::read(project.directory.join(path)).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert!(png.len() > 50);
    }
    let source = fs::read_to_string(project.directory.join("src/main.rs")).unwrap();
    assert!(source.contains("dioxus::launch(App)"));
    assert!(source.contains("use_signal") && source.contains("count.set(0)"));
    assert!(!source.contains("{{rusto."));
    assert!(project.directory.join("assets/main.css").is_file());
    assert!(!project.directory.join(".git").exists());
    let ignore = fs::read_to_string(project.directory.join(".gitignore")).unwrap();
    for pattern in [
        "/target/",
        "*.keystore",
        "*.jks",
        ".env",
        "/native/generated/",
    ] {
        assert!(ignore.contains(pattern));
    }
}

#[test]
fn display_names_are_escaped_as_data_not_template_or_rust_source() {
    let parent = tempfile::tempdir().unwrap();
    let mut options = ProjectOptions::new("escape-demo").unwrap();
    options.display_name = "A \"quote\" \\ path 🦀 {{rusto.name}} {count}".into();
    let project = create_project(parent.path(), &options).unwrap();
    let config: toml::Value = fs::read_to_string(project.directory.join("Rusto.toml"))
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(
        config["app"]["display_name"].as_str(),
        Some(options.display_name.as_str())
    );
    let source = fs::read_to_string(project.directory.join("src/main.rs")).unwrap();
    assert!(source.contains(&format!(
        "const APP_NAME: &str = {:?};",
        options.display_name
    )));
}

#[test]
fn invalid_input_creates_nothing() {
    let parent = tempfile::tempdir().unwrap();
    let mut options = ProjectOptions::new("demo").unwrap();
    for display in ["", "   ", "line\nbreak", "tab\tname", "null\0name"] {
        options.display_name = display.into();
        assert!(create_project(parent.path(), &options).is_err());
    }
    options.display_name = "x".repeat(81);
    assert!(create_project(parent.path(), &options).is_err());
    options.display_name = "Valid".into();
    options.package_id = "bad-id".into();
    assert!(create_project(parent.path(), &options).is_err());
    options.package_id = "com.acme.demo".into();
    options.name = "../outside".into();
    assert!(create_project(parent.path(), &options).is_err());
    assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 0);
}

#[test]
fn refuses_empty_existing_directory_and_preserves_user_files() {
    let parent = tempfile::tempdir().unwrap();
    let destination = parent.path().join("demo");
    fs::create_dir(&destination).unwrap();
    let options = ProjectOptions::new("demo").unwrap();
    assert!(matches!(
        create_project(parent.path(), &options),
        Err(ProjectError::Exists(_))
    ));
    fs::write(destination.join("Cargo.toml"), "USER DATA").unwrap();
    assert!(create_project(parent.path(), &options).is_err());
    assert_eq!(
        fs::read_to_string(destination.join("Cargo.toml")).unwrap(),
        "USER DATA"
    );
    assert_eq!(fs::read_dir(destination).unwrap().count(), 1);
}

#[test]
fn refuses_file_destination_and_invalid_parent() {
    let parent = tempfile::tempdir().unwrap();
    let options = ProjectOptions::new("demo").unwrap();
    fs::write(parent.path().join("demo"), "USER DATA").unwrap();
    assert!(matches!(
        create_project(parent.path(), &options),
        Err(ProjectError::Exists(_))
    ));
    assert!(matches!(
        create_project(&parent.path().join("missing"), &options),
        Err(ProjectError::Parent { .. })
    ));
    assert!(matches!(
        create_project(&parent.path().join("demo"), &options),
        Err(ProjectError::Parent { .. })
    ));
}

#[test]
fn parent_with_spaces_and_unicode_is_supported() {
    let root = tempfile::tempdir().unwrap();
    let parent = root.path().join("Apps and projects_日本語");
    fs::create_dir(&parent).unwrap();
    let project = create_project(&parent, &ProjectOptions::new("demo").unwrap()).unwrap();
    assert!(project.directory.is_absolute());
    assert!(project.directory.join("Cargo.toml").is_file());
}

#[cfg(unix)]
#[test]
fn refuses_dangling_destination_symlink() {
    let root = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(root.path().join("missing"), root.path().join("demo")).unwrap();
    assert!(matches!(
        create_project(root.path(), &ProjectOptions::new("demo").unwrap()),
        Err(ProjectError::Exists(_))
    ));
    assert!(!root.path().join("missing").exists());
}
