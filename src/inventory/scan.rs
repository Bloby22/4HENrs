//! Scanning and classifying a folder of PS4-related files.

use crate::core::error::Result;
use crate::core::title::TitleId;
use crate::fs::walk::collect_files;
use crate::util::digest::sha256_hex_reader;
use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};

/// What a file in the library looks like, judged by its extension only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FileKind {
    /// `.pkg` package file (header inspection lives in `core::pkg`).
    Package,
    /// `.elf` / `.self` executable.
    Executable,
    /// `param.sfo` metadata file.
    ParamSfo,
    /// `.ps4manifest` save-backup manifest written by this tool.
    Manifest,
    /// `.bin` / `.dat` opaque data blob (saves, dumps the user made).
    Data,
    /// Anything else.
    Other,
}

impl FileKind {
    /// Stable lowercase label used in text and JSON reports.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Package => "package",
            Self::Executable => "executable",
            Self::ParamSfo => "param-sfo",
            Self::Manifest => "manifest",
            Self::Data => "data",
            Self::Other => "other",
        }
    }

    /// Every kind, in report order.
    pub const ALL: [Self; 6] =
        [Self::Package, Self::Executable, Self::ParamSfo, Self::Manifest, Self::Data, Self::Other];
}

/// Classify `path` by file name / extension, case-insensitively.
#[must_use]
pub fn classify(path: &Path) -> FileKind {
    let name =
        path.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if name == "param.sfo" {
        return FileKind::ParamSfo;
    }
    match path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).as_deref() {
        Some("pkg") => FileKind::Package,
        Some("elf" | "self" | "prx" | "sprx") => FileKind::Executable,
        Some("sfo") => FileKind::ParamSfo,
        Some("ps4manifest") => FileKind::Manifest,
        Some("bin" | "dat" | "sav") => FileKind::Data,
        _ => FileKind::Other,
    }
}

/// Find the first title ID embedded in a file name, e.g.
/// `EP0001-CUSA12345_00-GAME.pkg` yields `CUSA12345`.
///
/// The name is scanned for a window of four ASCII letters followed by
/// five ASCII digits that validates as a [`TitleId`] and is not part of
/// a longer alphanumeric run on the left.
#[must_use]
pub fn extract_title_id(path: &Path) -> Option<TitleId> {
    let name = path.file_name()?.to_string_lossy().to_ascii_uppercase();
    let bytes = name.as_bytes();
    if bytes.len() < 9 {
        return None;
    }
    for start in 0..=bytes.len() - 9 {
        let window = &bytes[start..start + 9];
        let shape_ok = window[..4].iter().all(u8::is_ascii_uppercase)
            && window[4..].iter().all(u8::is_ascii_digit);
        if !shape_ok {
            continue;
        }
        // Reject matches glued to a preceding letter, so a longer word
        // that merely ends in a title-shaped tail does not count.
        if start > 0 && bytes[start - 1].is_ascii_alphabetic() {
            continue;
        }
        if let Ok(id) = TitleId::parse(std::str::from_utf8(window).unwrap_or_default()) {
            return Some(id);
        }
    }
    None
}

/// One scanned file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryEntry {
    /// Path as found under the scanned root.
    pub path: PathBuf,
    /// Classification by extension.
    pub kind: FileKind,
    /// Size in bytes.
    pub size: u64,
    /// Title ID found in the file name, if any.
    pub title: Option<TitleId>,
}

/// Aggregated count and size for one [`FileKind`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KindStats {
    /// Number of files of this kind.
    pub files: usize,
    /// Total bytes of this kind.
    pub bytes: u64,
}

/// A scanned library folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inventory {
    /// Root that was scanned.
    pub root: PathBuf,
    /// Every regular file found, sorted by path.
    pub entries: Vec<InventoryEntry>,
}

/// Scan `root` recursively and classify every regular file in it.
///
/// Symlinks are not followed (see `fs::walk::collect_files`), so the
/// scan cannot escape the folder the user pointed at.
pub fn scan(root: &Path) -> Result<Inventory> {
    let mut entries = Vec::new();
    for path in collect_files(root)? {
        let size = std::fs::metadata(&path)?.len();
        entries.push(InventoryEntry {
            kind: classify(&path),
            title: extract_title_id(&path),
            path,
            size,
        });
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Inventory { root: root.to_path_buf(), entries })
}

impl Inventory {
    /// Number of files scanned.
    #[must_use]
    pub fn file_count(&self) -> usize {
        self.entries.len()
    }

    /// Total bytes of every scanned file.
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.entries.iter().map(|e| e.size).sum()
    }

    /// Per-kind totals, only for kinds that occur, in report order.
    #[must_use]
    pub fn by_kind(&self) -> Vec<(FileKind, KindStats)> {
        let mut map: BTreeMap<FileKind, KindStats> = BTreeMap::new();
        for entry in &self.entries {
            let stats = map.entry(entry.kind).or_default();
            stats.files += 1;
            stats.bytes = stats.bytes.saturating_add(entry.size);
        }
        FileKind::ALL
            .into_iter()
            .filter_map(|kind| map.remove(&kind).map(|stats| (kind, stats)))
            .collect()
    }

    /// Bytes grouped by title ID found in file names, largest first.
    /// Files without a title ID are not included.
    #[must_use]
    pub fn bytes_by_title(&self) -> Vec<(TitleId, u64)> {
        let mut map: BTreeMap<TitleId, u64> = BTreeMap::new();
        for entry in &self.entries {
            if let Some(title) = &entry.title {
                let total = map.entry(title.clone()).or_default();
                *total = total.saturating_add(entry.size);
            }
        }
        let mut rows: Vec<(TitleId, u64)> = map.into_iter().collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        rows
    }

    /// The `limit` largest files, largest first; ties break by path so
    /// the output is deterministic.
    #[must_use]
    pub fn largest(&self, limit: usize) -> Vec<&InventoryEntry> {
        let mut rows: Vec<&InventoryEntry> = self.entries.iter().collect();
        rows.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path)));
        rows.truncate(limit);
        rows
    }

    /// Entries of one kind, in path order.
    #[must_use]
    pub fn of_kind(&self, kind: FileKind) -> Vec<&InventoryEntry> {
        self.entries.iter().filter(|e| e.kind == kind).collect()
    }

    /// Share of total bytes held by `kind`, as a percentage `0.0..=100.0`.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn kind_share_percent(&self, kind: FileKind) -> f64 {
        let total = self.total_bytes();
        if total == 0 {
            return 0.0;
        }
        let bytes: u64 = self.entries.iter().filter(|e| e.kind == kind).map(|e| e.size).sum();
        bytes as f64 * 100.0 / total as f64
    }
}

/// A set of files with identical size and SHA-256 contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateGroup {
    /// SHA-256 hex shared by every file in the group.
    pub sha256: String,
    /// Size of each file in bytes.
    pub size: u64,
    /// Paths of the identical files, sorted.
    pub paths: Vec<PathBuf>,
}

impl DuplicateGroup {
    /// Bytes that would be freed by keeping a single copy.
    #[must_use]
    pub fn reclaimable_bytes(&self) -> u64 {
        let extra = u64::try_from(self.paths.len().saturating_sub(1)).unwrap_or(u64::MAX);
        self.size.saturating_mul(extra)
    }
}

/// Find exact duplicate files in `inventory`.
///
/// Files are first bucketed by size; only same-size files are hashed,
/// so a library of large unique packages is not read end to end.
/// Empty files are ignored: every empty file is trivially identical
/// and reporting them would only add noise. Nothing is deleted; the
/// caller decides what to do with the report.
pub fn duplicates(inventory: &Inventory) -> Result<Vec<DuplicateGroup>> {
    let mut by_size: BTreeMap<u64, Vec<&InventoryEntry>> = BTreeMap::new();
    for entry in &inventory.entries {
        if entry.size > 0 {
            by_size.entry(entry.size).or_default().push(entry);
        }
    }
    let mut by_hash: BTreeMap<(u64, String), Vec<PathBuf>> = BTreeMap::new();
    for (size, group) in by_size {
        if group.len() < 2 {
            continue;
        }
        for entry in group {
            let hash = sha256_hex_reader(File::open(&entry.path)?)?;
            by_hash.entry((size, hash)).or_default().push(entry.path.clone());
        }
    }
    let mut groups: Vec<DuplicateGroup> = by_hash
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .map(|((size, sha256), mut paths)| {
            paths.sort();
            DuplicateGroup { sha256, size, paths }
        })
        .collect();
    // Most reclaimable space first, then hash for determinism.
    groups.sort_by(|a, b| {
        b.reclaimable_bytes().cmp(&a.reclaimable_bytes()).then_with(|| a.sha256.cmp(&b.sha256))
    });
    Ok(groups)
}

#[cfg(test)]
mod tests {
    use super::{classify, duplicates, extract_title_id, scan, FileKind};
    use std::fs;
    use std::path::{Path, PathBuf};

    fn temp_root(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("ps4rs-inv-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn classifies_by_extension() {
        assert_eq!(classify(Path::new("game.PKG")), FileKind::Package);
        assert_eq!(classify(Path::new("eboot.elf")), FileKind::Executable);
        assert_eq!(classify(Path::new("sce_sys/param.sfo")), FileKind::ParamSfo);
        assert_eq!(classify(Path::new("save.ps4manifest")), FileKind::Manifest);
        assert_eq!(classify(Path::new("slot1.bin")), FileKind::Data);
        assert_eq!(classify(Path::new("notes.txt")), FileKind::Other);
        assert_eq!(FileKind::Package.label(), "package");
    }

    #[test]
    fn extracts_title_ids_from_names() {
        let id = extract_title_id(Path::new("EP0001-CUSA12345_00-GAME.pkg")).unwrap();
        assert_eq!(id.to_string(), "CUSA12345");
        assert_eq!(extract_title_id(Path::new("cusa00001.pkg")).unwrap().to_string(), "CUSA00001");
        assert!(extract_title_id(Path::new("readme.txt")).is_none());
        assert!(extract_title_id(Path::new("XCUSA12345.pkg")).is_none());
    }

    #[test]
    fn scans_totals_and_titles() {
        let root = temp_root("scan");
        fs::create_dir_all(root.join("sce_sys")).unwrap();
        fs::write(root.join("CUSA12345.pkg"), vec![0_u8; 100]).unwrap();
        fs::write(root.join("CUSA12345-update.pkg"), vec![0_u8; 50]).unwrap();
        fs::write(root.join("sce_sys/param.sfo"), vec![0_u8; 10]).unwrap();
        fs::write(root.join("notes.txt"), b"hi").unwrap();

        let inventory = scan(&root).unwrap();
        assert_eq!(inventory.file_count(), 4);
        assert_eq!(inventory.total_bytes(), 162);
        let kinds = inventory.by_kind();
        assert_eq!(kinds[0].0, FileKind::Package);
        assert_eq!(kinds[0].1.files, 2);
        assert_eq!(kinds[0].1.bytes, 150);
        assert_eq!(inventory.bytes_by_title()[0].1, 150);
        assert_eq!(inventory.largest(1)[0].size, 100);
        assert_eq!(inventory.of_kind(FileKind::ParamSfo).len(), 1);
        assert!(inventory.kind_share_percent(FileKind::Package) > 92.0);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn finds_exact_duplicates_only() {
        let root = temp_root("dup");
        fs::write(root.join("a.bin"), b"same contents").unwrap();
        fs::write(root.join("b.bin"), b"same contents").unwrap();
        fs::write(root.join("c.bin"), b"same size!!!").unwrap();
        fs::write(root.join("empty1"), b"").unwrap();
        fs::write(root.join("empty2"), b"").unwrap();

        let inventory = scan(&root).unwrap();
        let groups = duplicates(&inventory).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].paths.len(), 2);
        assert_eq!(groups[0].size, 13);
        assert_eq!(groups[0].reclaimable_bytes(), 13);
        assert_eq!(groups[0].sha256.len(), 64);
        let _ = fs::remove_dir_all(&root);
    }
}
