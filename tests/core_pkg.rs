//! Tests for `ps4rs::core::pkg`, moved out of `src/`.

use ps4rs::core::pkg::{PkgHeader, PKG_HEADER_LEN, PKG_MAGIC};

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
