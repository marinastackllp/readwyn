use super::*;

#[test]
fn an_address_takes_a_port_after_one_or_two_colons() {
    assert_eq!(address("127.0.0.1::5901").unwrap(), "127.0.0.1:5901");
    assert_eq!(address("127.0.0.1:5901").unwrap(), "127.0.0.1:5901");
    assert_eq!(address("::5901").unwrap(), "127.0.0.1:5901");
    assert!(address("127.0.0.1").is_err());
    assert!(address("host:port").is_err());
}

#[test]
fn the_version_message_gives_the_minor_version() {
    assert_eq!(parse_version(b"RFB 003.008\n").unwrap(), 8);
    assert_eq!(parse_version(b"RFB 003.003\n").unwrap(), 3);
    assert_eq!(parse_version(b"RFB 003.889\n").unwrap(), 889);
    assert!(parse_version(b"HTTP/1.1 200").is_err());
}

#[test]
fn a_button_is_one_bit_of_the_mask() {
    assert_eq!(mask(1).unwrap(), 1);
    assert_eq!(mask(3).unwrap(), 4);
    assert_eq!(mask(5).unwrap(), 16);
    assert!(mask(0).is_err());
    assert!(mask(9).is_err());
}
