//! Content IDs for packages built by 4HEN-RS.
//!
//! A content ID is the 36-character identifier stored in the plaintext PKG
//! header, for example `EP0001-CUSA12345_00-HOMEBREW00000000`. It is made of
//! a publisher code, the title ID, a fixed `00` segment and a 16-character
//! label. Validating it strictly here means a typo is caught while packaging
//! instead of after the package has been copied somewhere else.

use crate::core::error::{Error, Result};
use crate::core::title::TitleId;
use std::fmt;

/// Exact length of a content ID, in bytes.
pub const CONTENT_ID_LEN: usize = 36;
/// Exact length of the trailing label segment.
pub const LABEL_LEN: usize = 16;
/// Publisher code used when the caller does not supply one.
pub const DEFAULT_PUBLISHER: &str = "EP0001";

/// A validated content ID.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContentId(String);

impl ContentId {
    /// Build a content ID from its parts.
    ///
    /// `publisher` must look like `EP0001` (two uppercase letters and four
    /// digits). `label` is upper-cased, restricted to ASCII letters, digits
    /// and `_`, truncated to 16 characters and padded with `0` on the right,
    /// so a human title such as `"My Homebrew!"` becomes a stable label.
    pub fn new(publisher: &str, title_id: &TitleId, label: &str) -> Result<Self> {
        let publisher = publisher.trim().to_ascii_uppercase();
        let bytes = publisher.as_bytes();
        let valid_publisher = bytes.len() == 6
            && bytes[..2].iter().all(u8::is_ascii_uppercase)
            && bytes[2..].iter().all(u8::is_ascii_digit);
        if !valid_publisher {
            return Err(Error::InvalidFormat(format!(
                "publisher {publisher:?} must look like EP0001"
            )));
        }
        let label = normalise_label(label);
        if label.trim_matches('0').is_empty() {
            return Err(Error::InvalidFormat(
                "content label must contain at least one letter or digit".into(),
            ));
        }
        Ok(Self(format!("{publisher}-{title_id}_00-{label}")))
    }

    /// Parse and validate a complete 36-character content ID.
    pub fn parse(raw: &str) -> Result<Self> {
        let raw = raw.trim();
        let bytes = raw.as_bytes();
        let valid = bytes.len() == CONTENT_ID_LEN
            && bytes[..2].iter().all(u8::is_ascii_uppercase)
            && bytes[2..6].iter().all(u8::is_ascii_digit)
            && bytes[6] == b'-'
            && bytes[7..11].iter().all(u8::is_ascii_uppercase)
            && bytes[11..16].iter().all(u8::is_ascii_digit)
            && &bytes[16..20] == b"_00-"
            && bytes[20..]
                .iter()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_');
        if valid {
            Ok(Self(raw.to_owned()))
        } else {
            Err(Error::InvalidFormat(format!(
                "content id {raw:?} must look like EP0001-CUSA12345_00-HOMEBREW00000000"
            )))
        }
    }

    /// Publisher segment, e.g. `EP0001`.
    #[must_use]
    pub fn publisher(&self) -> &str {
        &self.0[..6]
    }

    /// Title ID embedded in the content ID.
    #[must_use]
    pub fn title_id(&self) -> TitleId {
        // Both constructors validate this segment as a title ID.
        TitleId::from_validated(&self.0[7..16])
    }

    /// Trailing 16-character label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.0[20..]
    }

    /// The content ID as bytes, ready for the fixed-width header field.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl fmt::Display for ContentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Turn free-form text into a 16-character package label.
#[must_use]
pub fn normalise_label(raw: &str) -> String {
    let mut label: String = raw
        .chars()
        .filter_map(|c| {
            let upper = c.to_ascii_uppercase();
            if upper.is_ascii_alphanumeric() {
                Some(upper)
            } else if c == ' ' || c == '-' || c == '_' {
                Some('_')
            } else {
                None
            }
        })
        .take(LABEL_LEN)
        .collect();
    while label.len() < LABEL_LEN {
        label.push('0');
    }
    label
}

#[cfg(test)]
mod tests {
    use super::{normalise_label, ContentId};

    #[test]
    fn builds_and_parses_round_trip() {
        let title = crate::core::title::TitleId::parse("cusa12345").unwrap();
        let id = ContentId::new("ep0001", &title, "My Homebrew!").unwrap();
        assert_eq!(id.to_string(), "EP0001-CUSA12345_00-MY_HOMEBREW00000");
        assert_eq!(id.to_string().len(), 36);
        assert_eq!(ContentId::parse(&id.to_string()).unwrap(), id);
        assert_eq!(id.publisher(), "EP0001");
        assert_eq!(id.title_id().to_string(), "CUSA12345");
        assert_eq!(id.label(), "MY_HOMEBREW00000");
    }

    #[test]
    fn rejects_bad_parts() {
        let title = crate::core::title::TitleId::parse("CUSA12345").unwrap();
        assert!(ContentId::new("EP001", &title, "app").is_err());
        assert!(ContentId::new("E10001", &title, "app").is_err());
        assert!(ContentId::new("EP0001", &title, "!!!").is_err());
        assert!(ContentId::parse("EP0001-CUSA12345_00-SHORT").is_err());
        assert!(ContentId::parse("EP0001-CUSA12345_01-HOMEBREW00000000").is_err());
    }

    #[test]
    fn label_normalisation_is_stable() {
        assert_eq!(normalise_label("a very long homebrew title here"), "A_VERY_LONG_HOME");
        assert_eq!(normalise_label(""), "0000000000000000");
    }
}
