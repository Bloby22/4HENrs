//! Backup/export directory layout and safe relative-path validation.
//!
//! Everything here produces *relative* paths inside a folder the user
//! chose; traversal outside that folder is rejected, never followed.

pub mod layout;
pub mod safe;

pub use layout::{backup_dir, BackupKind};
pub use safe::{safe_file_name, validate_relative};
