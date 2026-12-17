//! Recursive directory walks via the `walkdir` crate.

use crate::core::error::Result;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// All regular files under `root`, sorted by path. Symlinks are not
/// followed, so a backup tree cannot escape through a link.
pub fn collect_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in WalkDir::new(root).follow_links(false).sort_by_file_name() {
        let entry = entry.map_err(|err| {
            crate::core::error::Error::Io(
                err.into_io_error().unwrap_or_else(|| std::io::Error::other("walk failed")),
            )
        })?;
        if entry.file_type().is_file() {
            files.push(entry.into_path());
        }
    }
    files.sort();
    Ok(files)
}

/// Total size in bytes of every regular file under `root`.
pub fn total_size(root: &Path) -> Result<u64> {
    let mut total = 0_u64;
    for file in collect_files(root)? {
        total = total.saturating_add(std::fs::metadata(&file)?.len());
    }
    Ok(total)
}
