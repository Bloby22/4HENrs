//! PS4 PKG *header* inspection.
//!
//! A PKG file starts with a big-endian header (magic `\x7fCNT`) describing
//! entry counts, body offsets and the content ID. ps4rs reads only that
//! plaintext header so developers can sanity-check packages they built
//! themselves. Package contents are never decrypted or extracted.

use crate::core::error::{Error, Result};

/// PKG magic bytes.
pub const PKG_MAGIC: [u8; 4] = [0x7f, b'C', b'N', b'T'];
/// Bytes of header ps4rs needs to parse the fields below.
pub const PKG_HEADER_LEN: usize = 0x60;

/// Plaintext fields from a PKG header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkgHeader {
    /// Package type flags.
    pub pkg_type: u32,
    /// Number of files in the package.
    pub file_count: u32,
    /// Number of entries in the entry table.
    pub entry_count: u32,
    /// Offset of the entry table.
    pub entry_table_offset: u32,
    /// Offset of the package body.
    pub body_offset: u64,
    /// Size of the package body.
    pub body_size: u64,
    /// Content ID string, e.g. `EP0001-CUSA12345_00-...`.
    pub content_id: String,
}

impl PkgHeader {
    /// Parse a PKG header from the start of `data`.
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < PKG_HEADER_LEN {
            return Err(Error::Truncated { needed: PKG_HEADER_LEN, got: data.len() });
        }
        if data[..4] != PKG_MAGIC {
            return Err(Error::InvalidFormat("missing PKG magic".into()));
        }
        let u32_at = |off: usize| -> u32 {
            u32::from_be_bytes(data[off..off + 4].try_into().unwrap_or([0; 4]))
        };
        let u64_at = |off: usize| -> u64 {
            u64::from_be_bytes(data[off..off + 8].try_into().unwrap_or([0; 8]))
        };
        // Content ID lives at 0x40 and is NUL-padded ASCII (36 bytes).
        let raw_id = &data[0x40..0x40 + 36];
        let end = raw_id.iter().position(|&b| b == 0).unwrap_or(raw_id.len());
        let content_id = String::from_utf8_lossy(&raw_id[..end]).into_owned();
        Ok(Self {
            pkg_type: u32_at(0x04),
            file_count: u32_at(0x0c),
            entry_count: u32_at(0x10),
            entry_table_offset: u32_at(0x18),
            body_offset: u64_at(0x20),
            body_size: u64_at(0x28),
            content_id,
        })
    }

    /// Title ID embedded in the content ID, if present (`...-CUSA12345_...`).
    #[must_use]
    pub fn title_id(&self) -> Option<crate::core::title::TitleId> {
        let (_, rest) = self.content_id.split_once('-')?;
        let candidate: String = rest.chars().take(9).collect();
        crate::core::title::TitleId::parse(&candidate).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::{PkgHeader, PKG_HEADER_LEN, PKG_MAGIC};

    fn synthetic_pkg() -> Vec<u8> {
        let mut data = vec![0_u8; PKG_HEADER_LEN + 64];
        data[..4].copy_from_slice(&PKG_MAGIC);
        data[0x0c..0x10].copy_from_slice(&7_u32.to_be_bytes());
        data[0x10..0x14].copy_from_slice(&12_u32.to_be_bytes());
        data[0x28..0x30].copy_from_slice(&4096_u64.to_be_bytes());
        let id = b"EP0001-CUSA12345_00-HOMEBREW00000000";
        data[0x40..0x40 + id.len()].copy_from_slice(id);
        data
    }

    #[test]
    fn parses_header() {
        let header = PkgHeader::parse(&synthetic_pkg()).unwrap();
        assert_eq!(header.file_count, 7);
        assert_eq!(header.entry_count, 12);
        assert_eq!(header.body_size, 4096);
        assert_eq!(header.title_id().unwrap().to_string(), "CUSA12345");
    }

    #[test]
    fn rejects_non_pkg() {
        assert!(PkgHeader::parse(&[0_u8; 128]).is_err());
        assert!(PkgHeader::parse(b"\x7fCNT").is_err());
    }
}
