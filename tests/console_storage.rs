//! Tests for `ps4rs::console::storage`, moved out of `src/`.

use ps4rs::console::storage::{StorageKind, StorageReport};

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
