//! Slug generation and whitespace normalisation.

/// Lowercase ASCII slug: `My Game: GOTY!` becomes `my-game-goty`.
///
/// Non-ASCII letters are dropped (no transliteration table), runs of
/// separators collapse into one `-`, and edge dashes are trimmed.
#[must_use]
pub fn slugify(raw: &str) -> String {
    let mut slug = String::with_capacity(raw.len());
    let mut last_was_dash = true; // suppresses a leading dash
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
            last_was_dash = false;
        } else if !last_was_dash {
            slug.push('-');
            last_was_dash = true;
        }
    }
    slug.trim_end_matches('-').to_owned()
}

/// Collapse every whitespace run into one space and trim the ends.
#[must_use]
pub fn normalize_whitespace(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::{normalize_whitespace, slugify};

    #[test]
    fn slugifies_names() {
        assert_eq!(slugify("My Game: GOTY!"), "my-game-goty");
        assert_eq!(slugify("  --Already--Slugged--  "), "already-slugged");
        assert_eq!(slugify("!!!"), "");
    }

    #[test]
    fn normalises_whitespace() {
        assert_eq!(normalize_whitespace("  a \t b\n c "), "a b c");
    }
}
