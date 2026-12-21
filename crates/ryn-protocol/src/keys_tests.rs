use super::*;

const EXPORTER: Exporter = [3; 32];

fn vector(name: &str) -> Vec<u8> {
    let path = format!("{}/src/testdata/mldsa65/{name}", env!("CARGO_MANIFEST_DIR"));
    hex::decode(std::fs::read_to_string(&path).unwrap().trim()).unwrap()
}

#[test]
fn mldsa65_makes_the_public_key_of_the_nist_vector_from_its_seed() {
    let seed = vector("keygen-26.seed");
    let pair = PqdsaKeyPair::from_seed(&ML_DSA_65_SIGNING, &seed).unwrap();
    assert_eq!(
        pair.public_key().as_ref(),
        vector("keygen-26.pk").as_slice()
    );
}

#[test]
fn mldsa65_accepts_the_signature_of_the_nist_vector_and_nothing_else() {
    let public = vector("siggen-44.pk");
    let message = vector("siggen-44.message");
    let signature = vector("siggen-44.signature");
    assert_eq!(public.len(), MLDSA65_PUBLIC_LEN);
    assert_eq!(signature.len(), MLDSA65_SIGNATURE_LEN);
    assert!(verify_mldsa65(&public, &message, &signature));
    let mut other = message.clone();
    other[0] ^= 1;
    assert!(!verify_mldsa65(&public, &other, &signature));
    let mut forged = signature.clone();
    forged[100] ^= 1;
    assert!(!verify_mldsa65(&public, &message, &forged));
    assert!(!verify_mldsa65(&public, &message, &signature[..3308]));
}

#[test]
fn a_proof_needs_both_signatures() {
    let key = HybridKey::generate();
    let public = key.public();
    assert!(public.is_valid());
    assert_eq!(public.kind, KEY_TYPE);
    let message = login_message(&EXPORTER, "server", "mac");
    let signature = key.sign(&message);
    assert!(verify(&public, &message, &signature));
    assert!(!verify(
        &public,
        &login_message(&[4; 32], "server", "mac"),
        &signature
    ));
    // A right Ed25519 signature with a wrong ML-DSA-65 signature fails, and the
    // other way round.
    let other = HybridKey::generate();
    let theirs = other.sign(&message);
    let half = Signature {
        ed25519: signature.ed25519.clone(),
        mldsa65: theirs.mldsa65.clone(),
    };
    assert!(!verify(&public, &message, &half));
    let half = Signature {
        ed25519: theirs.ed25519.clone(),
        mldsa65: signature.mldsa65.clone(),
    };
    assert!(!verify(&public, &message, &half));
    let mixed = PublicKey {
        mldsa65: other.public().mldsa65,
        ..public.clone()
    };
    assert!(!verify(&mixed, &message, &signature));
    let typed = PublicKey {
        kind: "ed25519".into(),
        ..public.clone()
    };
    assert!(!typed.is_valid());
    assert!(!verify(&typed, &message, &signature));
}

#[test]
fn a_key_survives_its_secret_text() {
    let key = HybridKey::generate();
    let text = key.secret();
    assert!(text.contains(KEY_TYPE));
    let again = HybridKey::from_secret(&text).unwrap();
    assert_eq!(again.public(), key.public());
    assert_eq!(key.clone().public(), key.public());
    let message = server_message(&EXPORTER, "a");
    assert!(verify(&key.public(), &message, &again.sign(&message)));
    assert!(HybridKey::from_secret("abc").is_none());
    assert!(HybridKey::from_secret(&text.replace(KEY_TYPE, "ed25519")).is_none());
}

#[test]
fn the_messages_of_the_handshake_differ() {
    assert_ne!(
        server_message(&EXPORTER, "a"),
        login_message(&EXPORTER, "a", "")
    );
    assert!(server_message(&EXPORTER, "a").starts_with(b"readwyn-server\n0303"));
}

#[test]
fn codes_have_six_digits() {
    for _ in 0..100 {
        let code = random_code();
        assert_eq!(code.len(), 6);
        assert!(code.bytes().all(|b| b.is_ascii_digit()));
    }
}
