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

#[cfg(test)]
mod tests {
    use super::{is_local_address, probe_addr};
    use std::io::Write;
    use std::net::{IpAddr, TcpListener};
    use std::time::Duration;

    #[test]
    fn recognises_local_addresses() {
        assert!(is_local_address("192.168.1.100".parse::<IpAddr>().unwrap()));
        assert!(is_local_address("127.0.0.1".parse::<IpAddr>().unwrap()));
        assert!(!is_local_address("8.8.8.8".parse::<IpAddr>().unwrap()));
    }

    #[test]
    fn probes_a_local_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let _ = stream.write_all(b"ps4rs test service\n");
            }
        });
        let result = probe_addr(addr, Duration::from_secs(2)).unwrap();
        assert_eq!(result.addr, addr);
        assert_eq!(result.banner, "ps4rs test service");
        server.join().unwrap();
    }
}
