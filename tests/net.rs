//! Tests for `ps4rs::net`, moved out of `src/`.

use ps4rs::net::{is_local_address, probe_addr};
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
