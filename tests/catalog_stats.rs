//! Tests for `ps4rs::catalog::stats`, moved out of `src/`.

use ps4rs::catalog::entry::CatalogEntry;
use ps4rs::catalog::stats::*;
use ps4rs::catalog::Catalog;
use ps4rs::inventory::FileKind;
use std::path::PathBuf;

fn catalog() -> Catalog {
    let mut catalog = Catalog::new();
    for (name, title, kind, size) in [
        ("A", Some("CUSA00001"), FileKind::Package, 100),
        ("B", Some("CUSA00002"), FileKind::Package, 300),
        ("C", None, FileKind::Data, 0),
        ("D", None, FileKind::Executable, 200),
    ] {
        catalog.entries.push(
            CatalogEntry::new(name, title, kind, size, PathBuf::from(format!("/{name}"))).unwrap(),
        );
    }
    catalog.normalise();
    catalog
}

#[test]
fn aggregates_everything() {
    let s = stats(&catalog());
    assert_eq!(s.entries, 4);
    assert_eq!(s.total_bytes, 600);
    assert_eq!(s.titled, 2);
    assert_eq!(s.installable, 2);
    assert_eq!(s.empty, 1);
    assert_eq!(s.by_kind["package"].entries, 2);
    assert_eq!(s.median, Some(150));
    assert_eq!(s.mean, Some(150));
    assert!((s.titled_ratio() - 0.5).abs() < f64::EPSILON);
    assert!(render_stats(&s).contains("entries=4"));
}

#[test]
fn empty_catalog_is_safe() {
    let s = stats(&Catalog::new());
    assert_eq!(s.entries, 0);
    assert_eq!(s.median, None);
    assert_eq!(s.titled_ratio(), 0.0);
}

#[test]
fn median_and_largest() {
    assert_eq!(median(&[]), None);
    assert_eq!(median(&[5]), Some(5));
    assert_eq!(median(&[1, 2]), Some(1));
    let catalog = catalog();
    let names: Vec<&str> = largest(&catalog, 2).iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["B", "D"]);
}
