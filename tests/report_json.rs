//! Tests for `ps4rs::report::json`, moved out of `src/`.

use ps4rs::core::trophy::{Grade, Trophy, TrophyList};
use ps4rs::report::json::TrophyReport;

#[test]
fn json_round_trip() {
    let list = TrophyList {
        trophies: vec![
            Trophy { name: "Start".into(), grade: Grade::Bronze, earned: true },
            Trophy { name: "Plat".into(), grade: Grade::Platinum, earned: false },
        ],
    };
    let report = TrophyReport::from_list("CUSA12345", &list);
    assert_eq!(report.completion_percent, 50);
    let json = report.to_json().unwrap();
    assert!(json.contains("\"title_id\": \"CUSA12345\""));
    let restored = TrophyReport::from_json(&json).unwrap();
    assert_eq!(restored, report);
    assert_eq!(restored.to_list().unwrap(), list);
    assert!(TrophyReport::from_json("not json").is_err());
}
