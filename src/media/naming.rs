//! Deterministic file names for exported screenshots and captures.

use crate::core::title::TitleId;
use crate::text::slug::slugify;

/// Build `CUSA12345_game-name_20261217-213000.png`-style names.
///
/// `stamp` is a `YYYYMMDD-HHMMSS` string (see [`crate::time::stamp`]);
/// the game name is slugified so the result is safe on any filesystem.
#[must_use]
pub fn screenshot_name(title: &TitleId, game_name: &str, stamp: &str) -> String {
    let slug = slugify(game_name);
    if slug.is_empty() {
        format!("{title}_{stamp}.png")
    } else {
        format!("{title}_{slug}_{stamp}.png")
    }
}

/// Build a capture (video) name with the given extension, e.g. `mp4`.
#[must_use]
pub fn capture_name(title: &TitleId, game_name: &str, stamp: &str, extension: &str) -> String {
    let ext = extension.trim_start_matches('.').to_ascii_lowercase();
    let slug = slugify(game_name);
    if slug.is_empty() {
        format!("{title}_{stamp}.{ext}")
    } else {
        format!("{title}_{slug}_{stamp}.{ext}")
    }
}
