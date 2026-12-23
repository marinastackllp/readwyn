//! The keys of the servers and of the paired Macs, the pairing codes, and the messages
//! that the keys sign in the handshake.
//!
//! Each key is a hybrid key of the type [`KEY_TYPE`]: an Ed25519 key and an ML-DSA-65 key
//! (FIPS 204). A proof holds a signature of each key, and both must be correct, so an
//! attacker must break both. The server makes its key at its first start. Each Mac makes
//! its own key for each server when it pairs. A server stores only the public keys of the
//! Macs, so its files hold no secret of a Mac. `docs/information/server.md`,
//! "Security of a connection and of pairing", gives the reason for the ML-DSA-65 key.
//!
//! The Ed25519 part is `ed25519-dalek`, and its signatures are checked with
//! `verify_strict`. The ML-DSA-65 part is the ML-DSA of `aws-lc-rs` (AWS-LC), which the
//! TLS provider of the protocol links already; the unit tests check it with
//! known-answer vectors of NIST (`src/testdata/mldsa65/`).

use aws_lc_rs::signature::{
    KeyPair, ML_DSA_65, ML_DSA_65_SIGNING, PqdsaKeyPair, UnparsedPublicKey,
};
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

use crate::tls::Exporter;

/// The type of every stored key: an Ed25519 key and an ML-DSA-65 key. A later key type
/// needs no new storage format: the type names it.
pub const KEY_TYPE: &str = "ed25519+mldsa65";

/// The length of an ML-DSA-65 public key, in bytes (FIPS 204).
pub const MLDSA65_PUBLIC_LEN: usize = 1952;
/// The length of an ML-DSA-65 signature, in bytes (FIPS 204).
pub const MLDSA65_SIGNATURE_LEN: usize = 3309;
/// The length of the seed of an ML-DSA-65 key, in bytes (FIPS 204, key generation).
const MLDSA65_SEED_LEN: usize = 32;

/// The public part of a hybrid key, as `macs.json`, the Keychain, and the frames of the
/// handshake carry it. The parts are hexadecimal.
#[derive(Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PublicKey {
    #[serde(rename = "type")]
    pub kind: String,
    pub ed25519: String,
    pub mldsa65: String,
}

impl std::fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let short = |s: &str| s.chars().take(16).collect::<String>();
        write!(
            f,
            "PublicKey({}, {}…, {}…)",
            self.kind,
            short(&self.ed25519),
            short(&self.mldsa65)
        )
    }
}

impl PublicKey {
    /// The Ed25519 part, if the key has the type [`KEY_TYPE`] and a valid Ed25519 part.
    pub fn ed25519_bytes(&self) -> Option<[u8; 32]> {
        if self.kind != KEY_TYPE {
            return None;
        }
        let bytes: [u8; 32] = hex::decode(&self.ed25519).ok()?.try_into().ok()?;
        VerifyingKey::from_bytes(&bytes).ok()?;
        Some(bytes)
    }

    fn mldsa65_bytes(&self) -> Option<Vec<u8>> {
        let bytes = hex::decode(&self.mldsa65).ok()?;
        (bytes.len() == MLDSA65_PUBLIC_LEN).then_some(bytes)
    }

    /// True if the key has the type [`KEY_TYPE`] and both parts have the right form.
    pub fn is_valid(&self) -> bool {
        self.ed25519_bytes().is_some() && self.mldsa65_bytes().is_some()
    }

    /// The bytes that a MAC of the pairing covers: the type and both parts.
    pub fn transcript(&self) -> Vec<u8> {
        format!("{}\n{}\n{}", self.kind, self.ed25519, self.mldsa65).into_bytes()
    }
}

/// The signatures of one message by both parts of a hybrid key, in hexadecimal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature {
    pub ed25519: String,
    pub mldsa65: String,
}

/// A hybrid key with its private parts: the key of a server, or the key of this Mac for
/// one server.
pub struct HybridKey {
    ed25519: SigningKey,
    mldsa65: PqdsaKeyPair,
    mldsa65_seed: [u8; MLDSA65_SEED_LEN],
}

/// The private parts as the Keychain (or `secrets.json`) stores them: the seed of each
/// part, in hexadecimal.
#[derive(Serialize, Deserialize)]
struct SecretText {
    #[serde(rename = "type")]
    kind: String,
    ed25519: String,
    mldsa65: String,
}

impl HybridKey {
    pub fn generate() -> HybridKey {
        HybridKey::from_seeds(random_bytes::<32>(), random_bytes::<MLDSA65_SEED_LEN>())
            .expect("any seed of the length of an ML-DSA-65 seed makes a key")
    }

    fn from_seeds(ed25519: [u8; 32], mldsa65: [u8; MLDSA65_SEED_LEN]) -> Option<HybridKey> {
        let pair = PqdsaKeyPair::from_seed(&ML_DSA_65_SIGNING, &mldsa65).ok()?;
        Some(HybridKey {
            ed25519: SigningKey::from_bytes(&ed25519),
            mldsa65: pair,
            mldsa65_seed: mldsa65,
        })
    }

    pub fn from_secret(text: &str) -> Option<HybridKey> {
        let secret: SecretText = serde_json::from_str(text.trim()).ok()?;
        if secret.kind != KEY_TYPE {
            return None;
        }
        let ed25519: [u8; 32] = hex::decode(&secret.ed25519).ok()?.try_into().ok()?;
        let mldsa65: [u8; MLDSA65_SEED_LEN] = hex::decode(&secret.mldsa65).ok()?.try_into().ok()?;
        HybridKey::from_seeds(ed25519, mldsa65)
    }

    pub fn secret(&self) -> String {
        serde_json::to_string(&SecretText {
            kind: KEY_TYPE.to_owned(),
            ed25519: hex::encode(self.ed25519.to_bytes()),
            mldsa65: hex::encode(self.mldsa65_seed),
        })
        .expect("a struct of strings serializes")
    }

    pub fn public(&self) -> PublicKey {
        PublicKey {
            kind: KEY_TYPE.to_owned(),
            ed25519: hex::encode(self.ed25519.verifying_key().to_bytes()),
            mldsa65: hex::encode(self.mldsa65.public_key().as_ref()),
        }
    }

    /// The seed of the Ed25519 part: the TLS key of a server ([`crate::tls::server_config`]).
    pub fn ed25519_seed(&self) -> [u8; 32] {
        self.ed25519.to_bytes()
    }

    pub fn sign(&self, message: &[u8]) -> Signature {
        let mut mldsa65 = vec![0u8; MLDSA65_SIGNATURE_LEN];
        let len = self
            .mldsa65
            .sign(message, &mut mldsa65)
            .expect("the buffer has the length of an ML-DSA-65 signature");
        mldsa65.truncate(len);
        Signature {
            ed25519: hex::encode(self.ed25519.sign(message).to_bytes()),
            mldsa65: hex::encode(mldsa65),
        }
    }
}

impl Clone for HybridKey {
    fn clone(&self) -> HybridKey {
        HybridKey::from_seeds(self.ed25519.to_bytes(), self.mldsa65_seed)
            .expect("these seeds made this key before")
    }
}

impl std::fmt::Debug for HybridKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "HybridKey({:?})", self.public())
    }
}

/// True if `signature` holds a correct signature of `message` by each part of `public`.
/// A key of another type, or a part that is not correct, gives false.
pub fn verify(public: &PublicKey, message: &[u8], signature: &Signature) -> bool {
    let ed25519 = public.ed25519_bytes().and_then(|bytes| {
        let key = VerifyingKey::from_bytes(&bytes).ok()?;
        let sig: [u8; 64] = hex::decode(&signature.ed25519).ok()?.try_into().ok()?;
        Some(
            key.verify_strict(message, &ed25519_dalek::Signature::from_bytes(&sig))
                .is_ok(),
        )
    });
    let mldsa65 = public.mldsa65_bytes().and_then(|bytes| {
        let sig = hex::decode(&signature.mldsa65).ok()?;
        Some(verify_mldsa65(&bytes, message, &sig))
    });
    // Both parts are checked, so the time does not tell which part is wrong.
    matches!((ed25519, mldsa65), (Some(true), Some(true)))
}

/// True if `signature` is a correct ML-DSA-65 signature of `message` (with an empty
/// context) by the raw public key `public`.
fn verify_mldsa65(public: &[u8], message: &[u8], signature: &[u8]) -> bool {
    signature.len() == MLDSA65_SIGNATURE_LEN
        && UnparsedPublicKey::new(&ML_DSA_65, public)
            .verify(message, signature)
            .is_ok()
}

/// The message that a server signs after TLS: `ServerProof`.
pub fn server_message(exporter: &Exporter, server_id: &str) -> Vec<u8> {
    // Not UI text: the label of a key of the protocol.
    format!("readwyn-server\n{}\n{server_id}", hex::encode(exporter)).into_bytes()
}

/// The message that a paired Mac signs to sign in: `Opening::Prove`.
pub fn login_message(exporter: &Exporter, server_id: &str, mac_id: &str) -> Vec<u8> {
    format!(
        // Not UI text: the label of a key of the protocol.
        "readwyn-login\n{}\n{server_id}\n{mac_id}",
        hex::encode(exporter)
    )
    .into_bytes()
}

pub fn random_bytes<const N: usize>() -> [u8; N] {
    let mut bytes = [0u8; N];
    getrandom::getrandom(&mut bytes).expect("macOS and Linux always give random bytes");
    bytes
}

pub fn random_hex(n: usize) -> String {
    let mut bytes = vec![0u8; n];
    getrandom::getrandom(&mut bytes).expect("macOS and Linux always give random bytes");
    hex::encode(bytes)
}

/// A random six-digit pairing code. Each code is equally likely.
pub fn random_code() -> String {
    loop {
        let n = u32::from_le_bytes(random_bytes::<4>());
        // 4,294,000,000 is a multiple of 1,000,000: the numbers above it would favour the
        // low codes.
        if n < 4_294_000_000 {
            return format!("{:06}", n % 1_000_000);
        }
    }
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
