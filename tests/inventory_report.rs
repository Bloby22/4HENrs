//! Tests for `ps4rs::inventory::report`, moved out of `src/`.

use ps4rs::inventory::report::{render_duplicates, render_json, render_text};
use ps4rs::inventory::scan::{scan, DuplicateGroup};
use std::fs;
use std::path::PathBuf;

#[test]
fn renders_text_and_json() {
    let root = std::env::temp_dir().join(format!("ps4rs-rep-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("CUSA12345.pkg"), vec![1_u8; 2048]).unwrap();

    let inventory = scan(&root).unwrap();
    let text = render_text(&inventory);
    assert!(text.contains("1 file(s)"), "{text}");
    assert!(text.contains("package"), "{text}");
    assert!(text.contains("CUSA12345"), "{text}");

    let json = render_json(&inventory).unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["files"], 1);
    assert_eq!(value["total_bytes"], 2048);
    assert_eq!(value["entries"][0]["kind"], "package");
    assert_eq!(value["entries"][0]["title"], "CUSA12345");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn renders_duplicate_groups() {
    assert!(render_duplicates(&[]).contains("no exact duplicates"));
    let group = DuplicateGroup {
        sha256: "a".repeat(64),
        size: 1024,
        paths: vec![PathBuf::from("a.pkg"), PathBuf::from("b.pkg")],
    };
    let text = render_duplicates(&[group]);
    assert!(text.contains("1 duplicate group(s)"), "{text}");
    assert!(text.contains("a.pkg"), "{text}");
}
