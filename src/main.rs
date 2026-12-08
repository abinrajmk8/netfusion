mod network_discovery;
mod network_monitor;

fn main() -> std::io::Result<()> {
    network_discovery::discover_interfaces();
    let bytes = network_monitor::read_rx_bytes("wlp0s20f3")?;
    println!("Received bytes: {}", bytes);

    Ok(())
}
