//! Tests for `ps4rs::core::save`, moved out of `src/`.

use ps4rs::core::save::Manifest;
use std::fs;

#[test]
fn round_trip_text() {
    let text = "# ps4rs-manifest v1\n0000000000000001\t3\tsave/slot1.bin\n";
    let manifest = Manifest::from_text(text).unwrap();
    assert_eq!(manifest.entries.len(), 1);
    assert_eq!(manifest.total_size(), 3);
    assert_eq!(manifest.to_text(), text);
    assert!(Manifest::from_text("nope").is_err());
}

#[test]
fn create_and_verify_directory() {
    let root = std::env::temp_dir().join(format!("ps4rs-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("slot1")).unwrap();
    fs::write(root.join("slot1/save.bin"), b"hello save").unwrap();
    fs::write(root.join("meta.txt"), b"meta").unwrap();

    let manifest = Manifest::create(&root).unwrap();
    assert_eq!(manifest.entries.len(), 2);
    assert_eq!(manifest.verify(&root).unwrap(), Vec::<String>::new());

    fs::write(root.join("meta.txt"), b"tampered").unwrap();
    let problems = manifest.verify(&root).unwrap();
    assert_eq!(problems, vec!["changed: meta.txt".to_owned()]);
    let _ = fs::remove_dir_all(&root);
}
