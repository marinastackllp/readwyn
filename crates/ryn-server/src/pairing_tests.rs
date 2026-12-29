use super::*;
use ryn_protocol::keys::HybridKey;

const EXPORTER: Exporter = [9; 32];

fn run(client_code: &str, server_code: &str, client_exporter: &Exporter) -> bool {
    let (a, ya) = start(client_code, "s", "m", client_exporter, Role::Initiator);
    let (b, yb) = start(server_code, "s", "m", &EXPORTER, Role::Responder);
    let ka = finish(a, Role::Initiator, &yb).unwrap();
    let kb = finish(b, Role::Responder, &ya).unwrap();
    kb.verify_confirmation(Role::Initiator, &ka.confirmation(Role::Initiator))
}

#[test]
fn cpace_agrees_only_with_the_same_code_and_the_same_exporter() {
    assert!(run("482913", "482913", &EXPORTER));
    assert!(!run("482914", "482913", &EXPORTER));
    assert!(!run("482913", "482913", &[8; 32]));
}

#[test]
fn the_key_proofs_bind_the_key_the_exporter_and_the_id() {
    let (a, ya) = start("1", "s", "m", &EXPORTER, Role::Initiator);
    let (b, yb) = start("1", "s", "m", &EXPORTER, Role::Responder);
    let ka = finish(a, Role::Initiator, &yb).unwrap();
    let kb = finish(b, Role::Responder, &ya).unwrap();
    let server = HybridKey::generate().public();
    let other = HybridKey::generate().public();
    let proof = server_key_proof(&kb, &EXPORTER, "s", &server);
    assert!(verify_server_key_proof(
        &ka, &EXPORTER, "s", &server, &proof
    ));
    assert!(!verify_server_key_proof(
        &ka, &EXPORTER, "s", &other, &proof
    ));
    assert!(!verify_server_key_proof(
        &ka, &[1; 32], "s", &server, &proof
    ));
    assert!(!verify_server_key_proof(
        &ka, &EXPORTER, "t", &server, &proof
    ));
    let proof = mac_key_proof(&ka, &EXPORTER, "m", &other);
    assert!(verify_mac_key_proof(&kb, &EXPORTER, "m", &other, &proof));
    assert!(!verify_mac_key_proof(&kb, &EXPORTER, "m", &server, &proof));
    assert!(!verify_server_key_proof(
        &kb, &EXPORTER, "m", &other, &proof
    ));
}

#[test]
fn a_commitment_opens_with_its_value_only() {
    let value = [5u8; VALUE_LEN];
    let c = commitment(&EXPORTER, &value);
    assert_eq!(c.len(), 64);
    assert!(opens(&c, &EXPORTER, &value));
    assert!(!opens(&c, &EXPORTER, &[6u8; VALUE_LEN]));
    assert!(!opens(&c, &[0; 32], &value));
    assert!(!opens(&c[..63], &EXPORTER, &value));
    let mut swapped = c.clone();
    let other = c.iter().position(|b| *b != c[0]).unwrap();
    swapped.swap(0, other);
    assert!(!opens(&swapped, &EXPORTER, &value));
}

#[test]
fn a_pairing_number_has_six_digits_and_follows_every_input() {
    let n = pairing_number(&EXPORTER, &[1; 32], &[2; 32]);
    assert_eq!(n.len(), 6);
    assert!(n.bytes().all(|b| b.is_ascii_digit()));
    assert_eq!(n, pairing_number(&EXPORTER, &[1; 32], &[2; 32]));
    let others = [
        pairing_number(&[0; 32], &[1; 32], &[2; 32]),
        pairing_number(&EXPORTER, &[3; 32], &[2; 32]),
        pairing_number(&EXPORTER, &[1; 32], &[3; 32]),
    ];
    assert!(others.iter().all(|o| *o != n), "{n} {others:?}");
    let many: Vec<String> = (0..100)
        .map(|n| pairing_number(&EXPORTER, &[n; 32], &[2; 32]))
        .collect();
    assert!(many.iter().all(|n| n.len() == 6), "{many:?}");
    assert!(many.iter().any(|n| n.starts_with('0')), "{many:?}");
}
