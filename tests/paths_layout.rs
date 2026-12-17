//! Tests for `ps4rs::paths::layout`, moved out of `src/`.

use ps4rs::core::title::TitleId;
use ps4rs::paths::layout::{backup_dir, kind_dir, BackupKind};
use std::path::PathBuf;

#[test]
fn builds_layout_paths() {
    let title = TitleId::parse("CUSA12345").unwrap();
    assert_eq!(backup_dir(BackupKind::Saves, &title), PathBuf::from("saves").join("CUSA12345"));
    assert_eq!(kind_dir(BackupKind::Media), PathBuf::from("media"));
}
