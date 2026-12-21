//! The hashes of bytes that Readwyn stores or sends: the SHA-256 in lowercase
//! hexadecimal ([`sha256_hex`], [`sha256_hex_of`]) and the FNV-1a hash of 64 and 32 bits
//! ([`Fnv1a64`], [`Fnv1a32`]).
//!
//! Each of these helpers has one definition, here. A stored value (a file name, a key of
//! a cache, a fingerprint) and a value on the wire depend on them, so a helper never
//! changes its output: `src/lib_tests.rs` holds the known values. This crate depends on no
//! crate of the workspace, so every crate and tool can use it.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::io::{self, Read};

use sha2::{Digest, Sha256};

/// The SHA-256 of `bytes`, as 64 lowercase hexadecimal digits.
pub fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// The SHA-256 of all the bytes of `reader`, as 64 lowercase hexadecimal digits. It reads
/// in small pieces, so a large file never is in memory. A read error stops the hash.
pub fn sha256_hex_of(mut reader: impl Read) -> io::Result<String> {
    let mut hasher = Sha256::new();
    io::copy(&mut reader, &mut hasher)?;
    Ok(format!("{:x}", hasher.finalize()))
}

/// The 64-bit FNV-1a hash of `bytes`. It never changes between versions of Rust, unlike
/// `std::hash`, so a stored value stays valid.
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash = Fnv1a64::new();
    hash.write(bytes);
    hash.finish()
}

/// The 32-bit FNV-1a hash of `bytes`.
pub fn fnv1a_32(bytes: &[u8]) -> u32 {
    let mut hash = Fnv1a32::new();
    hash.write(bytes);
    hash.finish()
}

/// The 64-bit FNV-1a hash of bytes that come in parts: the hash of the parts is the hash
/// of their concatenation.
#[derive(Debug, Clone, Copy)]
pub struct Fnv1a64(u64);

impl Fnv1a64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    pub fn new() -> Fnv1a64 {
        Fnv1a64(Self::OFFSET)
    }

    pub fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(Self::PRIME);
        }
    }

    pub fn finish(&self) -> u64 {
        self.0
    }
}

impl Default for Fnv1a64 {
    fn default() -> Fnv1a64 {
        Fnv1a64::new()
    }
}

/// The 32-bit FNV-1a hash of bytes that come in parts.
#[derive(Debug, Clone, Copy)]
pub struct Fnv1a32(u32);

impl Fnv1a32 {
    const OFFSET: u32 = 0x811c_9dc5;
    const PRIME: u32 = 0x0100_0193;

    pub fn new() -> Fnv1a32 {
        Fnv1a32(Self::OFFSET)
    }

    pub fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u32::from(*byte)).wrapping_mul(Self::PRIME);
        }
    }

    pub fn finish(&self) -> u32 {
        self.0
    }
}

impl Default for Fnv1a32 {
    fn default() -> Fnv1a32 {
        Fnv1a32::new()
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
