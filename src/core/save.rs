//! Save-backup manifests: a checksummed file list for a directory tree.
//!
//! Manifest text format (one entry per line, tab separated):
//!
//! ```text
//! # ps4rs-manifest v1
//! <fnv1a64-hex>\t<size>\t<relative/path>
//! ```

use crate::core::checksum::fnv1a64_reader;
use crate::core::error::{Error, Result};
use std::fs::File;
use std::path::{Path, PathBuf};

/// Header line of every manifest file.
pub const MANIFEST_HEADER: &str = "# ps4rs-manifest v1";

/// One file in a backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestEntry {
    /// Path relative to the backup root, using `/` separators.
    pub path: String,
    /// File size in bytes.
    pub size: u64,
    /// FNV-1a 64 checksum of the file contents.
    pub checksum: u64,
}

/// A whole backup manifest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    /// Entries sorted by path.
    pub entries: Vec<ManifestEntry>,
}

impl Manifest {
    /// Scan `root` recursively and checksum every regular file.
    pub fn create(root: &Path) -> Result<Self> {
        let mut files = Vec::new();
        collect_files(root, root, &mut files)?;
        files.sort();
        let mut entries = Vec::with_capacity(files.len());
        for relative in files {
            let full = root.join(&relative);
            let size = std::fs::metadata(&full)?.len();
            let checksum = fnv1a64_reader(File::open(&full)?)?;
            entries.push(ManifestEntry {
                path: relative.to_string_lossy().replace('\\', "/"),
                size,
                checksum,
            });
        }
        Ok(Self { entries })
    }

    /// Total size of all files in the backup.
    #[must_use]
    pub fn total_size(&self) -> u64 {
        self.entries.iter().map(|entry| entry.size).sum()
    }

    /// Serialise to the text manifest format.
    #[must_use]
    pub fn to_text(&self) -> String {
        use std::fmt::Write as _;
        let mut out = String::from(MANIFEST_HEADER);
        out.push('\n');
        for entry in &self.entries {
            let _ = writeln!(out, "{:016x}\t{}\t{}", entry.checksum, entry.size, entry.path);
        }
        out
    }

    /// Parse the text manifest format.
    pub fn from_text(text: &str) -> Result<Self> {
        let mut lines = text.lines();
        match lines.next() {
            Some(MANIFEST_HEADER) => {}
            _ => return Err(Error::InvalidFormat("missing manifest header".into())),
        }
        let mut entries = Vec::new();
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let mut parts = line.splitn(3, '\t');
            let (Some(checksum), Some(size), Some(path)) =
                (parts.next(), parts.next(), parts.next())
            else {
                return Err(Error::InvalidFormat(format!("bad manifest line {line:?}")));
            };
            entries.push(ManifestEntry {
                path: path.to_owned(),
                size: size
                    .parse()
                    .map_err(|_| Error::InvalidFormat(format!("bad size in {line:?}")))?,
                checksum: u64::from_str_radix(checksum, 16)
                    .map_err(|_| Error::InvalidFormat(format!("bad checksum in {line:?}")))?,
            });
        }
        Ok(Self { entries })
    }

    /// Re-scan `root` and return paths that are missing or changed.
    pub fn verify(&self, root: &Path) -> Result<Vec<String>> {
        let current = Self::create(root)?;
        let mut problems = Vec::new();
        for entry in &self.entries {
            match current.entries.iter().find(|e| e.path == entry.path) {
                Some(found) if found == entry => {}
                Some(_) => problems.push(format!("changed: {}", entry.path)),
                None => problems.push(format!("missing: {}", entry.path)),
            }
        }
        Ok(problems)
    }
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out)?;
        } else if path.is_file() {
            if let Ok(relative) = path.strip_prefix(root) {
                out.push(relative.to_path_buf());
            }
        }
    }
    Ok(())
}
