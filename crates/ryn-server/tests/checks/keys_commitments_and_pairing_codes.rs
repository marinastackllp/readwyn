use ryn_protocol::keys::{random_code, random_hex};
use ryn_server::pairing::{commitment, opens};

#[test]
fn mut_a_commitment_tells_swapped_bytes_apart() {
    let exporter = [7u8; 32];
    let value = [1u8; 32];
    let mut swapped = commitment(&exporter, &value);
    assert!(opens(&swapped, &exporter, &value));
    // Two bytes that differ by the same bits, swapped.
    let (a, b) = (
        0,
        1 + swapped[1..].iter().position(|&x| x != swapped[0]).unwrap(),
    );
    swapped.swap(a, b);
    assert!(!opens(&swapped, &exporter, &value));
}

#[test]
fn mut_random_hex_gives_n_random_bytes_in_hex() {
    let a = random_hex(16);
    assert_eq!(a.len(), 32, "{a}");
    assert!(a.bytes().all(|b| b.is_ascii_hexdigit()), "{a}");
    let b = random_hex(16);
    assert_eq!(b.len(), 32, "{b}");
    assert_ne!(a, b);
    assert_eq!(random_hex(8).len(), 16);
}

#[test]
fn mut_the_pairing_codes_reach_the_high_codes() {
    // Each code from 000000 to 999999 is equally likely, so about 3 % of the codes are
    // 967296 or more. 1000 codes without one has a probability of about 1e-14.
    let high = (0..1000).any(|_| {
        let code = random_code();
        assert_eq!(code.len(), 6, "{code}");
        code.parse::<u32>().unwrap() >= 967_296
    });
    assert!(high, "no code of 1000 was 967296 or more");
}
