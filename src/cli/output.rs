//! Tiny output formatting helpers for the CLI.

/// Format one `key=value` pair, quoting the value when it has spaces.
#[must_use]
pub fn key_value(key: &str, value: &str) -> String {
    if value.contains(char::is_whitespace) {
        format!("{key}={value:?}")
    } else {
        format!("{key}={value}")
    }
}

/// Join `key=value` pairs with single spaces.
#[must_use]
pub fn key_values(pairs: &[(&str, &str)]) -> String {
    pairs.iter().map(|(key, value)| key_value(key, value)).collect::<Vec<_>>().join(" ")
}
