//! Tests for `ps4rs::core::log`, moved out of `src/`.

use ps4rs::core::log::{count_at_least, parse_line, Level};

#[test]
fn parses_tagged_and_plain_lines() {
    let line = parse_line("[WARN] low disk space").unwrap();
    assert_eq!(line.level, Level::Warn);
    assert_eq!(line.message, "low disk space");
    assert_eq!(parse_line("hello").unwrap().level, Level::Info);
    assert!(parse_line("[NOPE] x").is_err());
}

#[test]
fn counts_severe_lines() {
    let text = "[INFO] ok\n[WARN] hmm\n[ERROR] boom\nplain\n";
    assert_eq!(count_at_least(text, Level::Warn), 2);
}
