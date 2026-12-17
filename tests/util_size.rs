//! Tests for `ps4rs::util::size`, moved out of `src/`.

use ps4rs::util::size::human_bytes;

#[test]
fn formats_sizes() {
    assert_eq!(human_bytes(0), "0 B");
    assert_eq!(human_bytes(512), "512 B");
    assert_eq!(human_bytes(1536), "1.5 KiB");
    assert_eq!(human_bytes(2 * 1024 * 1024 * 1024), "2.0 GiB");
}
