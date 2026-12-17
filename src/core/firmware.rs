//! PS4 firmware version strings such as `9.00` or `11.00`.

use crate::core::error::{Error, Result};
use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

/// A firmware version: major and minor numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Firmware {
    /// Major component, e.g. `9` in `9.00`.
    pub major: u16,
    /// Minor component, e.g. `0` in `9.00`, `50` in `9.50`.
    pub minor: u16,
}

impl Firmware {
    /// Create a firmware version from its components.
    #[must_use]
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }

    /// Parse `MAJOR.MINOR` (a bare major number is also accepted).
    pub fn parse(raw: &str) -> Result<Self> {
        let raw = raw.trim();
        let (major, minor) = match raw.split_once('.') {
            Some((a, b)) => (a, b),
            None => (raw, "0"),
        };
        let parse_part = |part: &str| -> Result<u16> {
            part.parse::<u16>()
                .map_err(|_| Error::InvalidFormat(format!("bad firmware version {raw:?}")))
        };
        Ok(Self::new(parse_part(major)?, parse_part(minor)?))
    }

    /// Compare two firmware versions.
    #[must_use]
    pub fn compare(&self, other: &Self) -> Ordering {
        self.cmp(other)
    }
}

impl fmt::Display for Firmware {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{:02}", self.major, self.minor)
    }
}

impl FromStr for Firmware {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

#[cfg(test)]
mod tests {
    use super::Firmware;
    use std::cmp::Ordering;

    #[test]
    fn parses_and_formats() {
        assert_eq!(Firmware::parse("9.00").unwrap().to_string(), "9.00");
        assert_eq!(Firmware::parse("11").unwrap(), Firmware::new(11, 0));
        assert_eq!(Firmware::parse(" 9.50 ").unwrap().minor, 50);
    }

    #[test]
    fn compares() {
        let a = Firmware::parse("9.00").unwrap();
        let b = Firmware::parse("11.00").unwrap();
        assert_eq!(a.compare(&b), Ordering::Less);
        assert!(Firmware::parse("x.y").is_err());
    }
}
