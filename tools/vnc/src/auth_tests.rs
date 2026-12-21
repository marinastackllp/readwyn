use super::*;

// The vector comes from `openssl enc -des-ecb -nopad` with the key 0e86ceceeef64e26:
// "password" with the bits of each byte reversed.
#[test]
fn the_response_is_the_challenge_encrypted_with_the_reversed_password() {
    let challenge: [u8; 16] = core::array::from_fn(|i| i as u8);
    assert_eq!(
        hex::encode(response("password", &challenge)),
        "b866924125c8eebb9debc1db61c538e2"
    );
}

#[test]
fn a_password_longer_than_8_bytes_uses_its_first_8_bytes() {
    let challenge: [u8; 16] = core::array::from_fn(|i| i as u8);
    assert_eq!(
        response("password-and-more", &challenge),
        response("password", &challenge)
    );
}

#[test]
fn a_short_password_is_padded_with_zero_bytes() {
    let challenge = [7u8; 16];
    assert_ne!(response("pw", &challenge), response("pw2", &challenge));
    assert_eq!(response("pw", &challenge), response("pw\0", &challenge));
}
