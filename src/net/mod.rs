//! LAN helpers for ps4rs: probe a service on the user's own console.
//!
//! This module only opens a TCP connection, optionally reads a short banner
//! and closes again. It never sends payloads or commands.
pub mod discovery;

use crate::core::error::{Error, Result};
use std::io::Read;
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Default probe timeout.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(3);
/// Maximum banner bytes read from a probed service.
pub const MAX_BANNER: usize = 256;

/// Result of probing one service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeResult {
    /// Address that answered.
    pub addr: SocketAddr,
    /// Banner text the service sent first, if any (lossy UTF-8, trimmed).
    pub banner: String,
}

/// Whether an IP address belongs to a private / loopback range, i.e. the
/// user's own LAN rather than the public internet.
#[must_use]
pub fn is_local_address(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_private() || v4.is_loopback() || v4.is_link_local(),
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_unique_local() || v6.is_unicast_link_local(),
    }
}

/// Parse `host:port` into a socket address (DNS names are resolved).
pub fn resolve(target: &str) -> Result<SocketAddr> {
    target
        .to_socket_addrs()
        .map_err(Error::Io)?
        .next()
        .ok_or_else(|| Error::InvalidFormat(format!("cannot resolve {target:?}")))
}

/// Connect to `target`, read an optional banner and disconnect.
pub fn probe(target: &str, timeout: Duration) -> Result<ProbeResult> {
    let addr = resolve(target)?;
    probe_addr(addr, timeout)
}

/// Connect to a resolved address, read an optional banner and disconnect.
pub fn probe_addr(addr: SocketAddr, timeout: Duration) -> Result<ProbeResult> {
    let mut stream = TcpStream::connect_timeout(&addr, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    let mut buf = [0_u8; MAX_BANNER];
    // Many services send nothing until spoken to; a timeout here simply
    // means "connected, no banner".
    let read = stream.read(&mut buf).unwrap_or(0);
    let banner = String::from_utf8_lossy(&buf[..read]).trim().to_owned();
    Ok(ProbeResult { addr, banner })
}
