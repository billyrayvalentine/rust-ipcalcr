use std::net::Ipv4Addr;

#[derive(Debug, Copy, Clone)]
pub struct Cidr {
    pub address: Ipv4Addr,
    pub mask_size: u8,
    mask_bits: u32,
}

impl Cidr {
    pub fn new(cidr: &str) -> Result<Cidr, String> {
        let cidr_split: Vec<&str> = cidr.splitn(2, "/").collect();

        if cidr_split.len() != 2 {
            return Err("Invalid CIDR".to_string());
        }

        let mask_result = cidr_split[1].parse::<u8>();

        match mask_result {
            Ok(mask_size) => {
                if !(1..=32).contains(&mask_size) {
                    return Err("Invalid mask size".to_string());
                }
            }
            Err(_) => return Err("Mask is not valid".to_string()),
        }

        let mask_size = mask_result.unwrap();

        let address_result = cidr_split[0].parse::<Ipv4Addr>();

        if cidr_split[0].parse::<Ipv4Addr>().is_err() {
            return Err("Invalid Address in CIDR".to_string());
        }

        let address = address_result.unwrap();
        let mask_bits = 0xFFFFFFFF << (32 - mask_size);

        Ok(Cidr {
            address,
            mask_size,
            mask_bits,
        })
    }

    pub fn network_address(self) -> Ipv4Addr {
        Ipv4Addr::from_bits(self.address.to_bits() & self.mask_bits)
    }

    pub fn network_mask(self) -> Ipv4Addr {
        Ipv4Addr::from_bits(self.mask_bits)
    }

    pub fn host_min(self) -> Option<Ipv4Addr> {
        match self.mask_size {
            1..=30 => Some(Ipv4Addr::from_bits(
                (self.address.to_bits() & self.mask_bits) + 1,
            )),
            31 => Some(Ipv4Addr::from_bits(self.address.to_bits() & self.mask_bits)),
            _ => None,
        }
    }

    pub fn host_max(self) -> Option<Ipv4Addr> {
        match self.mask_size {
            1..=30 => Some(Ipv4Addr::from_bits(
                (self.address.to_bits() | !self.mask_bits) - 1,
            )),
            31 => Some(Ipv4Addr::from_bits(
                self.address.to_bits() | !self.mask_bits,
            )),
            _ => None,
        }
    }

    pub fn broadcast(self) -> Option<Ipv4Addr> {
        match self.mask_size {
            1..=30 => Some(Ipv4Addr::from_bits(
                self.address.to_bits() | !self.mask_bits,
            )),
            _ => None,
        }
    }

    pub fn hosts(self) -> u32 {
        match self.mask_size {
            1..=30 => 2_u32.pow((32 - self.mask_size).into()) - 2,
            31 => 2,                          // rfc3021 p2p link
            32 => 1,                          // host route
            _ => panic!("Invalid mask size"), // Should never have got here
        }
    }
}
