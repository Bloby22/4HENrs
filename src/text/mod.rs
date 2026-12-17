//! Small text helpers for names, slugs and CLI display.

pub mod slug;
pub mod truncate;

pub use slug::{normalize_whitespace, slugify};
pub use truncate::truncate_chars;
