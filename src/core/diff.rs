//! Comparing two save-backup manifests: what was added, removed or
//! changed between an older backup and a newer one.
//!
//! The comparison is pure set logic over manifest entries, keyed by
//! relative path. A path present in both manifests counts as changed
//! when its size or checksum differs.

use super::save::{Manifest, ManifestEntry};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// One path whose contents differ between two manifests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedEntry {
    /// Relative path present in both manifests.
    pub path: String,
    /// Entry in the older manifest.
    pub before: ManifestEntry,
    /// Entry in the newer manifest.
    pub after: ManifestEntry,
}

impl ChangedEntry {
    /// Signed size change in bytes (new minus old).
    #[must_use]
    pub fn size_delta(&self) -> i64 {
        let after = i64::try_from(self.after.size).unwrap_or(i64::MAX);
        let before = i64::try_from(self.before.size).unwrap_or(i64::MAX);
        after.saturating_sub(before)
    }
}

/// Difference between an older and a newer manifest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ManifestDiff {
    /// Entries only in the newer manifest, sorted by path.
    pub added: Vec<ManifestEntry>,
    /// Entries only in the older manifest, sorted by path.
    pub removed: Vec<ManifestEntry>,
    /// Entries in both with different size or checksum, by path.
    pub changed: Vec<ChangedEntry>,
    /// Paths identical in both manifests.
    pub unchanged: usize,
}

impl ManifestDiff {
    /// True when both manifests describe exactly the same tree.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }

    /// Net byte change from old to new: added and grown files minus
    /// removed and shrunk ones.
    #[must_use]
    pub fn net_size_delta(&self) -> i64 {
        let added: i64 = self.added.iter().map(|e| i64::try_from(e.size).unwrap_or(i64::MAX)).sum();
        let removed: i64 =
            self.removed.iter().map(|e| i64::try_from(e.size).unwrap_or(i64::MAX)).sum();
        let changed: i64 = self.changed.iter().map(ChangedEntry::size_delta).sum();
        added.saturating_sub(removed).saturating_add(changed)
    }

    /// Human-readable diff, one line per path with a `+`/`-`/`~`
    /// marker, plus a summary line.
    #[must_use]
    pub fn render_text(&self) -> String {
        let mut out = String::new();
        for entry in &self.added {
            let _ = writeln!(out, "+ {} ({} bytes)", entry.path, entry.size);
        }
        for entry in &self.removed {
            let _ = writeln!(out, "- {} ({} bytes)", entry.path, entry.size);
        }
        for change in &self.changed {
            let _ = writeln!(
                out,
                "~ {} ({} -> {} bytes)",
                change.path, change.before.size, change.after.size
            );
        }
        let _ = writeln!(
            out,
            "{} added, {} removed, {} changed, {} unchanged, net {:+} bytes",
            self.added.len(),
            self.removed.len(),
            self.changed.len(),
            self.unchanged,
            self.net_size_delta()
        );
        out
    }
}

/// Diff `before` against `after`.
///
/// Duplicate paths inside one manifest (hand-edited files) keep the
/// last occurrence, matching how a map keyed by path would read them.
#[must_use]
pub fn diff_manifests(before: &Manifest, after: &Manifest) -> ManifestDiff {
    let old: BTreeMap<&str, &ManifestEntry> =
        before.entries.iter().map(|e| (e.path.as_str(), e)).collect();
    let new: BTreeMap<&str, &ManifestEntry> =
        after.entries.iter().map(|e| (e.path.as_str(), e)).collect();

    let mut diff = ManifestDiff::default();
    for (path, entry) in &new {
        match old.get(path) {
            None => diff.added.push((*entry).clone()),
            Some(previous) if previous == entry => diff.unchanged += 1,
            Some(previous) => diff.changed.push(ChangedEntry {
                path: (*path).to_owned(),
                before: (*previous).clone(),
                after: (*entry).clone(),
            }),
        }
    }
    for (path, entry) in &old {
        if !new.contains_key(path) {
            diff.removed.push((*entry).clone());
        }
    }
    // BTreeMap iteration is already path-sorted.
    diff
}
