//! Tests for `ps4rs::text::slug`, moved out of `src/`.

use ps4rs::text::slug::{normalize_whitespace, slugify};

#[test]
fn slugifies_names() {
    assert_eq!(slugify("My Game: GOTY!"), "my-game-goty");
    assert_eq!(slugify("  --Already--Slugged--  "), "already-slugged");
    assert_eq!(slugify("!!!"), "");
}

#[test]
fn normalises_whitespace() {
    assert_eq!(normalize_whitespace("  a \t b\n c "), "a b c");
}
