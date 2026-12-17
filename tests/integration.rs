//! End-to-end checks across core modules.

use ps4rs::core::config::Config;
use ps4rs::core::firmware::Firmware;
use ps4rs::core::save::Manifest;
use ps4rs::core::title::TitleId;
use ps4rs::core::trophy::{Grade, Trophy, TrophyList};

#[test]
fn backup_flow_with_title_and_config() {
    let title = TitleId::parse("CUSA12345").unwrap();
    let config = Config::parse("host = \"192.168.1.50\"\nport = 8080\n").unwrap();
    assert!(Firmware::parse("9.00").unwrap() < Firmware::parse("11.00").unwrap());

    let root = std::env::temp_dir().join(format!("ps4rs-it-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let save_dir = root.join(title.to_string()).join(&config.profile);
    std::fs::create_dir_all(&save_dir).unwrap();
    std::fs::write(save_dir.join("save.bin"), b"progress").unwrap();

    let manifest = Manifest::create(&root).unwrap();
    let restored = Manifest::from_text(&manifest.to_text()).unwrap();
    assert_eq!(manifest, restored);
    assert_eq!(restored.verify(&root).unwrap(), Vec::<String>::new());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn trophy_platinum_flow() {
    let list = TrophyList {
        trophies: vec![Trophy { name: "Platinum".into(), grade: Grade::Platinum, earned: true }],
    };
    assert!(list.has_platinum());
    assert_eq!(list.completion_percent(), 100);
}
