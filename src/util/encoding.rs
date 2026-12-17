//! Hex and base64 helpers via the `hex` and `base64` crates.

use crate::core::error::{Error, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};

/// Encode bytes as lowercase hex.
#[must_use]
pub fn to_hex(data: &[u8]) -> String {
    hex::encode(data)
}

/// Decode a hex string (upper or lower case).
pub fn from_hex(text: &str) -> Result<Vec<u8>> {
    hex::decode(text.trim()).map_err(|err| Error::InvalidFormat(format!("bad hex: {err}")))
}

/// Encode bytes as standard base64 (with padding).
#[must_use]
pub fn to_base64(data: &[u8]) -> String {
    STANDARD.encode(data)
}

/// Decode standard base64.
pub fn from_base64(text: &str) -> Result<Vec<u8>> {
    STANDARD.decode(text.trim()).map_err(|err| Error::InvalidFormat(format!("bad base64: {err}")))
}

#[cfg(test)]
mod tests {
    use super::{from_base64, from_hex, to_base64, to_hex};

    #[test]
    fn round_trips() {
        assert_eq!(to_hex(b"PS4"), "505334");
        assert_eq!(from_hex("505334").unwrap(), b"PS4");
        assert!(from_hex("zz").is_err());
        assert_eq!(to_base64(b"ps4rs"), "cHM0cnM=");
        assert_eq!(from_base64("cHM0cnM=").unwrap(), b"ps4rs");
        assert!(from_base64("!!!").is_err());
    }
}
