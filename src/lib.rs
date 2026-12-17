//! **ps4rs**, a Rust toolkit for PS4 homebrew development and console
//! management.
//!
//! Everything here works on data the user already has: title IDs, firmware
//! version strings, ELF and PKG *headers*, save-backup manifests, trophy
//! lists, config files and logs. There is no exploit code, no payload and
//! no decryption anywhere in this crate.
#![allow(clippy::missing_errors_doc)]

pub mod catalog;
pub mod cli;
pub mod console;
pub mod core;
pub mod diagnostics;
pub mod formats;
pub mod fs;
pub mod inventory;
pub mod media;
pub mod net;
pub mod paths;
pub mod pkg;
pub mod planner;
pub mod report;
pub mod text;
pub mod time;
pub mod util;

pub use core::{Error, Result};

/// Crate version, taken from Cargo.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
