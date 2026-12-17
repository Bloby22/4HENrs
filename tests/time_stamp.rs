//! Tests for `ps4rs::time::stamp`, moved out of `src/`.

use ps4rs::time::stamp::file_stamp;

#[test]
fn formats_known_timestamps() {
    assert_eq!(file_stamp(0), "19700101-000000");
    // 2026-12-17 20:30:00 UTC.
    assert_eq!(file_stamp(1_797_539_400), "20261217-203000");
    // Leap day: 2024-02-29 12:00:00 UTC.
    assert_eq!(file_stamp(1_709_208_000), "20240229-120000");
}
