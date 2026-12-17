//! Tests for `ps4rs::media::naming`, moved out of `src/`.

use ps4rs::core::title::TitleId;
use ps4rs::media::naming::{capture_name, screenshot_name};

#[test]
fn builds_safe_names() {
    let title = TitleId::parse("CUSA12345").unwrap();
    assert_eq!(
        screenshot_name(&title, "My Game: GOTY!", "20261217-213000"),
        "CUSA12345_my-game-goty_20261217-213000.png"
    );
    assert_eq!(
        capture_name(&title, "", "20261217-213000", ".MP4"),
        "CUSA12345_20261217-213000.mp4"
    );
}
