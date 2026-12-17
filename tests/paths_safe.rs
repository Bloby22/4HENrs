//! Tests for `ps4rs::paths::safe`, moved out of `src/`.

use ps4rs::paths::safe::{safe_file_name, validate_relative};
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
