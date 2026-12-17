//! A searchable catalog of the user's library: build it from an
//! inventory scan, store it as JSON, then search and summarise it.
//!
//! The catalog only describes files the user already has. Building one
//! reads directory metadata; searching and statistics are in-memory.

pub mod entry;
pub mod search;
pub mod stats;

pub use entry::{display_name, Catalog, CatalogEntry, CATALOG_VERSION};
pub use search::{render_hits, score, search, SearchFilter, SearchHit};
pub use stats::{largest, median, render_stats, stats, CatalogStats, KindTotal};
