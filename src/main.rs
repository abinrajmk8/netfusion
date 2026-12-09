mod network_discovery;
mod network_monitor;

fn main() -> std::io::Result<()> {
    let interfaces = network_discovery::discover_interfaces()?;

    for interface in interfaces {
        let rx = network_monitor::read_bytes(
            &interface.name,
            "rx_bytes",
        )?;

        let tx = network_monitor::read_bytes(
            &interface.name,
            "tx_bytes",
        )?;

        println!("{:#?}", interface);
        println!("Received bytes: {}", rx);
        println!(
            "Transmitted bytes: {}",
            tx
        );
    }

    Ok(())
}
