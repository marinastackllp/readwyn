use ryn_sync::{Credentials, DeveloperKey, PendingAuth};

#[test]
fn mut_credentials_debug_names_the_type_and_hides_the_tokens() {
    let credentials = Credentials {
        token: "user-token".to_owned(),
        secret: "user-secret".to_owned(),
    };
    let text = format!("{credentials:?}");
    assert_eq!(text, "Credentials { .. }");
}

#[test]
fn mut_pending_auth_debug_shows_the_url_and_hides_the_tokens() {
    let pending = PendingAuth {
        url: "https://www.goodreads.com/oauth/authorize?oauth_token=abc".to_owned(),
        token: "request-token".to_owned(),
        secret: "request-secret".to_owned(),
    };
    let text = format!("{pending:?}");
    assert!(text.starts_with("PendingAuth {"), "{text}");
    assert!(
        text.contains("https://www.goodreads.com/oauth/authorize?oauth_token=abc"),
        "{text}"
    );
    assert!(!text.contains("request-token"), "{text}");
    assert!(!text.contains("request-secret"), "{text}");
}

#[test]
fn mut_developer_key_debug_tells_placeholder_and_hides_the_key() {
    let key = DeveloperKey {
        key: "real-developer-key".to_owned(),
        secret: "real-developer-secret".to_owned(),
    };
    let text = format!("{key:?}");
    assert_eq!(text, "DeveloperKey { placeholder: false, .. }");
    assert_eq!(
        format!("{:?}", DeveloperKey::placeholder()),
        "DeveloperKey { placeholder: true, .. }"
    );
}
