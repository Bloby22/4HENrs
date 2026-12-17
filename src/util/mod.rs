//! Small shared helpers: digests, encodings and human-readable sizes.
//!
//! The heavy lifting is delegated to well-known crates (`sha2`, `hex`,
//! `base64`); this module only adapts them to the ps4rs error type.

pub mod digest;
pub mod encoding;
pub mod size;
