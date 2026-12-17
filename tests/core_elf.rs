//! Tests for `ps4rs::core::elf`, moved out of `src/`.

use ps4rs::core::elf::{ElfHeader, EM_X86_64};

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
