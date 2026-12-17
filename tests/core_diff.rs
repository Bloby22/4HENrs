//! Tests for `ps4rs::core::diff`, moved out of `src/`.

use ps4rs::core::diff::diff_manifests;
use ps4rs::core::save::{Manifest, ManifestEntry};

fn entry(path: &str, size: u64, checksum: u64) -> ManifestEntry {
    ManifestEntry { path: path.to_owned(), size, checksum }
}

#[test]
fn diffs_added_removed_changed() {
    let before = Manifest {
        entries: vec![entry("keep.bin", 10, 1), entry("gone.bin", 5, 2), entry("grow.bin", 10, 3)],
    };
    let after = Manifest {
        entries: vec![entry("keep.bin", 10, 1), entry("grow.bin", 25, 4), entry("new.bin", 7, 5)],
    };
    let diff = diff_manifests(&before, &after);
    assert_eq!(diff.added.len(), 1);
    assert_eq!(diff.added[0].path, "new.bin");
    assert_eq!(diff.removed.len(), 1);
    assert_eq!(diff.removed[0].path, "gone.bin");
    assert_eq!(diff.changed.len(), 1);
    assert_eq!(diff.changed[0].size_delta(), 15);
    assert_eq!(diff.unchanged, 1);
    assert!(!diff.is_empty());
    assert_eq!(diff.net_size_delta(), 7 - 5 + 15);
    let text = diff.render_text();
    assert!(text.contains("+ new.bin"), "{text}");
    assert!(text.contains("- gone.bin"), "{text}");
    assert!(text.contains("~ grow.bin (10 -> 25 bytes)"), "{text}");
}

#[test]
fn identical_manifests_diff_empty() {
    let manifest = Manifest { entries: vec![entry("a.bin", 1, 9)] };
    let diff = diff_manifests(&manifest, &manifest);
    assert!(diff.is_empty());
    assert_eq!(diff.unchanged, 1);
    assert_eq!(diff.net_size_delta(), 0);
}

#[test]
fn checksum_only_change_counts() {
    let before = Manifest { entries: vec![entry("save.bin", 4, 111)] };
    let after = Manifest { entries: vec![entry("save.bin", 4, 222)] };
    let diff = diff_manifests(&before, &after);
    assert_eq!(diff.changed.len(), 1);
    assert_eq!(diff.changed[0].size_delta(), 0);
}
