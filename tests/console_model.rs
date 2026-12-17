//! Tests for `ps4rs::console::model`, moved out of `src/`.

use ps4rs::console::model::{ConsoleFamily, ConsoleModel};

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
