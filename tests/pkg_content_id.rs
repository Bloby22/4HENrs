//! Tests for `ps4rs::pkg::content_id`, moved out of `src/`.

use ps4rs::pkg::content_id::{normalise_label, ContentId};

#[test]
fn builds_and_parses_round_trip() {
    let title = ps4rs::core::title::TitleId::parse("cusa12345").unwrap();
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
    let title = ps4rs::core::title::TitleId::parse("CUSA12345").unwrap();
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
