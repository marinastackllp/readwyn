//! The names of this Mac that the catalogue answers (`docs/engine/server.md`, "Reader apps").
//!
//! A web page in a browser on the home network can point a name of its own at this Mac
//! (DNS rebinding) and send requests to the catalogue under that name. The browser sends
//! the name in `Host`. The catalogue answers only a name of this Mac: an IP address,
//! `localhost`, a `.local` name, a name without a dot, or a name of the list of the owner.
//! No web page on the internet can give the first four, because only this network
//! resolves them.
//!
//! Another `Host` gets HTTP 421 (`server-catalogue-other-name`) before the
//! authentication, with no `WWW-Authenticate`, so the browser shows no password box. The
//! setting "Other names" keeps at most [`MAX_NAMES`] names, and each must be a name of a
//! host ([`clean_names`]).

use std::net::{Ipv4Addr, Ipv6Addr};

use ryn_api::{ApiError, ApiResult};
use ryn_text::text;

/// The most other names that the owner can give. A home network has a few names for a
/// computer.
pub const MAX_NAMES: usize = 32;
/// The longest name of a host, in bytes (RFC 1035).
const MAX_NAME: usize = 253;
/// The longest part of a name between two dots, in bytes (RFC 1035).
const MAX_LABEL: usize = 63;

/// True if the catalogue answers a request with the header `Host` `host` (`None` if the
/// request has no `Host`). `names` is the list of the owner, as [`clean_names`] gives it.
/// A request without `Host` (HTTP/1.0) is answered: a browser always sends it.
pub fn host_allowed(host: Option<&str>, names: &[String]) -> bool {
    let Some(host) = host else {
        return true;
    };
    let host = host.trim();
    if let Some(rest) = host.strip_prefix('[') {
        // An IPv6 address, with or without a port.
        let Some((address, after)) = rest.split_once(']') else {
            return false;
        };
        let port_ok = after.is_empty() || after.strip_prefix(':').is_some_and(is_port);
        return port_ok && address.parse::<Ipv6Addr>().is_ok();
    }
    let name = match host.rsplit_once(':') {
        Some((name, port)) if is_port(port) => name,
        Some(_) => return false,
        None => host,
    };
    let name = name.to_ascii_lowercase();
    let name = name.strip_suffix('.').unwrap_or(&name);
    if name.parse::<Ipv4Addr>().is_ok() {
        return true;
    }
    if !is_name(name) {
        return false;
    }
    name == "localhost"
        || name.ends_with(".local")
        || !name.contains('.')
        || names.iter().any(|n| n == name)
}

/// The list of the owner as the server keeps it: each name trimmed, in lower case,
/// without a last dot, once, in the order of `names`. An empty name is left out. A name
/// that is not a name of a host, or more than [`MAX_NAMES`] names, give an error.
pub fn clean_names(names: &[String]) -> ApiResult<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for typed in names {
        let typed = typed.trim();
        let lower = typed.to_ascii_lowercase();
        let name = lower.strip_suffix('.').unwrap_or(&lower);
        if name.is_empty() && typed.is_empty() {
            continue;
        }
        if !is_name(name) {
            return Err(ApiError::invalid(text!(
                "server-catalogue-name-bad",
                name = typed
            )));
        }
        if !out.iter().any(|n| n == name) {
            out.push(name.to_owned());
        }
    }
    if out.len() > MAX_NAMES {
        return Err(ApiError::invalid(text!(
            "server-catalogue-names-too-many",
            count = MAX_NAMES
        )));
    }
    Ok(out)
}

/// True if `port` is the port of a `Host`: 1 to 5 digits.
fn is_port(port: &str) -> bool {
    (1..=5).contains(&port.len()) && port.bytes().all(|b| b.is_ascii_digit())
}

/// True if `name` (in lower case, without a last dot) is a name of a host: parts of 1 to
/// [`MAX_LABEL`] letters, digits, `-`, or `_` between dots, with no `-` at the start or
/// the end of a part, and at most [`MAX_NAME`] bytes in all.
fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME
        && name.split('.').all(|label| {
            (1..=MAX_LABEL).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        })
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
