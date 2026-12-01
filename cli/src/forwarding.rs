use fuze::tr as trf;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const HOST_GATEWAY: &str = "10.0.2.2:9";
const POLL_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Service {
    address: IpAddr,
    inode: u64,
}

fn listeners(table: &str, ipv6: bool) -> BTreeMap<u16, Service> {
    table
        .lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.get(3) != Some(&"0A") {
                return None;
            }
            let (address, port) = fields.get(1)?.split_once(':')?;
            let port = u16::from_str_radix(port, 16)
                .ok()
                .filter(|port| *port >= 1024)?;
            let address = if ipv6 {
                let mut bytes = [0; 16];
                for (index, word) in bytes.chunks_mut(4).enumerate() {
                    word.copy_from_slice(
                        &u32::from_str_radix(address.get(index * 8..index * 8 + 8)?, 16)
                            .ok()?
                            .to_le_bytes(),
                    );
                }
                IpAddr::V6(Ipv6Addr::from(bytes))
            } else {
                IpAddr::V4(Ipv4Addr::from(
                    u32::from_str_radix(address, 16).ok()?.to_le_bytes(),
                ))
            };
            Some((
                port,
                Service {
                    address,
                    inode: fields.get(9)?.parse().ok()?,
                },
            ))
        })
        .fold(BTreeMap::new(), |mut ports, (port, service)| {
            let previous = ports.get(&port).copied();
            if previous.is_none_or(|old: Service| !old.address.is_loopback()) {
                ports.insert(port, service);
            }
            ports
        })
}

struct Relay(Arc<AtomicBool>);

impl Drop for Relay {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

fn relay(address: SocketAddr, target: SocketAddr) -> io::Result<Relay> {
    let listener = TcpListener::bind(address)?;
    listener.set_nonblocking(true)?;
    let running = Arc::new(AtomicBool::new(true));
    let active = running.clone();
    std::thread::spawn(move || {
        while active.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut incoming, _)) => {
                    std::thread::spawn(move || {
                        let Ok(mut outgoing) = TcpStream::connect_timeout(&target, POLL_INTERVAL)
                        else {
                            return;
                        };
                        let (Ok(mut reader), Ok(mut writer)) =
                            (incoming.try_clone(), outgoing.try_clone())
                        else {
                            return;
                        };
                        std::thread::spawn(move || {
                            let _ = io::copy(&mut reader, &mut writer);
                            let _ = writer.shutdown(std::net::Shutdown::Write);
                        });
                        let _ = io::copy(&mut outgoing, &mut incoming);
                        let _ = incoming.shutdown(std::net::Shutdown::Write);
                    });
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(50))
                }
                Err(error) => {
                    eprintln!("{}", trf!("fuze: service relay: {error}", error));
                    break;
                }
            }
        }
    });
    Ok(Relay(running))
}

fn share(guest: SocketAddr, address: IpAddr) -> io::Result<Option<Relay>> {
    let target = if address.is_unspecified() {
        IpAddr::V6(Ipv6Addr::LOCALHOST)
    } else {
        address
    };
    match relay(guest, SocketAddr::new(target, guest.port())) {
        Ok(relay) => Ok(Some(relay)),
        // A dual-stack IPv6 listener already serves the guest's IPv4 address.
        Err(error)
            if address == IpAddr::V6(Ipv6Addr::UNSPECIFIED)
                && error.kind() == io::ErrorKind::AddrInUse =>
        {
            TcpStream::connect_timeout(&guest, POLL_INTERVAL)?;
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

pub fn watch() -> io::Result<()> {
    let route = UdpSocket::bind("0.0.0.0:0")?;
    route.connect(HOST_GATEWAY)?;
    let guest = route.local_addr()?.ip();
    let mut relays: BTreeMap<u16, (Service, Option<Relay>)> = BTreeMap::new();
    loop {
        let mut services = listeners(&std::fs::read_to_string("/proc/net/tcp6")?, true);
        let v4 = listeners(&std::fs::read_to_string("/proc/net/tcp")?, false);
        // Our relay is bound to the guest address; only the original loopback listener announces it.
        for (port, service) in v4 {
            if service.address != guest || !relays.contains_key(&port) {
                services.insert(port, service);
            }
        }
        relays.retain(|port, (target, _)| services.get(port) == Some(target));
        let mut available = BTreeSet::new();
        let mut errors = Vec::new();
        for (port, service) in services {
            let address = service.address;
            if address == guest || address == IpAddr::V4(Ipv4Addr::UNSPECIFIED) {
                available.insert(port);
            } else if address.is_loopback() || address == IpAddr::V6(Ipv6Addr::UNSPECIFIED) {
                if let std::collections::btree_map::Entry::Vacant(entry) = relays.entry(port) {
                    match share(SocketAddr::new(guest, port), address) {
                        Ok(relay) => {
                            entry.insert((service, relay));
                        }
                        Err(error) => {
                            errors.push(format!("{port}: {error}"));
                            continue;
                        }
                    }
                }
                available.insert(port);
            }
        }
        let mut output = std::io::stdout().lock();
        writeln!(
            output,
            "{}",
            serde_json::json!({"services": available, "sharingError": errors.join("; ")})
        )?;
        output.flush()?;
        drop(output);
        std::thread::sleep(POLL_INTERVAL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_dual_stack_without_a_conflicting_relay() {
        let original = TcpListener::bind("[::]:0").unwrap();
        let guest = SocketAddr::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            original.local_addr().unwrap().port(),
        );
        assert!(
            share(guest, IpAddr::V6(Ipv6Addr::UNSPECIFIED))
                .unwrap()
                .is_none()
        );
        assert!(original.accept().is_ok());
    }

    #[test]
    fn discovers_only_listening_non_privileged_services() {
        let table = "header\n0: 0100007F:0BB8 00000000:0000 0A 0:0 00:0 0 1000 0 42\n1: 00000000:0016 00000000:0000 0A 0:0 00:0 0 1000 0 42\n2: 00000000:1F90 00000000:0000 01 0:0 00:0 0 1000 0 43\n";
        assert_eq!(
            listeners(table, false),
            BTreeMap::from([(
                3000,
                Service {
                    address: IpAddr::V4(Ipv4Addr::LOCALHOST),
                    inode: 42
                }
            )])
        );
        let table = "header\n0: 00000000000000000000000001000000:0BB8 00000000000000000000000000000000:0000 0A 0:0 00:0 0 1000 0 42\n";
        assert_eq!(
            listeners(table, true),
            BTreeMap::from([(
                3000,
                Service {
                    address: IpAddr::V6(Ipv6Addr::LOCALHOST),
                    inode: 42
                }
            )])
        );
    }

    #[test]
    fn relays_loopback_services_and_releases_the_listener() {
        use std::io::{Read, Write};
        let original = TcpListener::bind("127.0.0.1:0").unwrap();
        let target = original.local_addr().unwrap();
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = socket.local_addr().unwrap();
        drop(socket);
        let forwarding = relay(address, target).unwrap();
        std::thread::spawn(move || {
            let (mut stream, _) = original.accept().unwrap();
            let mut bytes = [0; 5];
            stream.read_exact(&mut bytes).unwrap();
            stream.write_all(&bytes).unwrap();
        });
        let mut stream = TcpStream::connect(address).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        stream.write_all(b"hello").unwrap();
        let mut bytes = [0; 5];
        stream.read_exact(&mut bytes).unwrap();
        assert_eq!(&bytes, b"hello");
        drop(forwarding);
        std::thread::sleep(Duration::from_millis(100));
        assert!(TcpListener::bind(address).is_ok());
    }
}
