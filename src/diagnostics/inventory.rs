//! Installed-title inventory: sizes and totals for a game library.

use crate::core::title::TitleId;

/// One installed title as reported by the user or a backup manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledTitle {
    /// Validated title ID.
    pub title: TitleId,
    /// Display name, may be empty when unknown.
    pub name: String,
    /// Installed size in bytes.
    pub size_bytes: u64,
}

/// A collection of installed titles.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inventory {
    titles: Vec<InstalledTitle>,
}

impl Inventory {
    /// Build an inventory from collected entries.
    #[must_use]
    pub fn new(titles: Vec<InstalledTitle>) -> Self {
        Self { titles }
    }

    /// All entries, in insertion order.
    #[must_use]
    pub fn titles(&self) -> &[InstalledTitle] {
        &self.titles
    }

    /// Number of installed titles.
    #[must_use]
    pub fn len(&self) -> usize {
        self.titles.len()
    }

    /// True when nothing is installed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.titles.is_empty()
    }

    /// Combined installed size in bytes.
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.titles.iter().map(|t| t.size_bytes).sum()
    }

    /// Largest installed title, if any.
    #[must_use]
    pub fn largest(&self) -> Option<&InstalledTitle> {
        self.titles.iter().max_by_key(|t| t.size_bytes)
    }

    /// Look a title up by ID.
    #[must_use]
    pub fn find(&self, title: &TitleId) -> Option<&InstalledTitle> {
        self.titles.iter().find(|t| &t.title == title)
    }

    /// Titles sorted largest-first (for "what eats my disk" reports).
    #[must_use]
    pub fn by_size_desc(&self) -> Vec<&InstalledTitle> {
        let mut sorted: Vec<&InstalledTitle> = self.titles.iter().collect();
        sorted.sort_by_key(|t| std::cmp::Reverse(t.size_bytes));
        sorted
    }
}
