//! Tests for `ps4rs::diagnostics::inventory`, moved out of `src/`.

use ps4rs::core::title::TitleId;
use ps4rs::diagnostics::inventory::{InstalledTitle, Inventory};

fn entry(id: &str, size: u64) -> InstalledTitle {
    InstalledTitle { title: TitleId::parse(id).unwrap(), name: String::new(), size_bytes: size }
}

#[test]
fn totals_and_largest() {
    let inventory = Inventory::new(vec![entry("CUSA00001", 10), entry("CUSA00002", 30)]);
    assert_eq!(inventory.len(), 2);
    assert_eq!(inventory.total_bytes(), 40);
    assert_eq!(inventory.largest().unwrap().title.to_string(), "CUSA00002");
    assert_eq!(inventory.by_size_desc()[0].size_bytes, 30);
    assert!(inventory.find(&TitleId::parse("CUSA00001").unwrap()).is_some());
}
