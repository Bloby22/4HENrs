//! Small non-cryptographic checksums for backup manifests.
//!
//! FNV-1a and CRC-32 are integrity checks, **not** security primitives.

use std::fmt::Write as _;
use std::io::Read;

/// FNV-1a 64-bit hash of `data`.
#[must_use]
pub fn fnv1a64(data: &[u8]) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    for &byte in data {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}

/// CRC-32 (IEEE 802.3) of `data`.
#[must_use]
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffff_u32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

/// Lowercase hex encoding.
#[must_use]
pub fn to_hex(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 2);
    for byte in data {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Stream a reader through FNV-1a without loading it all into memory.
pub fn fnv1a64_reader<R: Read>(mut reader: R) -> std::io::Result<u64> {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    let mut buf = [0_u8; 8192];
    loop {
        let read = reader.read(&mut buf)?;
        if read == 0 {
            return Ok(hash);
        }
        for &byte in &buf[..read] {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(PRIME);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{crc32, fnv1a64, fnv1a64_reader, to_hex};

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
}
