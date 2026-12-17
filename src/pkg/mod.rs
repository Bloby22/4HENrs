//! Creating, listing and verifying `.pkg` packages.
//!
//! [`PkgBuilder`] packs a homebrew build directory into a deterministic,
//! unsigned development `.pkg`; [`list_package`] and [`verify_package`] read
//! such a package back and check every digest. See [`builder`] for the exact
//! scope — no signing, no encryption, no DRM circumvention.

pub mod builder;
pub mod content_id;
pub mod reader;

pub use builder::{BuildReport, BuiltPackage, PackageSpec, PkgBuilder, EBOOT_PATH, PARAM_SFO_PATH};
pub use content_id::ContentId;
pub use reader::{entry_bytes, list_package, verify_package, EntryInfo, PackageContents};
