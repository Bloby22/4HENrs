//! Tests for `ps4rs::core::firmware`, moved out of `src/`.

use ps4rs::core::firmware::Firmware;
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
