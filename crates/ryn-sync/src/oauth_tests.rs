use super::*;

struct FixedClock;

impl OAuthClock for FixedClock {
    fn timestamp(&self) -> u64 {
        1318622958
    }

    fn nonce(&self) -> String {
        "kYjzVBB8Y0ZFabxSWbWovY3uYSQ2pTgmZeNu2VS4cg".to_owned()
    }
}

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect()
}

// The example inputs from the Twitter OAuth 1.0a documentation, "Creating a
// signature". These are public example values, not real credentials. The expected
// signature was computed independently with Python `hmac` from the same inputs and
// matches the documented value.
const URL: &str = "https://api.twitter.com/1.1/statuses/update.json";
const STATUS: &str = "Hello Ladies + Gentlemen, a signed OAuth request!";
const KEYS: SigningKeys<'static> = SigningKeys {
    consumer_key: "xvz1evFS4wEEPTGEFPHBog",
    consumer_secret: "kAcSOqF21Fu85e7zjz7ZN2U4ZRhfV3WpwPAoE3Z7kBw",
    token: Some("370773112-GmHxMAgYyLbNEtIKZeRNFsMKPR9EyMZeS9weJAEb"),
    token_secret: "LswwdoUaIvS8ltyTt5jkRh4J50vUPVVHtR2YPi5kE",
};
const EXPECTED_BASE: &str = "POST&https%3A%2F%2Fapi.twitter.com%2F1.1%2Fstatuses%2Fupdate.json&include_entities%3Dtrue%26oauth_consumer_key%3Dxvz1evFS4wEEPTGEFPHBog%26oauth_nonce%3DkYjzVBB8Y0ZFabxSWbWovY3uYSQ2pTgmZeNu2VS4cg%26oauth_signature_method%3DHMAC-SHA1%26oauth_timestamp%3D1318622958%26oauth_token%3D370773112-GmHxMAgYyLbNEtIKZeRNFsMKPR9EyMZeS9weJAEb%26oauth_version%3D1.0%26status%3DHello%2520Ladies%2520%252B%2520Gentlemen%252C%2520a%2520signed%2520OAuth%2520request%2521";
const EXPECTED_SIGNATURE: &str = "hCtSmYh+iHYCEqBWrE7C7hYmtUk=";

#[test]
fn base_string_matches_documented_example() {
    let params = pairs(&[
        ("status", STATUS),
        ("include_entities", "true"),
        ("oauth_consumer_key", KEYS.consumer_key),
        ("oauth_nonce", "kYjzVBB8Y0ZFabxSWbWovY3uYSQ2pTgmZeNu2VS4cg"),
        ("oauth_signature_method", "HMAC-SHA1"),
        ("oauth_timestamp", "1318622958"),
        ("oauth_token", KEYS.token.unwrap()),
        ("oauth_version", "1.0"),
    ]);
    assert_eq!(
        signature_base_string(Method::Post, URL, &params),
        EXPECTED_BASE
    );
}

#[test]
fn hmac_sha1_signature_matches_documented_example() {
    assert_eq!(
        hmac_sha1_signature(EXPECTED_BASE, KEYS.consumer_secret, KEYS.token_secret),
        EXPECTED_SIGNATURE
    );
}

#[test]
fn authorization_header_signs_query_and_form_parameters() {
    let header = authorization_header(
        Method::Post,
        &format!("{URL}?include_entities=true"),
        &pairs(&[("status", STATUS)]),
        &KEYS,
        &FixedClock,
    );
    assert!(header.starts_with("OAuth "), "{header}");
    assert!(
        header.contains(&format!(
            "oauth_signature=\"{}\"",
            percent::encode(EXPECTED_SIGNATURE)
        )),
        "{header}"
    );
    assert!(header.contains("oauth_token=\"370773112-GmHxMAgYyLbNEtIKZeRNFsMKPR9EyMZeS9weJAEb\""));
    assert!(header.contains("oauth_nonce=\"kYjzVBB8Y0ZFabxSWbWovY3uYSQ2pTgmZeNu2VS4cg\""));
    assert!(header.contains("oauth_timestamp=\"1318622958\""));
    assert!(header.contains("oauth_signature_method=\"HMAC-SHA1\""));
    assert!(header.contains("oauth_version=\"1.0\""));
}

#[test]
fn consumer_only_header_has_no_token() {
    let keys = SigningKeys {
        token: None,
        token_secret: "",
        ..KEYS
    };
    let header = authorization_header(Method::Get, URL, &[], &keys, &FixedClock);
    assert!(header.contains("oauth_consumer_key=\"xvz1evFS4wEEPTGEFPHBog\""));
    assert!(!header.contains("oauth_token"), "{header}");
    assert!(header.contains("oauth_signature=\""));
}

#[test]
fn system_clock_gives_current_time_and_distinct_nonces() {
    let clock = SystemOAuthClock;
    assert!(clock.timestamp() > 1_700_000_000);
    let a = clock.nonce();
    let b = clock.nonce();
    assert!(a.len() >= 16 && a.chars().all(|c| c.is_ascii_alphanumeric()));
    assert_ne!(a, b);
}
