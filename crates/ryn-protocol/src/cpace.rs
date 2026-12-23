//! CPace: the pairing code as a password-authenticated key exchange.
//!
//! This module implements the cipher suite `CPACE-RISTR255-SHA512` of
//! draft-irtf-cfrg-cpace-21 ("CPace, a balanced composable PAKE", IRTF CFRG, 23 April
//! 2026) on `curve25519-dalek` (ristretto255) and `sha2` (SHA-512). It does not wrap the
//! crate `pake-cpace`: that crate (0.1.7) follows an early draft (another domain
//! separation, no length-value encoding, its own session identifier) and does not give
//! the test vectors of the current draft.
//!
//! The module uses the initiator-responder mode of the draft (section 7, with
//! `transcript_ir`). The initiator is party A, and the responder is party B. Each party
//! calls [`Cpace::start`] with the password (the 6-digit code), the channel identifier,
//! the session identifier, and its own associated data, and sends the returned message.
//! Then each party calls [`Cpace::finish`] with the message and the associated data of
//! the peer. Both parties get the same [`SharedKey`] (the ISK of the draft) only if the
//! password, the channel identifier, the session identifier, and the two messages with
//! their associated data are the same on both sides.
//!
//! The explicit key confirmation is the one of section 10.4 of the draft: the MAC key is
//! SHA-512 of `"CPaceMac" || sid || ISK`, and each party sends HMAC-SHA-512 over the
//! length-value encoding of its own message and associated data. The MAC key includes
//! the session identifier, so the confirmation covers the TLS exporter.
//!
//! The unit tests run the test vectors of appendix B.3 of the draft.
//!
//! `docs/information/server.md`, "Security of a connection and of pairing", gives the
//! reason why CPace stays inside TLS.

use std::fmt;

use curve25519_dalek::ristretto::{CompressedRistretto, RistrettoPoint};
use curve25519_dalek::scalar::Scalar;
use curve25519_dalek::traits::IsIdentity;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha512};
use zeroize::{Zeroize, Zeroizing};

type HmacSha512 = Hmac<Sha512>;

/// G.DSI of ristretto255 (section 8.3).
const DSI: &[u8] = b"CPaceRistretto255";
/// The domain separation of the ISK: G.DSI || "_ISK" (section 7.2).
const DSI_ISK: &[u8] = b"CPaceRistretto255_ISK";
/// The prefix of the MAC key of the key confirmation (section 10.4).
const MAC_KEY_PREFIX: &[u8] = b"CPaceMac";
/// H.s_in_bytes of SHA-512: its input block size (section 6.2).
const S_IN_BYTES: usize = 128;
/// The length of an encoded ristretto255 point.
pub const MESSAGE_LEN: usize = 32;
/// The length of the ISK and of a confirmation tag (SHA-512).
pub const KEY_LEN: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Party A: its message is Ya, its associated data ADa.
    Initiator,
    /// Party B: its message is Yb, its associated data ADb.
    Responder,
}

/// The state of one party between its message and the message of the peer.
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

/// The intermediate session key (ISK) of a CPace run, with what the key confirmation needs.
pub struct SharedKey {
    isk: Zeroizing<[u8; KEY_LEN]>,
    mac_key: Zeroizing<[u8; KEY_LEN]>,
    /// lv_cat(Ya, ADa): what the tag of the initiator covers.
    initiator_part: Vec<u8>,
    /// lv_cat(Yb, ADb): what the tag of the responder covers.
    responder_part: Vec<u8>,
}

/// A CPace run that fails: the message of the peer is not a valid point, or it is the
/// identity point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CpaceError {
    /// The message of the peer does not have 32 bytes.
    Length,
    NotAPoint,
    /// The message of the peer is the identity point, or the shared point is the identity.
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
    /// Starts a run. `prs` is the password (the 6-digit code), `ci` the channel identifier,
    /// `sid` the session identifier (Readwyn passes the TLS exporter), `ad` the associated
    /// data of this party. Returns the state and the message (Ya or Yb) to send to the peer.
    pub fn start(prs: &[u8], ci: &[u8], sid: &[u8], ad: &[u8], role: Role) -> (Cpace, Vec<u8>) {
        let mut scalar = sample_scalar();
        let started = Cpace::start_with_scalar(scalar, prs, ci, sid, ad, role);
        scalar.zeroize();
        started
    }

    /// [`Cpace::start`] with a given scalar (little endian) instead of a random one. The
    /// test vectors of the draft give the scalars.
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

        // ISK = H.hash(lv_cat(G.DSI || "_ISK", sid, K) || transcript_ir(Ya, ADa, Yb, ADb)).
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
    /// The ISK of the draft: 64 bytes.
    pub fn isk(&self) -> &[u8] {
        &self.isk[..]
    }

    /// The explicit key confirmation tag of `role` (section 10.4 of the draft): 64 bytes.
    pub fn confirmation(&self, role: Role) -> Vec<u8> {
        self.mac(role).finalize().into_bytes().to_vec()
    }

    /// Checks the tag of the peer's role in constant time.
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

/// prepend_len (appendix A.1.1): the length in LEB128, then the bytes.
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

/// The length of the LEB128 prefix of `length` bytes.
fn prefix_len(length: usize) -> usize {
    let mut bytes = 1;
    let mut rest = length >> 7;
    while rest != 0 {
        bytes += 1;
        rest >>= 7;
    }
    bytes
}

/// lv_cat (appendix A.1.3): each part with its length in front.
fn lv_cat(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(parts.iter().map(|p| p.len() + 2).sum());
    for part in parts {
        prepend_len(&mut out, part);
    }
    out
}

/// generator_string (section 8.1, appendix A.2): the zero padding makes DSI and PRS fill
/// the first block of the hash.
fn generator_string(dsi: &[u8], prs: &[u8], ci: &[u8], sid: &[u8], s_in_bytes: usize) -> Vec<u8> {
    let len_zpad = s_in_bytes
        .saturating_sub(1)
        .saturating_sub(prs.len() + prefix_len(prs.len()))
        .saturating_sub(dsi.len() + prefix_len(dsi.len()));
    let zpad = vec![0u8; len_zpad];
    lv_cat(&[dsi, prs, &zpad, ci, sid])
}

/// transcript_ir (section 6.3, appendix A.3.4).
#[cfg(test)]
fn transcript_ir(ya: &[u8], ada: &[u8], yb: &[u8], adb: &[u8]) -> Vec<u8> {
    let mut out = lv_cat(&[ya, ada]);
    out.extend(lv_cat(&[yb, adb]));
    out
}

/// G.calculate_generator of ristretto255 (section 8.3): SHA-512 of the generator string,
/// then the element derivation of RFC 9496.
fn calculate_generator(prs: &[u8], ci: &[u8], sid: &[u8]) -> RistrettoPoint {
    let generator = Zeroizing::new(generator_string(DSI, prs, ci, sid, S_IN_BYTES));
    let hash = Zeroizing::new(<[u8; 64]>::from(Sha512::digest(&generator[..])));
    RistrettoPoint::from_uniform_bytes(&hash)
}

/// G.scalar_mult_vfy of ristretto255 (section 8.3): `None` stands for G.I, the result for
/// an encoding that does not decode and for the identity.
#[cfg(test)]
fn scalar_mult_vfy(y: &Scalar, x: &[u8]) -> Option<RistrettoPoint> {
    let point = CompressedRistretto::from_slice(x).ok()?.decompress()?;
    let product = y * point;
    (!product.is_identity()).then_some(product)
}

/// G.sample_scalar of ristretto255 (section 8.3, the recommended way): 32 random bytes with
/// the bits above G.group_size_bits (252) cleared, little endian.
fn sample_scalar() -> [u8; 32] {
    let mut bytes = crate::keys::random_bytes::<32>();
    bytes[31] &= 0x0f;
    bytes
}

#[cfg(test)]
#[path = "cpace_tests.rs"]
mod tests;
