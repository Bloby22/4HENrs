//! Aggregate statistics over a [`Catalog`]: totals per kind, size
//! distribution and completeness (how many entries lack a title ID).

use super::entry::Catalog;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Count and bytes for one kind label.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct KindTotal {
    /// Entries of this kind.
    pub entries: usize,
    /// Total bytes of this kind.
    pub bytes: u64,
}

/// Summary statistics for a whole catalog.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CatalogStats {
    /// Total entries.
    pub entries: usize,
    /// Total bytes.
    pub total_bytes: u64,
    /// Entries with a known title ID.
    pub titled: usize,
    /// Entries that look installable (package + title + size).
    pub installable: usize,
    /// Entries with zero size (usually a sign of a bad scan).
    pub empty: usize,
    /// Distinct tags across the catalog.
    pub tags: usize,
    /// Per-kind totals, keyed by kind label.
    pub by_kind: BTreeMap<String, KindTotal>,
    /// Smallest entry size, if any.
    pub smallest: Option<u64>,
    /// Largest entry size, if any.
    pub largest: Option<u64>,
    /// Median entry size, if any.
    pub median: Option<u64>,
    /// Mean entry size, if any.
    pub mean: Option<u64>,
}

impl CatalogStats {
    /// Share of entries carrying a title ID, 0.0..=1.0.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn titled_ratio(&self) -> f64 {
        if self.entries == 0 {
            0.0
        } else {
            self.titled as f64 / self.entries as f64
        }
    }
}

/// Compute statistics for `catalog`.
#[must_use]
pub fn stats(catalog: &Catalog) -> CatalogStats {
    let mut by_kind: BTreeMap<String, KindTotal> = BTreeMap::new();
    let mut sizes: Vec<u64> = Vec::with_capacity(catalog.entries.len());
    let mut tags = std::collections::BTreeSet::new();
    let (mut titled, mut installable, mut empty) = (0, 0, 0);
    for entry in &catalog.entries {
        let total = by_kind.entry(entry.kind.clone()).or_default();
        total.entries += 1;
        total.bytes = total.bytes.saturating_add(entry.size);
        sizes.push(entry.size);
        tags.extend(entry.tags.iter().cloned());
        titled += usize::from(entry.has_title());
        installable += usize::from(entry.is_installable());
        empty += usize::from(entry.size == 0);
    }
    sizes.sort_unstable();
    let total_bytes = catalog.total_size();
    let count = catalog.entries.len();
    CatalogStats {
        entries: count,
        total_bytes,
        titled,
        installable,
        empty,
        tags: tags.len(),
        by_kind,
        smallest: sizes.first().copied(),
        largest: sizes.last().copied(),
        median: median(&sizes),
        mean: (count > 0).then(|| total_bytes / count as u64),
    }
}

/// Median of a sorted slice; averages the middle pair for even lengths.
#[must_use]
pub fn median(sorted: &[u64]) -> Option<u64> {
    match sorted.len() {
        0 => None,
        n if n % 2 == 1 => Some(sorted[n / 2]),
        n => Some(
            sorted[n / 2 - 1] / 2
                + sorted[n / 2] / 2
                + (sorted[n / 2 - 1] % 2 + sorted[n / 2] % 2) / 2,
        ),
    }
}

/// The `limit` largest entries, biggest first (ties broken by name).
#[must_use]
pub fn largest(catalog: &Catalog, limit: usize) -> Vec<&super::entry::CatalogEntry> {
    let mut entries: Vec<_> = catalog.entries.iter().collect();
    entries.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name)));
    entries.truncate(limit);
    entries
}

/// Render statistics as text for the CLI.
#[must_use]
pub fn render_stats(stats: &CatalogStats) -> String {
    let human = crate::util::size::human_bytes;
    let mut out = format!(
        "entries={} total={} titled={} ({:.0}%) installable={} empty={} tags={}\n",
        stats.entries,
        human(stats.total_bytes),
        stats.titled,
        stats.titled_ratio() * 100.0,
        stats.installable,
        stats.empty,
        stats.tags
    );
    for (kind, total) in &stats.by_kind {
        let _ = writeln!(out, "  {kind:<12} {:>5}  {}", total.entries, human(total.bytes));
    }
    if let (Some(small), Some(med), Some(mean), Some(big)) =
        (stats.smallest, stats.median, stats.mean, stats.largest)
    {
        let _ = writeln!(
            out,
            "size smallest={} median={} mean={} largest={}",
            human(small),
            human(med),
            human(mean),
            human(big)
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::entry::CatalogEntry;
    use crate::inventory::FileKind;
    use std::path::PathBuf;

    fn catalog() -> Catalog {
        let mut catalog = Catalog::new();
        for (name, title, kind, size) in [
            ("A", Some("CUSA00001"), FileKind::Package, 100),
            ("B", Some("CUSA00002"), FileKind::Package, 300),
            ("C", None, FileKind::Data, 0),
            ("D", None, FileKind::Executable, 200),
        ] {
            catalog.entries.push(
                CatalogEntry::new(name, title, kind, size, PathBuf::from(format!("/{name}")))
                    .unwrap(),
            );
        }
        catalog.normalise();
        catalog
    }

    #[test]
    fn aggregates_everything() {
        let s = stats(&catalog());
        assert_eq!(s.entries, 4);
        assert_eq!(s.total_bytes, 600);
        assert_eq!(s.titled, 2);
        assert_eq!(s.installable, 2);
        assert_eq!(s.empty, 1);
        assert_eq!(s.by_kind["package"].entries, 2);
        assert_eq!(s.median, Some(150));
        assert_eq!(s.mean, Some(150));
        assert!((s.titled_ratio() - 0.5).abs() < f64::EPSILON);
        assert!(render_stats(&s).contains("entries=4"));
    }

    #[test]
    fn empty_catalog_is_safe() {
        let s = stats(&Catalog::new());
        assert_eq!(s.entries, 0);
        assert_eq!(s.median, None);
        assert_eq!(s.titled_ratio(), 0.0);
    }

    #[test]
    fn median_and_largest() {
        assert_eq!(median(&[]), None);
        assert_eq!(median(&[5]), Some(5));
        assert_eq!(median(&[1, 2]), Some(1));
        let catalog = catalog();
        let names: Vec<&str> = largest(&catalog, 2).iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["B", "D"]);
    }
}
