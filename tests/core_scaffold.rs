//! Tests for `ps4rs::core::scaffold`, moved out of `src/`.

use ps4rs::core::scaffold::{project_files, scaffold, validate_name};

#[test]
fn validates_names() {
    assert!(validate_name("my-homebrew_2").is_ok());
    for bad in ["", "MyApp", "2fast", "has space", "a/b"] {
        assert!(validate_name(bad).is_err(), "{bad}");
    }
}

#[test]
fn scaffolds_project() {
    assert_eq!(project_files("demo").len(), 5);
    let dir = std::env::temp_dir().join(format!("ps4rs-scaffold-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let written = scaffold("demo", &dir).unwrap();
    assert_eq!(written.len(), 5);
    assert!(dir.join("src/main.rs").exists());
    // Second run must refuse to overwrite.
    assert!(scaffold("demo", &dir).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
