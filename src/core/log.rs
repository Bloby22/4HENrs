//! Parsing of simple `[LEVEL] message` log lines from homebrew tools.

use crate::core::error::{Error, Result};

/// Log severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Debug output.
    Debug,
    /// Normal information.
    Info,
    /// Something looks off.
    Warn,
    /// Something failed.
    Error,
}

impl Level {
    /// Parse a level name, case-insensitively.
    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "DEBUG" => Ok(Self::Debug),
            "INFO" => Ok(Self::Info),
            "WARN" | "WARNING" => Ok(Self::Warn),
            "ERROR" => Ok(Self::Error),
            other => Err(Error::InvalidFormat(format!("unknown log level {other:?}"))),
        }
    }

    /// Uppercase display name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Debug => "DEBUG",
            Self::Info => "INFO",
            Self::Warn => "WARN",
            Self::Error => "ERROR",
        }
    }
}

/// One parsed log line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLine {
    /// Severity.
    pub level: Level,
    /// Message text after the level tag.
    pub message: String,
}

/// Parse `[LEVEL] message`. Lines without a tag are treated as info.
pub fn parse_line(line: &str) -> Result<LogLine> {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix('[') {
        if let Some((tag, message)) = rest.split_once(']') {
            return Ok(LogLine { level: Level::parse(tag)?, message: message.trim().to_owned() });
        }
    }
    Ok(LogLine { level: Level::Info, message: line.to_owned() })
}

/// Count lines at or above `min_level` in a whole log text.
#[must_use]
pub fn count_at_least(text: &str, min_level: Level) -> usize {
    text.lines()
        .filter_map(|line| parse_line(line).ok())
        .filter(|line| line.level >= min_level)
        .count()
}

#[cfg(test)]
mod tests {
    use super::{count_at_least, parse_line, Level};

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
}
