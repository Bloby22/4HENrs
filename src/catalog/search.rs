//! Ranked search over a [`Catalog`]: exact title IDs first, then name
//! prefixes, substrings and tags. Purely in-memory; no index files.

use super::entry::{Catalog, CatalogEntry};
use std::fmt::Write as _;

/// Filters applied before ranking.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchFilter {
    /// Only entries of this kind label (e.g. `package`).
    pub kind: Option<String>,
    /// Only entries carrying this tag.
    pub tag: Option<String>,
    /// Only entries with a known title ID.
    pub titled_only: bool,
    /// Only installable entries (package + title + non-zero size).
    pub installable_only: bool,
    /// Minimum size in bytes.
    pub min_size: Option<u64>,
    /// Maximum size in bytes.
    pub max_size: Option<u64>,
}

impl SearchFilter {
    /// Whether `entry` passes every set filter.
    #[must_use]
    pub fn accepts(&self, entry: &CatalogEntry) -> bool {
        if let Some(kind) = &self.kind {
            if !entry.kind.eq_ignore_ascii_case(kind) {
                return false;
            }
        }
        if let Some(tag) = &self.tag {
            if !entry.tags.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
                return false;
            }
        }
        if self.titled_only && !entry.has_title() {
            return false;
        }
        if self.installable_only && !entry.is_installable() {
            return false;
        }
        if self.min_size.is_some_and(|min| entry.size < min) {
            return false;
        }
        if self.max_size.is_some_and(|max| entry.size > max) {
            return false;
        }
        true
    }
}

/// One search hit with its relevance score (higher is better).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit<'a> {
    /// The matching entry.
    pub entry: &'a CatalogEntry,
    /// Relevance score; see [`score`].
    pub score: u32,
}

/// Score `entry` against a normalised (lowercase, trimmed) query.
///
/// Exact title/id matches dominate, then name prefix, word prefix,
/// substring, tag and path matches. Zero means no match. An empty
/// query matches everything with a neutral score of 1, which makes
/// filter-only listings work through the same path.
#[must_use]
pub fn score(entry: &CatalogEntry, query: &str) -> u32 {
    let query = query.trim().to_ascii_lowercase();
    if query.is_empty() {
        return 1;
    }
    let name = entry.name.to_ascii_lowercase();
    let mut best = 0_u32;
    if entry.id == query
        || entry.title_id.as_deref().is_some_and(|t| t.eq_ignore_ascii_case(&query))
    {
        best = best.max(100);
    }
    if name == query {
        best = best.max(90);
    } else if name.starts_with(&query) {
        best = best.max(70);
    } else if name.split_whitespace().any(|w| w.starts_with(&query)) {
        best = best.max(55);
    } else if name.contains(&query) {
        best = best.max(40);
    }
    if entry.tags.iter().any(|t| t == &query) {
        best = best.max(35);
    } else if entry.tags.iter().any(|t| t.contains(&query)) {
        best = best.max(20);
    }
    if best == 0 && entry.path.to_string_lossy().to_ascii_lowercase().contains(&query) {
        best = 10;
    }
    // Multi-word queries: every word must appear somewhere in the name.
    if best == 0 && query.contains(char::is_whitespace) {
        let words: Vec<&str> = query.split_whitespace().collect();
        if words.iter().all(|w| name.contains(w)) {
            best = 30;
        }
    }
    best
}

/// Search `catalog`, returning hits ranked by score, then name, then id.
/// `limit` of 0 means no limit.
#[must_use]
pub fn search<'a>(
    catalog: &'a Catalog,
    query: &str,
    filter: &SearchFilter,
    limit: usize,
) -> Vec<SearchHit<'a>> {
    let mut hits: Vec<SearchHit<'a>> = catalog
        .entries
        .iter()
        .filter(|e| filter.accepts(e))
        .map(|entry| SearchHit { entry, score: score(entry, query) })
        .filter(|hit| hit.score > 0)
        .collect();
    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.entry.name.cmp(&b.entry.name))
            .then_with(|| a.entry.id.cmp(&b.entry.id))
    });
    if limit > 0 {
        hits.truncate(limit);
    }
    hits
}

/// Render hits as aligned text lines for the CLI.
#[must_use]
pub fn render_hits(hits: &[SearchHit<'_>]) -> String {
    if hits.is_empty() {
        return "no matches\n".to_owned();
    }
    let mut out = String::new();
    for hit in hits {
        let entry = hit.entry;
        let _ = writeln!(
            out,
            "{:>3}  {:<12} {:<10} {:>10}  {}",
            hit.score,
            entry.title_id.as_deref().unwrap_or("-"),
            entry.kind,
            crate::util::size::human_bytes(entry.size),
            entry.name
        );
    }
    let _ = writeln!(out, "{} match(es)", hits.len());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inventory::FileKind;
    use std::path::PathBuf;

    fn catalog() -> Catalog {
        let mut catalog = Catalog::new();
        for (name, title, size) in [
            ("Space Shooter", Some("CUSA00001"), 100),
            ("Space Builder", Some("CUSA00002"), 200),
            ("Deep Space", None, 50),
            ("Racing", Some("CUSA00003"), 300),
        ] {
            let mut e = CatalogEntry::new(
                name,
                title,
                FileKind::Package,
                size,
                PathBuf::from(format!("/g/{name}.pkg")),
            )
            .unwrap();
            if name.contains("Space") {
                e.add_tag("sci-fi");
            }
            catalog.entries.push(e);
        }
        catalog.normalise();
        catalog
    }

    #[test]
    fn exact_title_beats_name_matches() {
        let catalog = catalog();
        let hits = search(&catalog, "CUSA00002", &SearchFilter::default(), 0);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].score, 100);
    }

    #[test]
    fn prefix_beats_substring_and_limit_applies() {
        let catalog = catalog();
        let hits = search(&catalog, "space", &SearchFilter::default(), 2);
        assert_eq!(hits.len(), 2);
        assert!(hits[0].score >= hits[1].score);
        assert_eq!(hits[0].entry.name, "Space Builder");
    }

    #[test]
    fn filters_and_tags() {
        let catalog = catalog();
        let filter =
            SearchFilter { tag: Some("sci-fi".into()), titled_only: true, ..Default::default() };
        let hits = search(&catalog, "", &filter, 0);
        assert_eq!(hits.len(), 2);
        let big = SearchFilter { min_size: Some(250), ..Default::default() };
        assert_eq!(search(&catalog, "", &big, 0).len(), 1);
    }

    #[test]
    fn multi_word_and_no_match() {
        let catalog = catalog();
        assert_eq!(search(&catalog, "shooter space", &SearchFilter::default(), 0).len(), 1);
        assert_eq!(search(&catalog, "zzz", &SearchFilter::default(), 0).len(), 0);
        assert_eq!(render_hits(&[]), "no matches\n");
    }
}
