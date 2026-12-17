//! Tests for `ps4rs::fs::walk`, moved out of `src/`.

use ps4rs::fs::walk::{collect_files, total_size};

#[test]
fn walks_a_tree_sorted() {
    let root = std::env::temp_dir().join(format!("ps4rs-walk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("b.txt"), b"bb").unwrap();
    std::fs::write(root.join("sub/a.txt"), b"a").unwrap();
    let files = collect_files(&root).unwrap();
    assert_eq!(files.len(), 2);
    assert!(files[0].ends_with("b.txt"));
    assert_eq!(total_size(&root).unwrap(), 3);
    let _ = std::fs::remove_dir_all(&root);
}
