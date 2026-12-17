//! Plaintext console file formats ps4rs can read.
//!
//! ELF and PKG header inspection lives in [`crate::core`]; this package
//! holds the metadata formats (currently `param.sfo`) used by homebrew
//! packages you built yourself.

pub mod param_sfo;
