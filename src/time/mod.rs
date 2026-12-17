//! Duration formatting/parsing and UTC file-name timestamps.
//!
//! Implemented by hand (no date crate) so the toolkit stays dependency
//! light; only UTC is supported, which is what file names want anyway.

pub mod duration;
pub mod stamp;

pub use duration::{format_duration, parse_duration};
pub use stamp::file_stamp;
