//! Screenshot and capture helpers: PNG header inspection and file naming.

pub mod naming;
pub mod png;

pub use png::{inspect_png, PngInfo};
