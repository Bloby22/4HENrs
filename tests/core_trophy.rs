//! Tests for `ps4rs::core::trophy`, moved out of `src/`.

use ps4rs::core::trophy::{Grade, Trophy, TrophyList};

#[test]
fn completion_and_points() {
    let list = TrophyList {
        trophies: vec![
            Trophy { name: "Start".into(), grade: Grade::Bronze, earned: true },
            Trophy { name: "Half".into(), grade: Grade::Silver, earned: true },
            Trophy { name: "End".into(), grade: Grade::Gold, earned: false },
            Trophy { name: "Plat".into(), grade: Grade::Platinum, earned: false },
        ],
    };
    assert_eq!(list.completion_percent(), 50);
    assert_eq!(list.earned_points(), 45);
    assert!(!list.has_platinum());
    assert_eq!(Grade::parse("GOLD").unwrap(), Grade::Gold);
    assert!(Grade::parse("diamond").is_err());
}
