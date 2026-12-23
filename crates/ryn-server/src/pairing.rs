//! The cryptography of the pairing of protocol version 3: the values that both
//! sides give CPace, the MACs of the public keys under the key of CPace, and the pairing
//! number of a request to pair.
//!
//! Pair with a code: the Mac is the initiator of CPace ([`ryn_protocol::cpace`]), the server the
//! responder. The password is the code, the session identifier is the TLS exporter, and
//! the channel identifier names the server and the Mac. So a peer in the middle runs two
//! TLS channels with two exporters, and two CPace runs: each run tests one code.
//!
//! Ask to pair: the pairing number comes from the TLS exporter and from a commit and
//! reveal. The server commits to a random value, the Mac sends its random value, and the
//! server reveals its value. A peer in the middle cannot choose its values so that the
//! numbers of its two channels match: each try succeeds with a chance of 1 in 10^6.
//! `docs/information/server.md`, "Security of a connection and of pairing", tells why the
//! exporter alone is not enough.

use hmac::{Hmac, Mac};
use ryn_protocol::cpace::{Cpace, CpaceError, Role, SharedKey};
use ryn_protocol::keys::PublicKey;
use ryn_protocol::tls::Exporter;
use sha2::{Digest, Sha512};

type HmacSha512 = Hmac<Sha512>;

/// The associated data of CPace of the Mac (the initiator).
pub const MAC_AD: &[u8] = b"readwyn-mac";
/// The associated data of CPace of the server (the responder).
pub const SERVER_AD: &[u8] = b"readwyn-server";

/// The length of a random value of the pairing number, in bytes.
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

/// The MAC of the public key of the server under the key of CPace: it binds
/// `ServerProof` to the code.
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

/// Checks [`server_key_proof`] in constant time.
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

/// Checks [`mac_key_proof`] in constant time.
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

/// True if `server_value` is the value of `commitment`, in constant time.
pub fn opens(commitment_bytes: &[u8], exporter: &Exporter, server_value: &[u8]) -> bool {
    let expected = commitment(exporter, server_value);
    expected.len() == commitment_bytes.len()
        && expected
            .iter()
            .zip(commitment_bytes)
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
}

/// The pairing number of a request to pair: 6 digits from SHA-512 over a label, the
/// exporter, and the two random values.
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
    // 2^64 is about 1.8 * 10^19: the bias of the remainder is below 10^-13.
    format!("{:06}", first % 1_000_000)
}

#[cfg(test)]
#[path = "pairing_tests.rs"]
mod tests;
