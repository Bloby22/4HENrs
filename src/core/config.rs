//! Tiny `ps4rs.toml` config: a flat `key = "value"` subset of TOML.

use crate::core::error::{Error, Result};
use std::collections::BTreeMap;
use std::net::SocketAddr;

/// User configuration for talking to their own console on the LAN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Console host name or IP address.
    pub host: String,
    /// Port of the service to probe.
    pub port: u16,
    /// Local profile name used in backup paths.
    pub profile: String,
    /// Any extra keys, kept verbatim.
    pub extra: BTreeMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: "192.168.1.100".into(),
            port: 8080,
            profile: "default".into(),
            extra: BTreeMap::new(),
        }
    }
}

impl Config {
    /// Parse the flat TOML subset. `#` starts a comment.
    pub fn parse(text: &str) -> Result<Self> {
        let mut config = Self::default();
        for (index, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(Error::InvalidFormat(format!(
                    "config line {} is not key = value",
                    index + 1
                )));
            };
            let key = key.trim();
            let value = value.trim().trim_matches('"');
            match key {
                "host" => value.clone_into(&mut config.host),
                "profile" => value.clone_into(&mut config.profile),
                "port" => {
                    config.port = value
                        .parse()
                        .map_err(|_| Error::InvalidFormat(format!("bad port {value:?}")))?;
                }
                other => {
                    config.extra.insert(other.to_owned(), value.to_owned());
                }
            }
        }
        Ok(config)
    }

    /// Serialise back to the flat TOML subset.
    #[must_use]
    pub fn to_text(&self) -> String {
        use std::fmt::Write as _;
        let mut out = format!(
            "# ps4rs config\nhost = \"{}\"\nport = {}\nprofile = \"{}\"\n",
            self.host, self.port, self.profile
        );
        for (key, value) in &self.extra {
            let _ = writeln!(out, "{key} = \"{value}\"");
        }
        out
    }

    /// Resolve `host:port` if the host is already an IP address.
    pub fn socket_addr(&self) -> Result<SocketAddr> {
        format!("{}:{}", self.host, self.port)
            .parse()
            .map_err(|_| Error::InvalidFormat(format!("host {:?} is not an IP address", self.host)))
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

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
}
