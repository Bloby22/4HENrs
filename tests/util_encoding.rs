//! Tests for `ps4rs::util::encoding`, moved out of `src/`.

use ps4rs::util::encoding::{from_base64, from_hex, to_base64, to_hex};

#[test]
fn round_trips() {
    assert_eq!(to_hex(b"PS4"), "505334");
    assert_eq!(from_hex("505334").unwrap(), b"PS4");
    assert!(from_hex("zz").is_err());
    assert_eq!(to_base64(b"ps4rs"), "cHM0cnM=");
    assert_eq!(from_base64("cHM0cnM=").unwrap(), b"ps4rs");
    assert!(from_base64("!!!").is_err());
}
