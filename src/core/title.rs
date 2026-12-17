//! PS4 title IDs such as `CUSA12345`.

use crate::core::error::{Error, Result};
use std::fmt;
use std::str::FromStr;

/// A validated title ID: four uppercase letters followed by five digits.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TitleId(String);

impl TitleId {
    /// Parse and validate a title ID. Lowercase input is normalised.
    pub fn parse(raw: &str) -> Result<Self> {
        let upper = raw.trim().to_ascii_uppercase();
        let bytes = upper.as_bytes();
        let valid = bytes.len() == 9
            && bytes[..4].iter().all(u8::is_ascii_uppercase)
            && bytes[4..].iter().all(u8::is_ascii_digit);
        if valid {
            Ok(Self(upper))
        } else {
            Err(Error::InvalidFormat(format!("title id {raw:?} must look like CUSA12345")))
        }
    }

    /// Build from a string the caller has already validated as `CUSA12345`
    /// shaped (used for the title ID embedded in a validated content ID).
    pub(crate) fn from_validated(raw: &str) -> Self {
        Self(raw.to_owned())
    }

    /// The four-letter prefix, e.g. `CUSA`.
    #[must_use]
    pub fn prefix(&self) -> &str {
        &self.0[..4]
    }

    /// The numeric part as a number, e.g. `12345`.
    #[must_use]
    pub fn number(&self) -> u32 {
        // Validated in `parse`, so this never fails.
        self.0[4..].parse().unwrap_or(0)
    }

    /// Well-known retail prefix used by most PS4 releases.
    #[must_use]
    pub fn is_retail(&self) -> bool {
        self.prefix() == "CUSA"
    }
}

impl fmt::Display for TitleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for TitleId {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

#[cfg(test)]
mod tests {
    use super::TitleId;

    #[test]
    fn parses_and_normalises() {
        let id = TitleId::parse("cusa12345").unwrap();
        assert_eq!(id.to_string(), "CUSA12345");
        assert_eq!(id.prefix(), "CUSA");
        assert_eq!(id.number(), 12345);
        assert!(id.is_retail());
    }

    #[test]
    fn rejects_bad_shapes() {
        for bad in ["", "CUSA1234", "CUSA123456", "CU1A12345", "CUSA1234A"] {
            assert!(TitleId::parse(bad).is_err(), "{bad}");
        }
    }
}
