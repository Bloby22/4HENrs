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

#[cfg(test)]
mod tests {
    use super::{key_value, key_values};

    #[test]
    fn formats_pairs() {
        assert_eq!(key_value("title", "CUSA12345"), "title=CUSA12345");
        assert_eq!(key_value("name", "my game"), "name=\"my game\"");
        assert_eq!(key_values(&[("a", "1"), ("b", "2")]), "a=1 b=2");
    }
}
