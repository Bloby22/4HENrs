//! Tests for `ps4rs::pkg::reader`, moved out of `src/`.

use ps4rs::pkg::reader::normalise_path;

#[test]
fn paths_are_normalised_and_checked() {
    assert_eq!(normalise_path("./sce_sys\\param.sfo").unwrap(), "sce_sys/param.sfo");
    for bad in ["", "/etc/passwd", "../secret", "a/../b", "a//b", "a/./b", "a\0b"] {
        assert!(normalise_path(bad).is_err(), "{bad:?}");
    }
}
