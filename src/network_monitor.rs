use std::fs;

pub fn read_bytes(interface: &str, statistics: &str) -> std::io::Result<u64> {
    let path = format!(
        "/sys/class/net/{}/statistics/{}",
        interface, statistics
    );

    let content = fs::read_to_string(path)?;

    content.trim().parse::<u64>().map_err(std::io::Error::other)
}
