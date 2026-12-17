//! Storage capacity reporting for internal and external drives.

use crate::core::error::{Error, Result};

/// Where the storage lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageKind {
    /// Internal drive bay.
    Internal,
    /// USB extended storage.
    External,
}

impl StorageKind {
    /// Short human-readable name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Internal => "internal",
            Self::External => "external",
        }
    }
}

/// Capacity snapshot of one drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageReport {
    /// Which drive this describes.
    pub kind: StorageKind,
    /// Total capacity in bytes.
    pub total_bytes: u64,
    /// Free space in bytes.
    pub free_bytes: u64,
}

impl StorageReport {
    /// Build a report, rejecting free space larger than the drive.
    pub fn new(kind: StorageKind, total_bytes: u64, free_bytes: u64) -> Result<Self> {
        if total_bytes == 0 || free_bytes > total_bytes {
            return Err(Error::InvalidFormat("free space cannot exceed total capacity".to_owned()));
        }
        Ok(Self { kind, total_bytes, free_bytes })
    }

    /// Used space in bytes.
    #[must_use]
    pub fn used_bytes(&self) -> u64 {
        self.total_bytes - self.free_bytes
    }

    /// Used space as a whole percentage, `0..=100`.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn used_percent(&self) -> u8 {
        ((u128::from(self.used_bytes()) * 100) / u128::from(self.total_bytes)) as u8
    }

    /// True when less than ten percent of the drive is free.
    #[must_use]
    pub fn is_nearly_full(&self) -> bool {
        self.used_percent() >= 90
    }

    /// True when `needed` more bytes would fit.
    #[must_use]
    pub fn fits(&self, needed: u64) -> bool {
        needed <= self.free_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::{StorageKind, StorageReport};

    #[test]
    fn reports_usage() {
        let report = StorageReport::new(StorageKind::Internal, 1000, 250).unwrap();
        assert_eq!(report.used_bytes(), 750);
        assert_eq!(report.used_percent(), 75);
        assert!(!report.is_nearly_full());
        assert!(report.fits(250));
        assert!(!report.fits(251));
    }

    #[test]
    fn rejects_impossible_capacities() {
        assert!(StorageReport::new(StorageKind::External, 100, 101).is_err());
        assert!(StorageReport::new(StorageKind::External, 0, 0).is_err());
    }
}
