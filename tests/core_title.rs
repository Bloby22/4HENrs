//! Tests for `ps4rs::core::title`, moved out of `src/`.

use ps4rs::core::title::TitleId;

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
