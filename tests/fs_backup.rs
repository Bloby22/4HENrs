//! Tests for `ps4rs::fs::backup`, moved out of `src/`.

use ps4rs::fs::backup::{list_backups, rotation_plan, BackupEntry};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

fn entry(name: &str, age_secs: u64) -> BackupEntry {
    BackupEntry {
        path: PathBuf::from(name),
        modified: SystemTime::now() - Duration::from_secs(age_secs),
        size: 1,
    }
}

#[test]
fn keeps_newest_and_plans_the_rest() {
    let entries = vec![
        entry("new.ps4manifest", 0),
        entry("mid.ps4manifest", 60),
        entry("old.ps4manifest", 120),
    ];
    assert_eq!(rotation_plan(&entries, 2), vec![PathBuf::from("old.ps4manifest")]);
    assert_eq!(rotation_plan(&entries, 3).len(), 0);
    assert_eq!(rotation_plan(&entries, 0).len(), 3);
}

#[test]
fn lists_only_manifests() {
    let dir = std::env::temp_dir().join(format!("ps4rs-backup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.ps4manifest"), b"x").unwrap();
    std::fs::write(dir.join("notes.txt"), b"x").unwrap();
    let found = list_backups(&dir).unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].path.ends_with("a.ps4manifest"));
    let _ = std::fs::remove_dir_all(&dir);
}
