//! Console hardware descriptions: model numbers and storage health.
//!
//! Pure parsing of labels the user can read off their own console; nothing
//! here talks to the hardware.

pub mod model;
pub mod storage;

pub use model::{ConsoleFamily, ConsoleModel};
pub use storage::{StorageKind, StorageReport};
