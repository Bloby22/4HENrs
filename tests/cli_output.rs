//! Tests for `ps4rs::cli::output`, moved out of `src/`.

use ps4rs::cli::output::{key_value, key_values};

#[test]
fn formats_pairs() {
    assert_eq!(key_value("title", "CUSA12345"), "title=CUSA12345");
    assert_eq!(key_value("name", "my game"), "name=\"my game\"");
    assert_eq!(key_values(&[("a", "1"), ("b", "2")]), "a=1 b=2");
}
