//! Library inventory: scan a folder of console files the user already
//! has, classify them, total their sizes and find exact duplicates.
//!
//! This only reads directory entries, file sizes and (for duplicate
//! detection) file contents for hashing. It never modifies, moves or
//! deletes anything, and it does not parse package bodies.

pub mod report;
pub mod scan;

pub use report::{render_duplicates, render_json, render_text};
pub use scan::{
    classify, duplicates, extract_title_id, scan, DuplicateGroup, FileKind, Inventory,
    InventoryEntry, KindStats,
};
