//! LAN discovery helpers: candidate addresses on the user's own subnet.
//!
//! This only *lists* candidates. Probing stays explicit, one target at a
//! time, through [`super::probe`].

use crate::core::error::{Error, Result};
use std::net::{Ipv4Addr, SocketAddr};

/// Ports homebrew services commonly listen on (FTP, HTTP, debug bridges).
pub const KNOWN_PORTS: [u16; 4] = [21, 80, 8080, 9020];

/// Every host address in the `/24` containing `base`, excluding the
/// network and broadcast addresses: `192.168.1.7` yields `.1` … `.254`.
#[must_use]
pub fn subnet_hosts(base: Ipv4Addr) -> Vec<Ipv4Addr> {
    let [a, b, c, _] = base.octets();
    (1_u8..=254).map(|host| Ipv4Addr::new(a, b, c, host)).collect()
}

/// Candidate `host:port` targets for the `/24` containing `base`,
/// using [`KNOWN_PORTS`].
#[must_use]
pub fn candidate_targets(base: Ipv4Addr) -> Vec<SocketAddr> {
    subnet_hosts(base)
        .into_iter()
        .flat_map(|host| KNOWN_PORTS.iter().map(move |port| SocketAddr::from((host, *port))))
        .collect()
}

/// Parse an IPv4 address for discovery, rejecting non-private ranges so
/// candidate lists stay on the user's own LAN.
pub fn parse_lan_base(raw: &str) -> Result<Ipv4Addr> {
    let ip: Ipv4Addr = raw
        .trim()
        .parse()
        .map_err(|_| Error::InvalidFormat(format!("not an IPv4 address: {raw:?}")))?;
    if super::is_local_address(ip.into()) {
        Ok(ip)
    } else {
        Err(Error::InvalidFormat(format!("{ip} is not a private/LAN address")))
    }
}

#[cfg(test)]
mod tests {
    use super::{candidate_targets, parse_lan_base, subnet_hosts, KNOWN_PORTS};
    use std::net::Ipv4Addr;

    #[test]
    fn lists_subnet_hosts_and_targets() {
        let base = Ipv4Addr::new(192, 168, 1, 7);
        let hosts = subnet_hosts(base);
        assert_eq!(hosts.len(), 254);
        assert_eq!(hosts[0], Ipv4Addr::new(192, 168, 1, 1));
        assert_eq!(candidate_targets(base).len(), 254 * KNOWN_PORTS.len());
    }

    #[test]
    fn only_private_bases_are_accepted() {
        assert!(parse_lan_base("192.168.1.7").is_ok());
        assert!(parse_lan_base("10.0.0.5").is_ok());
        assert!(parse_lan_base("8.8.8.8").is_err());
        assert!(parse_lan_base("nope").is_err());
    }
}
