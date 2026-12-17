//! One catalogued item: a package, executable, save or other file the
//! user already has, described well enough to search and plan around.

use crate::core::error::{Error, Result};
use crate::core::title::TitleId;
use crate::inventory::{extract_title_id, FileKind, Inventory};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Current on-disk catalog format version.
pub const CATALOG_VERSION: u32 = 1;

/// A single entry in a [`Catalog`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogEntry {
    /// Stable identifier: the title ID when known, otherwise a slug of
    /// the file name. Unique within a catalog after [`Catalog::normalise`].
    pub id: String,
    /// Human-readable name, derived from the file name by default.
    pub name: String,
    /// Title ID such as `CUSA12345`, when one could be determined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_id: Option<String>,
    /// File kind label (`package`, `executable`, ...).
    pub kind: String,
    /// Size in bytes.
    pub size: u64,
    /// Path the entry was found at, as recorded at build time.
    pub path: PathBuf,
    /// Free-form lowercase tags used by search.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

impl CatalogEntry {
    /// Build an entry from raw fields, validating the title ID if given.
    pub fn new(
        name: impl Into<String>,
        title_id: Option<&str>,
        kind: FileKind,
        size: u64,
        path: PathBuf,
    ) -> Result<Self> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(Error::InvalidFormat("catalog entry name must not be empty".into()));
        }
        let title = title_id.map(TitleId::parse).transpose()?;
        let id = title.as_ref().map_or_else(
            || crate::text::slug::slugify(&name),
            |t| t.to_string().to_ascii_lowercase(),
        );
        Ok(Self {
            id,
            name,
            title_id: title.map(|t| t.to_string()),
            kind: kind.label().to_owned(),
            size,
            path,
            tags: Vec::new(),
        })
    }

    /// Add a tag, normalised to lowercase and de-duplicated.
    pub fn add_tag(&mut self, tag: &str) {
        let tag = tag.trim().to_ascii_lowercase();
        if !tag.is_empty() && !self.tags.contains(&tag) {
            self.tags.push(tag);
            self.tags.sort();
        }
    }

    /// Whether this entry carries a validated title ID.
    #[must_use]
    pub fn has_title(&self) -> bool {
        self.title_id.is_some()
    }

    /// Whether this entry looks complete enough to plan an install for:
    /// a package with a known title and a non-zero size.
    #[must_use]
    pub fn is_installable(&self) -> bool {
        self.kind == FileKind::Package.label() && self.has_title() && self.size > 0
    }
}

/// A versioned collection of [`CatalogEntry`] values, serialised as JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    /// Format version, see [`CATALOG_VERSION`].
    pub version: u32,
    /// Entries, sorted by id after [`Catalog::normalise`].
    pub entries: Vec<CatalogEntry>,
}

impl Default for Catalog {
    fn default() -> Self {
        Self { version: CATALOG_VERSION, entries: Vec::new() }
    }
}

impl Catalog {
    /// An empty catalog at the current format version.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Build a catalog from a scanned [`Inventory`].
    ///
    /// Names come from file stems with separators turned into spaces;
    /// title IDs come from the inventory scan. Nothing is read from or
    /// written to the files themselves.
    #[must_use]
    pub fn from_inventory(inventory: &Inventory) -> Self {
        let mut catalog = Self::new();
        for item in &inventory.entries {
            let name = display_name(&item.path);
            let mut entry = CatalogEntry {
                id: String::new(),
                name,
                title_id: item.title.as_ref().map(ToString::to_string),
                kind: item.kind.label().to_owned(),
                size: item.size,
                path: item.path.clone(),
                tags: Vec::new(),
            };
            entry.id = entry.title_id.as_ref().map_or_else(
                || crate::text::slug::slugify(&entry.name),
                |t| t.to_ascii_lowercase(),
            );
            if item.kind == FileKind::Package {
                entry.add_tag("package");
            }
            catalog.entries.push(entry);
        }
        catalog.normalise();
        catalog
    }

    /// Sort entries, de-duplicate tags and make ids unique by suffixing
    /// repeats (`cusa12345`, `cusa12345-2`, ...). Idempotent.
    pub fn normalise(&mut self) {
        for entry in &mut self.entries {
            let mut tags: Vec<String> =
                entry.tags.iter().map(|t| t.trim().to_ascii_lowercase()).collect();
            tags.retain(|t| !t.is_empty());
            tags.sort();
            tags.dedup();
            entry.tags = tags;
            if entry.id.trim().is_empty() {
                entry.id = crate::text::slug::slugify(&entry.name);
            }
        }
        self.entries.sort_by(|a, b| {
            a.id.cmp(&b.id).then_with(|| a.path.cmp(&b.path)).then_with(|| a.name.cmp(&b.name))
        });
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for entry in &mut self.entries {
            if seen.insert(entry.id.clone()) {
                continue;
            }
            let base = entry.id.clone();
            let mut n = 2_u32;
            loop {
                let candidate = format!("{base}-{n}");
                if seen.insert(candidate.clone()) {
                    entry.id = candidate;
                    break;
                }
                n += 1;
            }
        }
    }

    /// Merge `other` into `self`, skipping entries whose path is already
    /// present. Returns how many entries were added.
    pub fn merge(&mut self, other: Catalog) -> usize {
        let known: BTreeSet<PathBuf> = self.entries.iter().map(|e| e.path.clone()).collect();
        let mut added = 0;
        for entry in other.entries {
            if !known.contains(&entry.path) {
                self.entries.push(entry);
                added += 1;
            }
        }
        self.normalise();
        added
    }

    /// Look an entry up by id (case-insensitive) or exact title ID.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&CatalogEntry> {
        let key_lower = key.trim().to_ascii_lowercase();
        let key_upper = key.trim().to_ascii_uppercase();
        self.entries
            .iter()
            .find(|e| e.id == key_lower || e.title_id.as_deref() == Some(key_upper.as_str()))
    }

    /// Serialise as pretty JSON with a trailing newline.
    pub fn to_json(&self) -> Result<String> {
        let mut text = serde_json::to_string_pretty(self)
            .map_err(|e| Error::InvalidFormat(format!("catalog serialise: {e}")))?;
        text.push('\n');
        Ok(text)
    }

    /// Parse a catalog from JSON, rejecting unknown format versions.
    pub fn from_json(text: &str) -> Result<Self> {
        let mut catalog: Self = serde_json::from_str(text)
            .map_err(|e| Error::InvalidFormat(format!("catalog parse: {e}")))?;
        if catalog.version != CATALOG_VERSION {
            return Err(Error::InvalidFormat(format!(
                "unsupported catalog version {} (expected {CATALOG_VERSION})",
                catalog.version
            )));
        }
        for entry in &catalog.entries {
            if let Some(title) = &entry.title_id {
                TitleId::parse(title)?;
            }
        }
        catalog.normalise();
        Ok(catalog)
    }

    /// Total size of every entry, saturating instead of overflowing.
    #[must_use]
    pub fn total_size(&self) -> u64 {
        self.entries.iter().fold(0_u64, |acc, e| acc.saturating_add(e.size))
    }
}

/// Turn a file path into a display name: stem, separators as spaces,
/// embedded title ID dropped when other words remain.
#[must_use]
pub fn display_name(path: &Path) -> String {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let title = extract_title_id(path).map(|t| t.to_string());
    let mut words: Vec<String> = stem
        .split(['-', '_', '.', ' '])
        .filter(|w| !w.is_empty())
        .filter(|w| title.as_deref() != Some(w.to_ascii_uppercase().as_str()))
        .map(ToOwned::to_owned)
        .collect();
    if words.is_empty() {
        words.push(stem);
    }
    crate::text::slug::normalize_whitespace(&words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, title: Option<&str>, size: u64) -> CatalogEntry {
        CatalogEntry::new(
            name,
            title,
            FileKind::Package,
            size,
            PathBuf::from(format!("/games/{name}.pkg")),
        )
        .unwrap()
    }

    #[test]
    fn builds_ids_from_title_or_name() {
        assert_eq!(entry("Game", Some("cusa12345"), 10).id, "cusa12345");
        assert_eq!(entry("My Game!", None, 10).id, "my-game");
        assert!(CatalogEntry::new(" ", None, FileKind::Package, 1, PathBuf::new()).is_err());
    }

    #[test]
    fn rejects_bad_title() {
        assert!(
            CatalogEntry::new("Game", Some("nope"), FileKind::Package, 1, PathBuf::new()).is_err()
        );
    }

    #[test]
    fn normalise_makes_ids_unique_and_sorts() {
        let mut catalog = Catalog::new();
        catalog.entries.push(entry("B", Some("CUSA00002"), 2));
        catalog.entries.push(entry("A", Some("CUSA00001"), 1));
        let mut dup = entry("A again", Some("CUSA00001"), 3);
        dup.path = PathBuf::from("/games/other.pkg");
        catalog.entries.push(dup);
        catalog.normalise();
        let ids: Vec<&str> = catalog.entries.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["cusa00001", "cusa00001-2", "cusa00002"]);
        catalog.normalise();
        assert_eq!(catalog.entries[1].id, "cusa00001-2");
    }

    #[test]
    fn json_round_trip_and_version_guard() {
        let mut catalog = Catalog::new();
        let mut e = entry("Game", Some("CUSA12345"), 42);
        e.add_tag("RPG");
        e.add_tag("rpg");
        catalog.entries.push(e);
        let text = catalog.to_json().unwrap();
        let back = Catalog::from_json(&text).unwrap();
        assert_eq!(back.entries.len(), 1);
        assert_eq!(back.entries[0].tags, ["rpg"]);
        assert!(Catalog::from_json("{\"version\":99,\"entries\":[]}").is_err());
        assert!(Catalog::from_json("not json").is_err());
    }

    #[test]
    fn merge_skips_known_paths() {
        let mut a = Catalog::new();
        a.entries.push(entry("Game", Some("CUSA12345"), 1));
        let mut b = Catalog::new();
        b.entries.push(entry("Game", Some("CUSA12345"), 1));
        b.entries.push(entry("Other", Some("CUSA54321"), 2));
        assert_eq!(a.merge(b), 1);
        assert_eq!(a.entries.len(), 2);
        assert_eq!(a.total_size(), 3);
        assert!(a.get("cusa54321").is_some());
        assert!(a.get("CUSA12345").is_some());
        assert!(a.get("missing").is_none());
    }

    #[test]
    fn display_name_cleans_file_names() {
        assert_eq!(
            display_name(Path::new("/x/EP0001-CUSA12345_00-My_Game.pkg")),
            "EP0001 00 My Game"
        );
        assert_eq!(display_name(Path::new("/x/plain.pkg")), "plain");
    }
}
