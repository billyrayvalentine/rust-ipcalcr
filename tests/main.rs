use ipcalcr::Cidr;

#[test]
fn validate_cidr_new_invalid_input_cidr() {
    let a = Cidr::new("1.2.3.4/33");
    assert_eq!(a.is_err(), true);

    let a = Cidr::new("1.2.3.4/0");
    assert_eq!(a.is_err(), true);

    let a = Cidr::new("1.2.3.4");
    assert_eq!(a.is_err(), true);

    let a = Cidr::new("1.2.3.4/");
    assert_eq!(a.is_err(), true);

    let a = Cidr::new("1.2.3.4/ ");
    assert_eq!(a.is_err(), true);

    let a = Cidr::new("/");
    assert_eq!(a.is_err(), true);

    let a = Cidr::new("A/B");
    assert_eq!(a.is_err(), true);

    let a = Cidr::new("A/32");
    assert_eq!(a.is_err(), true);
}

#[test]
fn validate_cidr_new_valid_input_cidr() {
    let a = Cidr::new("1.2.3.4/1");
    assert_eq!(a.is_err(), false);

    let a = Cidr::new("1.2.3.4/32");
    assert_eq!(a.is_err(), false);

    let a = Cidr::new("0.0.0.0/1");
    assert_eq!(a.is_err(), false);

    let a = Cidr::new("255.255.255.255/1");
    assert_eq!(a.is_err(), false);
}

#[test]
fn validate_slash_31_has_none_broadcast() {
    let a = Cidr::new("1.2.3.4/31").unwrap();
    assert_eq!(a.broadcast().is_none(), true);
}

#[test]
fn validate_slash_32_has_none_host_min() {
    let a = Cidr::new("1.2.3.4/32").unwrap();
    assert_eq!(a.host_min().is_none(), true);
}

#[test]
fn validate_slash_32_has_none_host_max() {
    let a = Cidr::new("1.2.3.4/32").unwrap();
    assert_eq!(a.host_max().is_none(), true);
}

#[test]
fn validate_slash_32_has_none_broadcast() {
    let a = Cidr::new("1.2.3.4/32").unwrap();
    assert_eq!(a.broadcast().is_none(), true);
}

#[test]
fn validate_address_in_same_network_is_the_same() {
    let a = Cidr::new("5.60.126.126/19").unwrap();
    let b = Cidr::new("5.60.96.0/19").unwrap();
    assert_eq!(a.network_address(), b.network_address());
}

#[test]
fn validate_address_in_different_network_is_not_the_same() {
    let a = Cidr::new("10.1.2.104/29").unwrap();
    let b = Cidr::new("10.1.2.96/29").unwrap();
    assert_ne!(a.network_address(), b.network_address());
}
