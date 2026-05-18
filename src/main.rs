use ipcalcr::Cidr;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    fn print_usage() {
        println!("ipcalcr 0.10.0 <github.com/billyrayvalentine/rust-ipcalcr>");
        println!("Usage: ipcalcr cidr");
        println!("Usage: ipcalcr ipvaddress in cidr");
        println!("Usage: ipcalcr ipvaddress in -f file_of_cidrs_one_per_line");
    }

    match args.len() {
        1 => {
            print_usage();
            process::exit(1);
        }
        2 => {
            if &args[1] == "-h" || &args[1] == "-v" {
                print_usage();
                process::exit(0);
            } else {
                run_with_single_arg(&args[1]);
            }
        }
        4 => {
            if &args[2] != "in" {
                print_usage();
                process::exit(1);
            }
            if &args[3] == "-f" {
                print_usage();
                process::exit(1);
            } else {
                run_with_in_arg(&args[1], &args[3]);
            }
        }
        5 => {
            if &args[2] != "in" || &args[3] != "-f" {
                print_usage();
                process::exit(1);
            } else {
                run_with_in_arg_from_file(&args[1], &args[4]);
            }
        }
        _ => {
            print_usage();
            process::exit(1);
        }
    }
}

fn run_with_single_arg(arg: &str) {
    let cidr = Cidr::new(arg).unwrap_or_else(|e| {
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

fn run_with_in_arg(arg1: &str, arg2: &str) {
    // Get the network mask from the cidr arg and stick it on the the end of the network arg to make a valid cidr
    let b = Cidr::new(arg2).unwrap_or_else(|e| {
        eprintln!("{}", e);
        process::exit(1);
    });

    let arg1_to_cidr = format!("{}/{}", arg1, b.mask_size);
    let a = Cidr::new(&arg1_to_cidr).unwrap_or_else(|e| {
        eprintln!("{}", e);
        process::exit(1);
    });

    match a.network_address() == b.network_address() {
        true => {
            println!("true");
            process::exit(0);
        }
        false => {
            println!("false");
            process::exit(0);
        }
    }
}

fn run_with_in_arg_from_file(arg1: &str, path: &str) {
    // Stop on first match
    let file = File::open(path).unwrap_or_else(|_| {
        eprintln!("Couldn't open file {}", path);
        process::exit(1);
    });

    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.expect("Could open line in file");

        let b = Cidr::new(&line).unwrap_or_else(|e| {
            eprintln!("{} \"{}\" in file", e, line);
            process::exit(1);
        });

        let arg1_to_cidr = format!("{}/{}", arg1, b.mask_size);
        let a = Cidr::new(&arg1_to_cidr).unwrap_or_else(|e| {
            eprintln!("{}", e);
            process::exit(1);
        });

        if a.network_address() == b.network_address() {
            println!(
                "{} is in {}/{}",
                a.address,
                b.network_address(),
                b.mask_size
            );
            process::exit(0);
        }
    }
    process::exit(0);
}
