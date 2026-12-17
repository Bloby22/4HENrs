//! Validation that keeps user-supplied names inside the backup folder.

use crate::core::error::{Error, Result};
use std::path::{Component, Path, PathBuf};

/// Validate a relative path: no absolute roots, no `..`, no empty parts.
///
/// Returns the normalised path on success.
pub fn validate_relative(raw: &str) -> Result<PathBuf> {
    if raw.trim().is_empty() {
        return Err(Error::InvalidFormat("path must not be empty".to_owned()));
    }
    let path = Path::new(raw);
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => out.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(Error::InvalidFormat(format!(
                    "path {raw:?} escapes the backup folder"
                )));
            }
        }
    }
    if out.as_os_str().is_empty() {
        return Err(Error::InvalidFormat("path must not be empty".to_owned()));
    }
    Ok(out)
}

/// Turn arbitrary text into a single safe file name component.
///
/// Path separators and other filesystem-hostile characters become `-`,
/// leading dots are stripped, and an empty result becomes `unnamed`.
#[must_use]
pub fn safe_file_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '-' })
        .collect();
    let trimmed = cleaned.trim_matches(|c| c == '.' || c == '-');
    if trimmed.is_empty() {
        "unnamed".to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::{safe_file_name, validate_relative};
    use std::path::PathBuf;

    #[test]
    fn accepts_plain_relative_paths() {
        assert_eq!(
            validate_relative("saves/CUSA12345").unwrap(),
            PathBuf::from("saves").join("CUSA12345")
        );
        assert_eq!(validate_relative("./config").unwrap(), PathBuf::from("config"));
    }

    #[test]
    fn rejects_traversal_and_absolute_paths() {
        for bad in ["", "../secret", "saves/../../etc", "/etc/passwd"] {
            assert!(validate_relative(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn cleans_file_names() {
        assert_eq!(safe_file_name("my save: slot/1"), "my-save--slot-1");
        assert_eq!(safe_file_name("..."), "unnamed");
        assert_eq!(safe_file_name("backup-2026.tar"), "backup-2026.tar");
    }
}
