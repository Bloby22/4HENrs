//! Health checks and library inventory summaries.
//!
//! Diagnostics only *describe* data the user collected (installed titles,
//! storage figures); they never modify the console.

pub mod health;
pub mod inventory;

pub use health::{CheckStatus, HealthCheck, HealthSummary};
pub use inventory::{InstalledTitle, Inventory};
