//! VNC authentication (RFC 6143, 7.2.2).
//!
//! The server sends a challenge of 16 bytes. The client encrypts it with DES in ECB mode
//! (two blocks of 8 bytes). The key is the password: its first 8 bytes, padded with zero
//! bytes. The VNC servers read each key byte with the bit order reversed, so the client
//! reverses the bits of each byte before it uses the key.

pub fn response(password: &str, challenge: &[u8; 16]) -> [u8; 16] {
    use des::Des;
    use des::cipher::generic_array::GenericArray;
    use des::cipher::{BlockEncrypt, KeyInit};

    let mut key = [0u8; 8];
    for (slot, byte) in key.iter_mut().zip(password.bytes()) {
        *slot = byte.reverse_bits();
    }
    let cipher = Des::new(GenericArray::from_slice(&key));
    let mut out = *challenge;
    for block in out.chunks_exact_mut(8) {
        cipher.encrypt_block(GenericArray::from_mut_slice(block));
    }
    out
}

#[cfg(test)]
#[path = "auth_tests.rs"]
mod tests;
