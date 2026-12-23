//! CPace with the cipher suite `CPACE-RISTR255-SHA512` of draft-irtf-cfrg-cpace-21, in the
//! initiator-responder mode.
//! The crate `pake-cpace` 0.1.7 does not serve: it follows an early draft (another domain
//! separation, no length-value encoding).

use std::fmt;

use curve25519_dalek::ristretto::{CompressedRistretto, RistrettoPoint};
use curve25519_dalek::scalar::Scalar;
use curve25519_dalek::traits::IsIdentity;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha512};
use zeroize::{Zeroize, Zeroizing};

type HmacSha512 = Hmac<Sha512>;

const DSI: &[u8] = b"CPaceRistretto255";
const DSI_ISK: &[u8] = b"CPaceRistretto255_ISK";
const MAC_KEY_PREFIX: &[u8] = b"CPaceMac";
const S_IN_BYTES: usize = 128;
pub const MESSAGE_LEN: usize = 32;
pub const KEY_LEN: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Initiator,
    Responder,
}

pub struct Cpace {
    scalar: Scalar,
    message: [u8; MESSAGE_LEN],
    ad: Vec<u8>,
    sid: Vec<u8>,
    role: Role,
}

impl Drop for Cpace {
    fn drop(&mut self) {
        self.scalar.zeroize();
    }
}

pub struct SharedKey {
    isk: Zeroizing<[u8; KEY_LEN]>,
    mac_key: Zeroizing<[u8; KEY_LEN]>,
    initiator_part: Vec<u8>,
    responder_part: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CpaceError {
    Length,
    NotAPoint,
    Identity,
}

impl fmt::Display for CpaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            // Not UI text: an error of the protocol, for developers.
            CpaceError::Length => "the CPace message has the wrong length",
            // Not UI text: an error of the protocol, for developers.
            CpaceError::NotAPoint => "the CPace message is not a valid point",
            // Not UI text: an error of the protocol, for developers.
            CpaceError::Identity => "the CPace message is the identity point",
        })
    }
}

impl std::error::Error for CpaceError {}

impl Cpace {
    pub fn start(prs: &[u8], ci: &[u8], sid: &[u8], ad: &[u8], role: Role) -> (Cpace, Vec<u8>) {
        let mut scalar = sample_scalar();
        let started = Cpace::start_with_scalar(scalar, prs, ci, sid, ad, role);
        scalar.zeroize();
        started
    }

    pub(crate) fn start_with_scalar(
        scalar: [u8; 32],
        prs: &[u8],
        ci: &[u8],
        sid: &[u8],
        ad: &[u8],
        role: Role,
    ) -> (Cpace, Vec<u8>) {
        let scalar = Scalar::from_bytes_mod_order(scalar);
        let generator = calculate_generator(prs, ci, sid);
        let message = (scalar * generator).compress().to_bytes();
        let state = Cpace {
            scalar,
            message,
            ad: ad.to_vec(),
            sid: sid.to_vec(),
            role,
        };
        (state, message.to_vec())
    }

    pub fn finish(self, peer_message: &[u8], peer_ad: &[u8]) -> Result<SharedKey, CpaceError> {
        if peer_message.len() != MESSAGE_LEN {
            return Err(CpaceError::Length);
        }
        let peer = CompressedRistretto::from_slice(peer_message)
            .map_err(|_| CpaceError::Length)?
            .decompress()
            .ok_or(CpaceError::NotAPoint)?;
        let shared = self.scalar * peer;
        if shared.is_identity() {
            return Err(CpaceError::Identity);
        }
        let k = Zeroizing::new(shared.compress().to_bytes());

        let own_part = lv_cat(&[&self.message, &self.ad]);
        let peer_part = lv_cat(&[peer_message, peer_ad]);
        let (initiator_part, responder_part) = match self.role {
            Role::Initiator => (own_part, peer_part),
            Role::Responder => (peer_part, own_part),
        };

        let mut hash = Sha512::new();
        let prefix = Zeroizing::new(lv_cat(&[DSI_ISK, &self.sid, &k[..]]));
        hash.update(&prefix[..]);
        hash.update(&initiator_part);
        hash.update(&responder_part);
        let isk = Zeroizing::new(<[u8; KEY_LEN]>::from(hash.finalize()));

        let mut hash = Sha512::new();
        hash.update(MAC_KEY_PREFIX);
        hash.update(&self.sid);
        hash.update(&isk[..]);
        let mac_key = Zeroizing::new(<[u8; KEY_LEN]>::from(hash.finalize()));

        Ok(SharedKey {
            isk,
            mac_key,
            initiator_part,
            responder_part,
        })
    }
}

impl SharedKey {
    pub fn isk(&self) -> &[u8] {
        &self.isk[..]
    }

    pub fn confirmation(&self, role: Role) -> Vec<u8> {
        self.mac(role).finalize().into_bytes().to_vec()
    }

    pub fn verify_confirmation(&self, role: Role, tag: &[u8]) -> bool {
        self.mac(role).verify_slice(tag).is_ok()
    }

    fn mac(&self, role: Role) -> HmacSha512 {
        let mut mac =
            HmacSha512::new_from_slice(&self.mac_key[..]).expect("HMAC takes a key of any length");
        mac.update(match role {
            Role::Initiator => &self.initiator_part,
            Role::Responder => &self.responder_part,
        });
        mac
    }
}

impl fmt::Debug for SharedKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SharedKey(..)")
    }
}

fn prepend_len(out: &mut Vec<u8>, data: &[u8]) {
    let mut length = data.len();
    loop {
        if length < 0x80 {
            out.push(length as u8);
            break;
        }
        out.push((length & 0x7f) as u8 | 0x80);
        length >>= 7;
    }
    out.extend_from_slice(data);
}

fn prefix_len(length: usize) -> usize {
    let mut bytes = 1;
    let mut rest = length >> 7;
    while rest != 0 {
        bytes += 1;
        rest >>= 7;
    }
    bytes
}

fn lv_cat(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(parts.iter().map(|p| p.len() + 2).sum());
    for part in parts {
        prepend_len(&mut out, part);
    }
    out
}

fn generator_string(dsi: &[u8], prs: &[u8], ci: &[u8], sid: &[u8], s_in_bytes: usize) -> Vec<u8> {
    let len_zpad = s_in_bytes
        .saturating_sub(1)
        .saturating_sub(prs.len() + prefix_len(prs.len()))
        .saturating_sub(dsi.len() + prefix_len(dsi.len()));
    let zpad = vec![0u8; len_zpad];
    lv_cat(&[dsi, prs, &zpad, ci, sid])
}

#[cfg(test)]
fn transcript_ir(ya: &[u8], ada: &[u8], yb: &[u8], adb: &[u8]) -> Vec<u8> {
    let mut out = lv_cat(&[ya, ada]);
    out.extend(lv_cat(&[yb, adb]));
    out
}

fn calculate_generator(prs: &[u8], ci: &[u8], sid: &[u8]) -> RistrettoPoint {
    let generator = Zeroizing::new(generator_string(DSI, prs, ci, sid, S_IN_BYTES));
    let hash = Zeroizing::new(<[u8; 64]>::from(Sha512::digest(&generator[..])));
    RistrettoPoint::from_uniform_bytes(&hash)
}

#[cfg(test)]
fn scalar_mult_vfy(y: &Scalar, x: &[u8]) -> Option<RistrettoPoint> {
    let point = CompressedRistretto::from_slice(x).ok()?.decompress()?;
    let product = y * point;
    (!product.is_identity()).then_some(product)
}

fn sample_scalar() -> [u8; 32] {
    let mut bytes = crate::keys::random_bytes::<32>();
    bytes[31] &= 0x0f;
    bytes
}

#[cfg(test)]
#[path = "cpace_tests.rs"]
mod tests;
