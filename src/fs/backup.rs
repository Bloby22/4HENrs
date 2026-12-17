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
