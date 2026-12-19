use std::{
    net::{TcpStream, ToSocketAddrs},
    thread,
    time::Duration,
};

const PORTS: [u16; 12] = [21, 22, 25, 53, 80, 110, 143, 443, 445, 587, 8080, 8443];

pub fn scan(domain: &str) -> Result<Vec<(u16, bool)>, String> {
    let addresses: Vec<_> = (domain, 0)
        .to_socket_addrs()
        .map_err(|e| format!("DNS resolution failed: {e}"))?
        .collect();
    if addresses.is_empty() {
        return Err("No target addresses resolved".into());
    }
    let mut results = Vec::new();
    for port in PORTS {
        let mut open = false;
        for address in &addresses {
            let endpoint = std::net::SocketAddr::new(address.ip(), port);
            if TcpStream::connect_timeout(&endpoint, Duration::from_millis(900)).is_ok() {
                open = true;
                break;
            }
        }
        results.push((port, open));
        thread::sleep(Duration::from_millis(200));
    }
    Ok(results)
}
