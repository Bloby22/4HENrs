//! Tests for `ps4rs::catalog::entry`, moved out of `src/`.

use ps4rs::catalog::entry::*;
use ps4rs::inventory::FileKind;
use std::path::{Path, PathBuf};

fn entry(name: &str, title: Option<&str>, size: u64) -> CatalogEntry {
    CatalogEntry::new(
        name,
        title,
        FileKind::Package,
        size,
        PathBuf::from(format!("/games/{name}.pkg")),
    )
    .unwrap()
}

#[test]
fn builds_ids_from_title_or_name() {
    assert_eq!(entry("Game", Some("cusa12345"), 10).id, "cusa12345");
    assert_eq!(entry("My Game!", None, 10).id, "my-game");
    assert!(CatalogEntry::new(" ", None, FileKind::Package, 1, PathBuf::new()).is_err());
}

#[test]
fn rejects_bad_title() {
    assert!(CatalogEntry::new("Game", Some("nope"), FileKind::Package, 1, PathBuf::new()).is_err());
}

#[test]
fn normalise_makes_ids_unique_and_sorts() {
    let mut catalog = Catalog::new();
    catalog.entries.push(entry("B", Some("CUSA00002"), 2));
    catalog.entries.push(entry("A", Some("CUSA00001"), 1));
    let mut dup = entry("A again", Some("CUSA00001"), 3);
    dup.path = PathBuf::from("/games/other.pkg");
    catalog.entries.push(dup);
    catalog.normalise();
    let ids: Vec<&str> = catalog.entries.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["cusa00001", "cusa00001-2", "cusa00002"]);
    catalog.normalise();
    assert_eq!(catalog.entries[1].id, "cusa00001-2");
}

#[test]
fn json_round_trip_and_version_guard() {
    let mut catalog = Catalog::new();
    let mut e = entry("Game", Some("CUSA12345"), 42);
    e.add_tag("RPG");
    e.add_tag("rpg");
    catalog.entries.push(e);
    let text = catalog.to_json().unwrap();
    let back = Catalog::from_json(&text).unwrap();
    assert_eq!(back.entries.len(), 1);
    assert_eq!(back.entries[0].tags, ["rpg"]);
    assert!(Catalog::from_json("{\"version\":99,\"entries\":[]}").is_err());
    assert!(Catalog::from_json("not json").is_err());
}

#[test]
fn merge_skips_known_paths() {
    let mut a = Catalog::new();
    a.entries.push(entry("Game", Some("CUSA12345"), 1));
    let mut b = Catalog::new();
    b.entries.push(entry("Game", Some("CUSA12345"), 1));
    b.entries.push(entry("Other", Some("CUSA54321"), 2));
    assert_eq!(a.merge(b), 1);
    assert_eq!(a.entries.len(), 2);
    assert_eq!(a.total_size(), 3);
    assert!(a.get("cusa54321").is_some());
    assert!(a.get("CUSA12345").is_some());
    assert!(a.get("missing").is_none());
}

#[test]
fn display_name_cleans_file_names() {
    assert_eq!(display_name(Path::new("/x/EP0001-CUSA12345_00-My_Game.pkg")), "EP0001 00 My Game");
    assert_eq!(display_name(Path::new("/x/plain.pkg")), "plain");
}
