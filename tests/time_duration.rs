//! Tests for `ps4rs::time::duration`, moved out of `src/`.

use ps4rs::time::duration::{format_duration, parse_duration};

#[test]
fn formats_durations() {
    assert_eq!(format_duration(45), "45s");
    assert_eq!(format_duration(125), "2m 05s");
    assert_eq!(format_duration(3723), "1h 02m 03s");
}

#[test]
fn parses_durations() {
    assert_eq!(parse_duration("90").unwrap(), 90);
    assert_eq!(parse_duration("1h30m").unwrap(), 5400);
    assert_eq!(parse_duration("2m 05s").unwrap(), 125);
    for bad in ["", "1x", "h", "10m5"] {
        assert!(parse_duration(bad).is_err(), "{bad}");
    }
}
