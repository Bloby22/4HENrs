//! Individual health checks rolled up into one summary.

/// Outcome of a single check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CheckStatus {
    /// Everything looks fine.
    Pass,
    /// Worth a look, not urgent.
    Warn,
    /// Needs attention.
    Fail,
}

/// One named diagnostic result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthCheck {
    /// Short check name, e.g. `storage`.
    pub name: String,
    /// Outcome of the check.
    pub status: CheckStatus,
    /// Human-readable detail line.
    pub detail: String,
}

impl HealthCheck {
    /// Build a check result.
    #[must_use]
    pub fn new(name: impl Into<String>, status: CheckStatus, detail: impl Into<String>) -> Self {
        Self { name: name.into(), status, detail: detail.into() }
    }
}

/// Rolled-up counts over a set of checks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HealthSummary {
    /// Number of passing checks.
    pub passed: usize,
    /// Number of warnings.
    pub warned: usize,
    /// Number of failures.
    pub failed: usize,
}

impl HealthSummary {
    /// Summarise a slice of checks.
    #[must_use]
    pub fn from_checks(checks: &[HealthCheck]) -> Self {
        let mut summary = Self::default();
        for check in checks {
            match check.status {
                CheckStatus::Pass => summary.passed += 1,
                CheckStatus::Warn => summary.warned += 1,
                CheckStatus::Fail => summary.failed += 1,
            }
        }
        summary
    }

    /// Worst status present; an empty set counts as [`CheckStatus::Pass`].
    #[must_use]
    pub fn overall(&self) -> CheckStatus {
        if self.failed > 0 {
            CheckStatus::Fail
        } else if self.warned > 0 {
            CheckStatus::Warn
        } else {
            CheckStatus::Pass
        }
    }

    /// Total number of checks summarised.
    #[must_use]
    pub fn total(&self) -> usize {
        self.passed + self.warned + self.failed
    }
}

#[cfg(test)]
mod tests {
    use super::{CheckStatus, HealthCheck, HealthSummary};

    #[test]
    fn summarises_worst_status() {
        let checks = vec![
            HealthCheck::new("storage", CheckStatus::Pass, "250 GiB free"),
            HealthCheck::new("backups", CheckStatus::Warn, "last backup 40 days ago"),
        ];
        let summary = HealthSummary::from_checks(&checks);
        assert_eq!(summary.total(), 2);
        assert_eq!(summary.overall(), CheckStatus::Warn);
        assert_eq!(HealthSummary::default().overall(), CheckStatus::Pass);
    }
}
