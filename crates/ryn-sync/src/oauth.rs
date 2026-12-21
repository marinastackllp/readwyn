//! OAuth 1.0a request signing with HMAC-SHA1 (RFC 5849).

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use hmac::{Hmac, Mac};
use ryn_http::{Method, parse_form};
use ryn_parse::percent;
use sha1::Sha1;

/// The source of the OAuth timestamp and nonce. Tests use a fixed clock, so signatures
/// are deterministic.
pub trait OAuthClock: Send + Sync {
    /// Seconds since the Unix epoch.
    fn timestamp(&self) -> u64;
    /// A string that is unique for each request.
    fn nonce(&self) -> String;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SystemOAuthClock;

impl OAuthClock for SystemOAuthClock {
    fn timestamp(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    /// 32 hex digits. `RandomState` has random keys for each process, and the counter and
    /// the time make each value distinct.
    fn nonce(&self) -> String {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let count = COUNTER.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut first = RandomState::new().build_hasher();
        first.write_u64(count);
        first.write_u128(nanos);
        let mut second = RandomState::new().build_hasher();
        second.write_u64(first.finish());
        second.write_u64(count);
        format!("{:016x}{:016x}", first.finish(), second.finish())
    }
}

/// The signing keys for one request. `token` is `None` for a request that only the
/// consumer signs (the request-token step).
pub struct SigningKeys<'a> {
    pub consumer_key: &'a str,
    pub consumer_secret: &'a str,
    pub token: Option<&'a str>,
    pub token_secret: &'a str,
}

/// The signature base string (RFC 5849 section 3.4.1). `url` has no query. `params` are
/// all request parameters: the query, the form body, and the `oauth_*` parameters except
/// `oauth_signature`.
pub fn signature_base_string(method: Method, url: &str, params: &[(String, String)]) -> String {
    let mut encoded: Vec<(String, String)> = params
        .iter()
        .map(|(k, v)| (percent::encode(k), percent::encode(v)))
        .collect();
    encoded.sort();
    let normalized = encoded
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");
    format!(
        "{}&{}&{}",
        method.as_str(),
        percent::encode(url),
        percent::encode(&normalized)
    )
}

/// The HMAC-SHA1 signature of a base string, in Base64 (RFC 5849 section 3.4.2).
pub fn hmac_sha1_signature(base_string: &str, consumer_secret: &str, token_secret: &str) -> String {
    let key = format!(
        "{}&{}",
        percent::encode(consumer_secret),
        percent::encode(token_secret)
    );
    let mut mac =
        Hmac::<Sha1>::new_from_slice(key.as_bytes()).expect("HMAC accepts a key of any length");
    mac.update(base_string.as_bytes());
    BASE64.encode(mac.finalize().into_bytes())
}

/// The value of the `Authorization` header for a request. `url` can have a query. `form`
/// is the decoded `application/x-www-form-urlencoded` body, or empty.
pub fn authorization_header(
    method: Method,
    url: &str,
    form: &[(String, String)],
    keys: &SigningKeys<'_>,
    clock: &dyn OAuthClock,
) -> String {
    let (base_url, query) = match url.split_once('?') {
        Some((base, query)) => (base, parse_form(query)),
        None => (url, Vec::new()),
    };
    let mut oauth = vec![
        (
            "oauth_consumer_key".to_owned(),
            keys.consumer_key.to_owned(),
        ),
        ("oauth_nonce".to_owned(), clock.nonce()),
        ("oauth_signature_method".to_owned(), "HMAC-SHA1".to_owned()),
        ("oauth_timestamp".to_owned(), clock.timestamp().to_string()),
    ];
    if let Some(token) = keys.token {
        oauth.push(("oauth_token".to_owned(), token.to_owned()));
    }
    oauth.push(("oauth_version".to_owned(), "1.0".to_owned()));

    let mut params = oauth.clone();
    params.extend(query);
    params.extend(form.iter().cloned());
    let base = signature_base_string(method, base_url, &params);
    let signature = hmac_sha1_signature(&base, keys.consumer_secret, keys.token_secret);
    oauth.push(("oauth_signature".to_owned(), signature));
    oauth.sort();

    let fields = oauth
        .iter()
        .map(|(k, v)| format!("{}=\"{}\"", percent::encode(k), percent::encode(v)))
        .collect::<Vec<_>>()
        .join(", ");
    // Not UI text: a header of OAuth.
    format!("OAuth {fields}")
}

#[cfg(test)]
#[path = "oauth_tests.rs"]
mod tests;
