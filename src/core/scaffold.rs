//! Generating a starter homebrew project layout.

use crate::core::error::{Error, Result};
use std::path::{Path, PathBuf};

/// Validate a project name: lowercase letters, digits, `-` and `_`.
pub fn validate_name(name: &str) -> Result<()> {
    let valid = !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && name.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
    if valid {
        Ok(())
    } else {
        Err(Error::InvalidFormat(format!(
            "project name {name:?} must be lowercase letters, digits, '-' or '_'"
        )))
    }
}

/// Files a new project consists of, as `(relative path, contents)`.
#[must_use]
pub fn project_files(name: &str) -> Vec<(PathBuf, String)> {
    vec![
        (
            PathBuf::from("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nps4rs = \"0.1\"\n"
            ),
        ),
        (
            PathBuf::from("src/main.rs"),
            format!(
                "//! {name} — a ps4rs homebrew project.\n\nfn main() {{\n    println!(\"{name} starting\");\n}}\n"
            ),
        ),
        (
            PathBuf::from("ps4rs.toml"),
            "# ps4rs config\nhost = \"192.168.1.100\"\nport = 8080\nprofile = \"default\"\n"
                .into(),
        ),
        (
            PathBuf::from("README.md"),
            format!("# {name}\n\nA PS4 homebrew project scaffolded with ps4rs.\n"),
        ),
        (PathBuf::from(".gitignore"), "/target\n*.ps4manifest\n".into()),
    ]
}

/// Write a new project into `dir` (created if needed).
/// Returns the paths written. Refuses to overwrite existing files.
pub fn scaffold(name: &str, dir: &Path) -> Result<Vec<PathBuf>> {
    validate_name(name)?;
    let mut written = Vec::new();
    for (relative, contents) in project_files(name) {
        let path = dir.join(&relative);
        if path.exists() {
            return Err(Error::InvalidFormat(format!("refusing to overwrite {}", path.display())));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, contents)?;
        written.push(path);
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::{project_files, scaffold, validate_name};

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
}
