//! Minimal ELF64 header inspection for homebrew binaries.
//!
//! Only the fixed 64-byte header is read; program contents are never
//! executed, patched or decrypted.

use crate::core::error::{Error, Result};

/// Size of an ELF64 header.
pub const ELF64_HEADER_LEN: usize = 64;
/// `e_machine` value for x86-64, the PS4 CPU architecture.
pub const EM_X86_64: u16 = 0x3e;

/// Parsed ELF64 header fields ps4rs cares about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElfHeader {
    /// `true` for little-endian files.
    pub little_endian: bool,
    /// Object type (`e_type`): 2 = executable, 3 = shared object.
    pub object_type: u16,
    /// Target machine (`e_machine`).
    pub machine: u16,
    /// Entry point virtual address.
    pub entry: u64,
    /// Number of program headers.
    pub program_headers: u16,
    /// Number of section headers.
    pub section_headers: u16,
}

impl ElfHeader {
    /// Parse an ELF64 header from the start of `data`.
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < ELF64_HEADER_LEN {
            return Err(Error::Truncated { needed: ELF64_HEADER_LEN, got: data.len() });
        }
        if &data[..4] != b"\x7fELF" {
            return Err(Error::InvalidFormat("missing ELF magic".into()));
        }
        if data[4] != 2 {
            return Err(Error::InvalidFormat("only ELF64 (class 2) is supported".into()));
        }
        let little_endian = match data[5] {
            1 => true,
            2 => false,
            other => {
                return Err(Error::InvalidFormat(format!("unknown ELF data encoding {other}")))
            }
        };
        let u16_at = |off: usize| -> u16 {
            let bytes = [data[off], data[off + 1]];
            if little_endian {
                u16::from_le_bytes(bytes)
            } else {
                u16::from_be_bytes(bytes)
            }
        };
        let entry_bytes: [u8; 8] = data[24..32].try_into().unwrap_or([0; 8]);
        let entry = if little_endian {
            u64::from_le_bytes(entry_bytes)
        } else {
            u64::from_be_bytes(entry_bytes)
        };
        Ok(Self {
            little_endian,
            object_type: u16_at(16),
            machine: u16_at(18),
            entry,
            program_headers: u16_at(56),
            section_headers: u16_at(60),
        })
    }

    /// Whether this binary targets x86-64 like the PS4.
    #[must_use]
    pub fn is_x86_64(&self) -> bool {
        self.machine == EM_X86_64
    }
}

#[cfg(test)]
mod tests {
    use super::{ElfHeader, EM_X86_64};

    fn synthetic_elf() -> Vec<u8> {
        let mut data = vec![0_u8; 64];
        data[..4].copy_from_slice(b"\x7fELF");
        data[4] = 2; // ELF64
        data[5] = 1; // little endian
        data[16..18].copy_from_slice(&2_u16.to_le_bytes()); // ET_EXEC
        data[18..20].copy_from_slice(&EM_X86_64.to_le_bytes());
        data[24..32].copy_from_slice(&0x40_0000_u64.to_le_bytes());
        data[56..58].copy_from_slice(&3_u16.to_le_bytes());
        data
    }

    #[test]
    fn parses_header() {
        let header = ElfHeader::parse(&synthetic_elf()).unwrap();
        assert!(header.is_x86_64());
        assert_eq!(header.entry, 0x40_0000);
        assert_eq!(header.program_headers, 3);
    }

    #[test]
    fn rejects_garbage() {
        assert!(ElfHeader::parse(b"short").is_err());
        assert!(ElfHeader::parse(&[0_u8; 64]).is_err());
    }
}
