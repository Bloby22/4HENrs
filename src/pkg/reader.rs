//! Reading and verifying packages produced by [`super::builder`].
//!
//! The reader is deliberately strict: entry names must be safe relative
//! paths, offsets must stay inside the file, entries must not overlap, every
//! stored SHA-256 must match the bytes on disk and the trailer digest must
//! cover everything before it. A package that passes [`verify_package`] is
//! byte-for-byte the package the builder wrote.

use crate::core::error::{Error, Result};
use crate::core::pkg::PkgHeader;
use sha2::{Digest, Sha256};

/// Size of the fixed header block at the start of a built package.
pub const HEADER_BLOCK_LEN: usize = 0x100;
/// Size of one fixed-width entry-table record.
pub const ENTRY_RECORD_LEN: usize = 64;
/// Alignment applied to the name table and to every file body.
pub const ALIGNMENT: usize = 16;
/// Trailer magic marking the end of a 4HEN-RS package.
pub const TRAILER_MAGIC: &[u8; 16] = b"4HENRS-PKG-END\0\0";
/// Trailer size: 16 bytes of magic plus a 32-byte SHA-256 digest.
pub const TRAILER_LEN: usize = 48;
/// `pkg_type` value written for unsigned development packages.
pub const PKG_TYPE_UNSIGNED_DEV: u32 = 0x0000_1000;

/// One file stored inside a package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryInfo {
    /// Safe relative path using `/` separators, e.g. `sce_sys/param.sfo`.
    pub path: String,
    /// Absolute offset of the file body inside the package.
    pub offset: u64,
    /// Size of the file body in bytes.
    pub size: u64,
    /// SHA-256 of the file body, lowercase hex.
    pub sha256: String,
}

/// A parsed package: header plus its entry table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageContents {
    /// Plaintext PKG header (same fields `inspect-pkg` reports).
    pub header: PkgHeader,
    /// Entries in stored (path-sorted) order.
    pub entries: Vec<EntryInfo>,
}

impl PackageContents {
    /// Total size of all file bodies, excluding tables and padding.
    #[must_use]
    pub fn payload_size(&self) -> u64 {
        self.entries.iter().map(|entry| entry.size).sum()
    }

    /// Look up one entry by its package path.
    #[must_use]
    pub fn entry(&self, path: &str) -> Option<&EntryInfo> {
        self.entries.iter().find(|entry| entry.path == path)
    }
}

fn u32_at(data: &[u8], offset: usize) -> Result<u32> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or(Error::Truncated { needed: offset + 4, got: data.len() })?;
    Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn u64_at(data: &[u8], offset: usize) -> Result<u64> {
    let bytes = data
        .get(offset..offset + 8)
        .ok_or(Error::Truncated { needed: offset + 8, got: data.len() })?;
    Ok(u64::from_be_bytes(bytes.try_into().unwrap_or([0; 8])))
}

fn usize_from(value: u64, what: &str) -> Result<usize> {
    usize::try_from(value)
        .map_err(|_| Error::InvalidFormat(format!("{what} does not fit in usize")))
}

/// Validate a package-relative path and return it normalised.
///
/// Backslashes become `/`, a leading `./` is stripped, and absolute paths,
/// `..` components, empty components and NUL bytes are rejected so a package
/// can never point outside the directory it is unpacked into.
pub fn normalise_path(raw: &str) -> Result<String> {
    let replaced = raw.replace('\\', "/");
    let trimmed = replaced.strip_prefix("./").unwrap_or(&replaced);
    if trimmed.is_empty() || trimmed.starts_with('/') || trimmed.contains('\0') {
        return Err(Error::InvalidFormat(format!("unsafe package path {raw:?}")));
    }
    for component in trimmed.split('/') {
        if component.is_empty() || component == "." || component == ".." {
            return Err(Error::InvalidFormat(format!("unsafe package path {raw:?}")));
        }
    }
    if trimmed.len() > 255 {
        return Err(Error::InvalidFormat(format!("package path too long: {raw:?}")));
    }
    Ok(trimmed.to_owned())
}

/// Parse the header and entry table without hashing file bodies.
pub fn list_package(data: &[u8]) -> Result<PackageContents> {
    let header = PkgHeader::parse(data)?;
    if data.len() < HEADER_BLOCK_LEN + TRAILER_LEN {
        return Err(Error::Truncated { needed: HEADER_BLOCK_LEN + TRAILER_LEN, got: data.len() });
    }
    let entry_table = usize_from(u64::from(header.entry_table_offset), "entry table offset")?;
    let name_table = usize_from(u64::from(u32_at(data, 0x14)?), "name table offset")?;
    let name_table_len = usize_from(u64::from(u32_at(data, 0x1c)?), "name table size")?;
    let count = usize_from(u64::from(header.entry_count), "entry count")?;
    if count == 0 {
        return Err(Error::InvalidFormat("package contains no entries".into()));
    }
    if header.file_count != header.entry_count {
        return Err(Error::InvalidFormat(format!(
            "file count {} does not match entry count {}",
            header.file_count, header.entry_count
        )));
    }
    let table_end = entry_table
        .checked_add(count.saturating_mul(ENTRY_RECORD_LEN))
        .ok_or_else(|| Error::InvalidFormat("entry table size overflow".into()))?;
    if data.len() < table_end || data.len() < name_table + name_table_len {
        return Err(Error::Truncated {
            needed: table_end.max(name_table + name_table_len),
            got: data.len(),
        });
    }

    let mut entries = Vec::with_capacity(count);
    let mut previous_end = 0_u64;
    for index in 0..count {
        let at = entry_table + index * ENTRY_RECORD_LEN;
        let name_offset = usize_from(u64::from(u32_at(data, at)?), "name offset")?;
        let name_len = usize_from(u64::from(u32_at(data, at + 4)?), "name length")?;
        let offset = u64_at(data, at + 16)?;
        let size = u64_at(data, at + 24)?;
        let digest = &data[at + 32..at + 64];
        let name_start = name_table
            .checked_add(name_offset)
            .ok_or_else(|| Error::InvalidFormat("name offset overflow".into()))?;
        let name_bytes = data
            .get(name_start..name_start + name_len)
            .filter(|_| name_offset + name_len <= name_table_len)
            .ok_or(Error::Truncated { needed: name_start + name_len, got: data.len() })?;
        let path = normalise_path(
            std::str::from_utf8(name_bytes)
                .map_err(|_| Error::InvalidFormat("entry name is not UTF-8".into()))?,
        )?;
        let end = offset
            .checked_add(size)
            .ok_or_else(|| Error::InvalidFormat(format!("entry {path} size overflow")))?;
        if end > usize_from(data.len() as u64 - TRAILER_LEN as u64, "package size")? as u64 {
            return Err(Error::InvalidFormat(format!(
                "entry {path} extends past the package body"
            )));
        }
        if offset < previous_end {
            return Err(Error::InvalidFormat(format!("entry {path} overlaps the previous entry")));
        }
        previous_end = end;
        if entries.iter().any(|entry: &EntryInfo| entry.path == path) {
            return Err(Error::InvalidFormat(format!("duplicate package entry {path}")));
        }
        entries.push(EntryInfo { path, offset, size, sha256: hex::encode(digest) });
    }
    Ok(PackageContents { header, entries })
}

/// Borrow the body bytes of one entry from a package held in memory.
pub fn entry_bytes<'a>(data: &'a [u8], entry: &EntryInfo) -> Result<&'a [u8]> {
    let start = usize_from(entry.offset, "entry offset")?;
    let end = start
        .checked_add(usize_from(entry.size, "entry size")?)
        .ok_or_else(|| Error::InvalidFormat(format!("entry {} size overflow", entry.path)))?;
    data.get(start..end).ok_or(Error::Truncated { needed: end, got: data.len() })
}

/// Fully verify a package: structure, per-file digests and trailer digest.
pub fn verify_package(data: &[u8]) -> Result<PackageContents> {
    let contents = list_package(data)?;
    for entry in &contents.entries {
        let body = entry_bytes(data, entry)?;
        let actual = hex::encode(Sha256::digest(body));
        if actual != entry.sha256 {
            return Err(Error::InvalidFormat(format!(
                "sha256 mismatch for {}: stored {}, computed {actual}",
                entry.path, entry.sha256
            )));
        }
    }
    let trailer_at = data.len() - TRAILER_LEN;
    if &data[trailer_at..trailer_at + 16] != TRAILER_MAGIC {
        return Err(Error::InvalidFormat("missing 4HEN-RS package trailer".into()));
    }
    let stored = hex::encode(&data[trailer_at + 16..]);
    let computed = hex::encode(Sha256::digest(&data[..trailer_at]));
    if stored != computed {
        return Err(Error::InvalidFormat(format!(
            "package trailer digest mismatch: stored {stored}, computed {computed}"
        )));
    }
    if contents.header.body_offset + contents.header.body_size != trailer_at as u64 {
        return Err(Error::InvalidFormat(
            "header body offset/size do not end where the trailer starts".into(),
        ));
    }
    Ok(contents)
}

#[cfg(test)]
mod tests {
    use super::normalise_path;

    #[test]
    fn paths_are_normalised_and_checked() {
        assert_eq!(normalise_path("./sce_sys\\param.sfo").unwrap(), "sce_sys/param.sfo");
        for bad in ["", "/etc/passwd", "../secret", "a/../b", "a//b", "a/./b", "a\0b"] {
            assert!(normalise_path(bad).is_err(), "{bad:?}");
        }
    }
}
