use std::path::Path;

use getifaddrs::{Address, InterfaceFlags, Interfaces, getifaddrs};

pub fn discover_interfaces() {
    let interfaces = getifaddrs().unwrap().collect::<Interfaces>();

    for (index, interface) in interfaces {
        if !interface.flags.contains(InterfaceFlags::UP){
          continue;
        }
        if !interface.flags.contains(InterfaceFlags::RUNNING){
          continue;
        }
        if interface.flags.contains(InterfaceFlags::LOOPBACK){
          continue;
        }
        if !is_physical_interface(&interface.name){
          continue;
        }
        println!("Interface: {}", interface.name);
        println!("  Flags : {:?}", interface.flags);
        for address in interface.address.iter().flatten(){
            match address{
                Address::V4(..) | Address::V6(..) => {
                    println!("  IP{:?}: {:?}",address.family(), address.ip_addr().unwrap());
                    if let Some(netmask) = address.netmask() {
                        println!("      Netmask: {}",netmask)
                    }
                    #[cfg(not(windows))]
                    if let Some(associated_address) = address.associated_address() {
                        println!("      Associated: {}", associated_address);
                    }
                }
                Address::Mac(addr)=>{
                    println!(
                        "   Ether: {}",
                        addr.iter().map(|b| format!("{:02x}",b)).collect::<Vec<_>>().join(":")
                    )
                }
            }
        }
        println!("  Index: {}",index);
        println!()
    }


}

fn is_physical_interface(name: &str) -> bool {
  let path = format!("/sys/class/net/{}/device",name);

  Path::new(&path).exists()
}
