//! Tests for `ps4rs::inventory::scan`, moved out of `src/`.

use ps4rs::inventory::scan::{classify, duplicates, extract_title_id, scan, FileKind};
use std::fs;
use std::path::{Path, PathBuf};

fn temp_root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ps4rs-inv-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn classifies_by_extension() {
    assert_eq!(classify(Path::new("game.PKG")), FileKind::Package);
    assert_eq!(classify(Path::new("eboot.elf")), FileKind::Executable);
    assert_eq!(classify(Path::new("sce_sys/param.sfo")), FileKind::ParamSfo);
    assert_eq!(classify(Path::new("save.ps4manifest")), FileKind::Manifest);
    assert_eq!(classify(Path::new("slot1.bin")), FileKind::Data);
    assert_eq!(classify(Path::new("notes.txt")), FileKind::Other);
    assert_eq!(FileKind::Package.label(), "package");
}

#[test]
fn extracts_title_ids_from_names() {
    let id = extract_title_id(Path::new("EP0001-CUSA12345_00-GAME.pkg")).unwrap();
    assert_eq!(id.to_string(), "CUSA12345");
    assert_eq!(extract_title_id(Path::new("cusa00001.pkg")).unwrap().to_string(), "CUSA00001");
    assert!(extract_title_id(Path::new("readme.txt")).is_none());
    assert!(extract_title_id(Path::new("XCUSA12345.pkg")).is_none());
}

#[test]
fn scans_totals_and_titles() {
    let root = temp_root("scan");
    fs::create_dir_all(root.join("sce_sys")).unwrap();
    fs::write(root.join("CUSA12345.pkg"), vec![0_u8; 100]).unwrap();
    fs::write(root.join("CUSA12345-update.pkg"), vec![0_u8; 50]).unwrap();
    fs::write(root.join("sce_sys/param.sfo"), vec![0_u8; 10]).unwrap();
    fs::write(root.join("notes.txt"), b"hi").unwrap();

    let inventory = scan(&root).unwrap();
    assert_eq!(inventory.file_count(), 4);
    assert_eq!(inventory.total_bytes(), 162);
    let kinds = inventory.by_kind();
    assert_eq!(kinds[0].0, FileKind::Package);
    assert_eq!(kinds[0].1.files, 2);
    assert_eq!(kinds[0].1.bytes, 150);
    assert_eq!(inventory.bytes_by_title()[0].1, 150);
    assert_eq!(inventory.largest(1)[0].size, 100);
    assert_eq!(inventory.of_kind(FileKind::ParamSfo).len(), 1);
    assert!(inventory.kind_share_percent(FileKind::Package) > 92.0);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn finds_exact_duplicates_only() {
    let root = temp_root("dup");
    fs::write(root.join("a.bin"), b"same contents").unwrap();
    fs::write(root.join("b.bin"), b"same contents").unwrap();
    fs::write(root.join("c.bin"), b"same size!!!").unwrap();
    fs::write(root.join("empty1"), b"").unwrap();
    fs::write(root.join("empty2"), b"").unwrap();

    let inventory = scan(&root).unwrap();
    let groups = duplicates(&inventory).unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].paths.len(), 2);
    assert_eq!(groups[0].size, 13);
    assert_eq!(groups[0].reclaimable_bytes(), 13);
    assert_eq!(groups[0].sha256.len(), 64);
    let _ = fs::remove_dir_all(&root);
}
