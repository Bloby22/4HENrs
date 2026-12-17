//! Character-safe truncation for terminal output.

/// Truncate `raw` to at most `max_chars` characters.
///
/// When truncation happens the last character is replaced with `…`, so the
/// result is still exactly `max_chars` characters long. `max_chars == 0`
/// yields an empty string.
#[must_use]
pub fn truncate_chars(raw: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if raw.chars().count() <= max_chars {
        return raw.to_owned();
    }
    let mut out: String = raw.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::truncate_chars;

    #[test]
    fn truncates_on_char_boundaries() {
        assert_eq!(truncate_chars("hello", 10), "hello");
        assert_eq!(truncate_chars("hello world", 5), "hell…");
        assert_eq!(truncate_chars("čau světe", 4), "čau…");
        assert_eq!(truncate_chars("hello", 0), "");
    }
}
