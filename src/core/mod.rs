//! Core logic: title IDs, firmware versions, ELF/PKG header inspection,
//! checksums, save manifests, trophies, config parsing, log parsing and
//! project scaffolding. Pure logic, no network access.

pub mod checksum;
pub mod config;
pub mod diff;
pub mod elf;
pub mod error;
pub mod firmware;
pub mod log;
pub mod pkg;
pub mod save;
pub mod scaffold;
pub mod title;
pub mod trophy;

pub use error::{Error, Result};
