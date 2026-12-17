//! Tests for `ps4rs::core::checksum`, moved out of `src/`.

use ps4rs::core::checksum::{crc32, fnv1a64, fnv1a64_reader, to_hex};

#[test]
fn known_vectors() {
    // Published FNV-1a 64 test vectors.
    assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    // Standard CRC-32 check value.
    assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    assert_eq!(to_hex(&[0xde, 0xad]), "dead");
}

#[test]
fn reader_matches_slice() {
    let data = b"ps4rs save backup".repeat(1000);
    assert_eq!(fnv1a64_reader(&data[..]).unwrap(), fnv1a64(&data));
}
