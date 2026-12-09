use std::{net::IpAddr, path::Path};

use getifaddrs::{InterfaceFlags, Interfaces, getifaddrs};

#[derive(Debug)]
pub struct NetworkInterface {
    pub name: String,
    pub index: u32,
    pub ip_addresses: Vec<IpAddr>,
}

pub fn discover_interfaces() -> std::io::Result<Vec<NetworkInterface>> {
    let interfaces = getifaddrs().unwrap().collect::<Interfaces>();
    let mut result = Vec::new();

    for (index, interface) in interfaces {
        if !interface.flags.contains(InterfaceFlags::UP) {
            continue;
        }
        if !interface.flags.contains(InterfaceFlags::RUNNING) {
            continue;
        }
        if interface.flags.contains(InterfaceFlags::LOOPBACK) {
            continue;
        }
        if !is_physical_interface(&interface.name) {
            continue;
        }

        let mut ip_addresses = Vec::new();
        for address in interface.address.iter().flatten() {
            if let Some(ip) = address.ip_addr() {
                ip_addresses.push(ip);
            }
        }
        result.push(NetworkInterface {
            name: interface.name,
            index,
            ip_addresses,
        });
    }

    Ok(result)
}

fn is_physical_interface(name: &str) -> bool {
    let path = format!(
        "/sys/class/net/{}/device",
        name
    );

    Path::new(&path).exists()
}
