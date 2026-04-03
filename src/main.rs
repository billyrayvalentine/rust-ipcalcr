use ipcalcr::Cidr;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    fn print_usage() {
        println!("Usage: ipcalcr <cidr>");
    }

    if args.len() != 2 {
        print_usage();
        process::exit(1);
    }

    if &args[1] == "-h" {
        print_usage();
        process::exit(0);
    }

    let cidr = Cidr::new(&args[1]).unwrap_or_else(|e| {
        eprintln!("{}", e);
        process::exit(1);
    });

    println!("Address:\t {}", cidr.address);
    println!("Netmask:\t {}", cidr.network_mask());
    println!("=>");
    println!("Network:\t {}", cidr.network_address());

    if let Some(host_min) = cidr.host_min() {
        println!("HostMin:\t {}", host_min);
    }

    if let Some(host_max) = cidr.host_max() {
        println!("HostMax:\t {}", host_max);
    }

    if let Some(broadcast) = cidr.broadcast() {
        println!("Broadcast:\t {}", broadcast);
    }

    println!("Hosts/Net:\t {}", cidr.hosts());

    process::exit(0);
}
