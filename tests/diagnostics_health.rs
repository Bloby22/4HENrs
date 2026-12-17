//! Tests for `ps4rs::diagnostics::health`, moved out of `src/`.

use ps4rs::diagnostics::health::{CheckStatus, HealthCheck, HealthSummary};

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
