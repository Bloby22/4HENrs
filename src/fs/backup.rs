//! Save-backup rotation planning: keep the N newest manifests.
//!
//! This module only *plans*. It never deletes anything; the CLI shows
//! the plan and the user removes files themselves.

use crate::core::error::Result;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// One backup manifest found on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupEntry {
    /// Path of the `.ps4manifest` file.
    pub path: PathBuf,
    /// Last modification time.
    pub modified: SystemTime,
    /// Size in bytes.
    pub size: u64,
}

/// Find `*.ps4manifest` files directly inside `dir`, newest first.
pub fn list_backups(dir: &Path) -> Result<Vec<BackupEntry>> {
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "ps4manifest") {
            let metadata = entry.metadata()?;
            entries.push(BackupEntry {
                path,
                modified: metadata.modified()?,
                size: metadata.len(),
            });
        }
    }
    entries.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.path.cmp(&b.path)));
    Ok(entries)
}

/// Which backups would be pruned to keep only the `keep` newest.
/// Input is expected newest-first, as returned by [`list_backups`].
#[must_use]
pub fn rotation_plan(entries: &[BackupEntry], keep: usize) -> Vec<PathBuf> {
    entries.iter().skip(keep).map(|entry| entry.path.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::{list_backups, rotation_plan, BackupEntry};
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
}
