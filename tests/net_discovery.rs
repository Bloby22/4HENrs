//! Tests for `ps4rs::net::discovery`, moved out of `src/`.

use ps4rs::net::discovery::{candidate_targets, parse_lan_base, subnet_hosts, KNOWN_PORTS};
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
