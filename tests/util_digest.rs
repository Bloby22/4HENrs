//! Tests for `ps4rs::util::digest`, moved out of `src/`.

use ps4rs::util::digest::{sha256_hex, sha256_hex_reader};

#[test]
fn known_vectors() {
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(sha256_hex_reader(&b"abc"[..]).unwrap(), sha256_hex(b"abc"));
}
