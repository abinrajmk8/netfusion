mod network_discovery;
mod network_monitor;

fn main() -> std::io::Result<()> {
    let interfaces = network_discovery::discover_interfaces()?;

    for interface in interfaces {
        println!("{:#?}", interface);

        let bytes = network_monitor::read_rx_bytes(&interface.name)?;
        println!("Received bytes: {}", bytes);
    }

    Ok(())
}
