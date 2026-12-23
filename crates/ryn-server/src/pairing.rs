use hmac::{Hmac, Mac};
use ryn_protocol::cpace::{Cpace, CpaceError, Role, SharedKey};
use ryn_protocol::keys::PublicKey;
use ryn_protocol::tls::Exporter;
use sha2::{Digest, Sha512};

type HmacSha512 = Hmac<Sha512>;

pub const MAC_AD: &[u8] = b"readwyn-mac";
pub const SERVER_AD: &[u8] = b"readwyn-server";

pub const VALUE_LEN: usize = 32;

pub fn channel_identifier(server_id: &str, mac_id: &str) -> Vec<u8> {
    // Not UI text: the label of a key of the protocol.
    format!("readwyn-pair\n{server_id}\n{mac_id}").into_bytes()
}

pub fn start(
    code: &str,
    server_id: &str,
    mac_id: &str,
    exporter: &Exporter,
    role: Role,
) -> (Cpace, Vec<u8>) {
    let ad = match role {
        Role::Initiator => MAC_AD,
        Role::Responder => SERVER_AD,
    };
    Cpace::start(
        code.as_bytes(),
        &channel_identifier(server_id, mac_id),
        exporter,
        ad,
        role,
    )
}

pub fn finish(state: Cpace, role: Role, peer_message: &[u8]) -> Result<SharedKey, CpaceError> {
    let peer_ad = match role {
        Role::Initiator => SERVER_AD,
        Role::Responder => MAC_AD,
    };
    state.finish(peer_message, peer_ad)
}

fn mac(
    key: &SharedKey,
    label: &str,
    exporter: &Exporter,
    id: &str,
    public: &PublicKey,
) -> HmacSha512 {
    let mut mac = HmacSha512::new_from_slice(key.isk()).expect("HMAC takes a key of any length");
    mac.update(format!("{label}\n{}\n{id}\n", hex::encode(exporter)).as_bytes());
    mac.update(&public.transcript());
    mac
}

pub fn server_key_proof(
    key: &SharedKey,
    exporter: &Exporter,
    server_id: &str,
    public: &PublicKey,
) -> Vec<u8> {
    mac(key, "readwyn-pair-server", exporter, server_id, public)
        .finalize()
        .into_bytes()
        .to_vec()
}

pub fn verify_server_key_proof(
    key: &SharedKey,
    exporter: &Exporter,
    server_id: &str,
    public: &PublicKey,
    proof: &[u8],
) -> bool {
    mac(key, "readwyn-pair-server", exporter, server_id, public)
        .verify_slice(proof)
        .is_ok()
}

pub fn mac_key_proof(
    key: &SharedKey,
    exporter: &Exporter,
    mac_id: &str,
    public: &PublicKey,
) -> Vec<u8> {
    mac(key, "readwyn-pair-mac", exporter, mac_id, public)
        .finalize()
        .into_bytes()
        .to_vec()
}

pub fn verify_mac_key_proof(
    key: &SharedKey,
    exporter: &Exporter,
    mac_id: &str,
    public: &PublicKey,
    proof: &[u8],
) -> bool {
    mac(key, "readwyn-pair-mac", exporter, mac_id, public)
        .verify_slice(proof)
        .is_ok()
}

pub fn commitment(exporter: &Exporter, server_value: &[u8]) -> Vec<u8> {
    let mut hash = Sha512::new();
    hash.update(b"readwyn-pairing-commitment\n");
    hash.update(exporter);
    hash.update(server_value);
    hash.finalize().to_vec()
}

/// In constant time.
pub fn opens(commitment_bytes: &[u8], exporter: &Exporter, server_value: &[u8]) -> bool {
    let expected = commitment(exporter, server_value);
    expected.len() == commitment_bytes.len()
        && expected
            .iter()
            .zip(commitment_bytes)
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
}

pub fn pairing_number(exporter: &Exporter, server_value: &[u8], mac_value: &[u8]) -> String {
    let mut hash = Sha512::new();
    hash.update(b"readwyn-pairing-number\n");
    hash.update(exporter);
    hash.update(server_value);
    hash.update(mac_value);
    let digest = hash.finalize();
    let first = u64::from_be_bytes(
        digest[..8]
            .try_into()
            .expect("a SHA-512 digest has 64 bytes, so the range has 8"),
    );
    // The bias of the remainder is below 10^-13.
    format!("{:06}", first % 1_000_000)
}

#[cfg(test)]
#[path = "pairing_tests.rs"]
mod tests;
