//! Tests for `ps4rs::text::truncate`, moved out of `src/`.

use ps4rs::text::truncate::truncate_chars;

#[test]
fn truncates_on_char_boundaries() {
    assert_eq!(truncate_chars("hello", 10), "hello");
    assert_eq!(truncate_chars("hello world", 5), "hell…");
    assert_eq!(truncate_chars("čau světe", 4), "čau…");
    assert_eq!(truncate_chars("hello", 0), "");
}
