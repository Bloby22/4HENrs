//! Tests for `ps4rs::catalog::search`, moved out of `src/`.

use ps4rs::catalog::entry::{Catalog, CatalogEntry};
use ps4rs::catalog::search::*;
use ps4rs::inventory::FileKind;
use std::path::PathBuf;

fn catalog() -> Catalog {
    let mut catalog = Catalog::new();
    for (name, title, size) in [
        ("Space Shooter", Some("CUSA00001"), 100),
        ("Space Builder", Some("CUSA00002"), 200),
        ("Deep Space", None, 50),
        ("Racing", Some("CUSA00003"), 300),
    ] {
        let mut e = CatalogEntry::new(
            name,
            title,
            FileKind::Package,
            size,
            PathBuf::from(format!("/g/{name}.pkg")),
        )
        .unwrap();
        if name.contains("Space") {
            e.add_tag("sci-fi");
        }
        catalog.entries.push(e);
    }
    catalog.normalise();
    catalog
}

#[test]
fn exact_title_beats_name_matches() {
    let catalog = catalog();
    let hits = search(&catalog, "CUSA00002", &SearchFilter::default(), 0);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].score, 100);
}

#[test]
fn prefix_beats_substring_and_limit_applies() {
    let catalog = catalog();
    let hits = search(&catalog, "space", &SearchFilter::default(), 2);
    assert_eq!(hits.len(), 2);
    assert!(hits[0].score >= hits[1].score);
    assert_eq!(hits[0].entry.name, "Space Builder");
}

#[test]
fn filters_and_tags() {
    let catalog = catalog();
    let filter =
        SearchFilter { tag: Some("sci-fi".into()), titled_only: true, ..Default::default() };
    let hits = search(&catalog, "", &filter, 0);
    assert_eq!(hits.len(), 2);
    let big = SearchFilter { min_size: Some(250), ..Default::default() };
    assert_eq!(search(&catalog, "", &big, 0).len(), 1);
}

#[test]
fn multi_word_and_no_match() {
    let catalog = catalog();
    assert_eq!(search(&catalog, "shooter space", &SearchFilter::default(), 0).len(), 1);
    assert_eq!(search(&catalog, "zzz", &SearchFilter::default(), 0).len(), 0);
    assert_eq!(render_hits(&[]), "no matches\n");
}
