//! Tests for `ps4rs::core::config`, moved out of `src/`.

use ps4rs::core::config::Config;

#[test]
fn parses_and_round_trips() {
    let text =
        "# comment\nhost = \"10.0.0.5\"\nport = 9000\nprofile = \"michal\"\ntheme = \"dark\"\n";
    let config = Config::parse(text).unwrap();
    assert_eq!(config.host, "10.0.0.5");
    assert_eq!(config.port, 9000);
    assert_eq!(config.extra["theme"], "dark");
    assert_eq!(Config::parse(&config.to_text()).unwrap(), config);
    assert_eq!(config.socket_addr().unwrap().port(), 9000);
}

#[test]
fn rejects_bad_lines() {
    assert!(Config::parse("host 10.0.0.5").is_err());
    assert!(Config::parse("port = \"abc\"").is_err());
}
