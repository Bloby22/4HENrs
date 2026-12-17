//! PS4 model numbers such as `CUH-1200`, `CUH-2000` or `CUH-7000`.

use crate::core::error::{Error, Result};
use std::fmt;

/// Hardware family a model number belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsoleFamily {
    /// Original launch chassis (`CUH-1xxx`).
    Fat,
    /// Slim chassis (`CUH-2xxx`).
    Slim,
    /// Pro chassis (`CUH-7xxx`).
    Pro,
    /// A well-formed model number from an unknown series.
    Unknown,
}

impl ConsoleFamily {
    /// Short human-readable name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Fat => "PS4 (original)",
            Self::Slim => "PS4 Slim",
            Self::Pro => "PS4 Pro",
            Self::Unknown => "PS4 (unknown series)",
        }
    }
}

/// A validated console model number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleModel {
    series: u16,
    suffix: String,
}

impl ConsoleModel {
    /// Parse `CUH-1200`, optionally with a region suffix like `CUH-1216A`.
    pub fn parse(raw: &str) -> Result<Self> {
        let upper = raw.trim().to_ascii_uppercase();
        let rest = upper.strip_prefix("CUH-").ok_or_else(|| {
            Error::InvalidFormat(format!("model {raw:?} must look like CUH-1200"))
        })?;
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        let suffix: String = rest.chars().skip(digits.len()).collect();
        if digits.len() != 4 || !suffix.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(Error::InvalidFormat(format!("model {raw:?} must look like CUH-1200")));
        }
        let series = digits
            .parse::<u16>()
            .map_err(|_| Error::InvalidFormat(format!("model {raw:?} has a bad series")))?;
        Ok(Self { series, suffix })
    }

    /// The four-digit series, e.g. `1200`.
    #[must_use]
    pub fn series(&self) -> u16 {
        self.series
    }

    /// Optional region/variant suffix after the series, e.g. `A`.
    #[must_use]
    pub fn suffix(&self) -> &str {
        &self.suffix
    }

    /// Hardware family implied by the series.
    #[must_use]
    pub fn family(&self) -> ConsoleFamily {
        match self.series / 1000 {
            1 => ConsoleFamily::Fat,
            2 => ConsoleFamily::Slim,
            7 => ConsoleFamily::Pro,
            _ => ConsoleFamily::Unknown,
        }
    }
}

impl fmt::Display for ConsoleModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CUH-{:04}{}", self.series, self.suffix)
    }
}

#[cfg(test)]
mod tests {
    use super::{ConsoleFamily, ConsoleModel};

    #[test]
    fn parses_families() {
        assert_eq!(ConsoleModel::parse("CUH-1000").unwrap().family(), ConsoleFamily::Fat);
        assert_eq!(ConsoleModel::parse("cuh-2216b").unwrap().family(), ConsoleFamily::Slim);
        let pro = ConsoleModel::parse("CUH-7116B").unwrap();
        assert_eq!(pro.family(), ConsoleFamily::Pro);
        assert_eq!(pro.to_string(), "CUH-7116B");
        assert_eq!(pro.suffix(), "B");
    }

    #[test]
    fn rejects_bad_models() {
        for bad in ["", "CUH-123", "CUH-12345", "PS4-1200", "CUH-12A0"] {
            assert!(ConsoleModel::parse(bad).is_err(), "{bad}");
        }
    }
}
