//! Filesystem helpers: recursive walks and save-backup rotation planning.
//!
//! Rotation is *planning only* here — nothing in this package deletes a
//! backup. The CLI prints what would be pruned so the user decides.

pub mod backup;
pub mod walk;
