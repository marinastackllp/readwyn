//! A web page can point a name of its own at this computer (DNS rebinding), and the browser sends
//! that name in `Host`.
//! No page on the internet can give an IP address, `localhost`, a `.local` name, or a name without
//! a dot.

use std::net::{Ipv4Addr, Ipv6Addr};

use ryn_api::{ApiError, ApiResult};
use ryn_text::text;

/// The names that the owner can add.
pub const MAX_NAMES: usize = 32;
/// In bytes (RFC 1035).
const MAX_NAME: usize = 253;
/// The part of a name between two dots, in bytes (RFC 1035).
const MAX_LABEL: usize = 63;

/// A request without `Host` (HTTP/1.0) is answered: a browser always sends it.
pub fn host_allowed(host: Option<&str>, names: &[String]) -> bool {
    let Some(host) = host else {
        return true;
    };
    let host = host.trim();
    if let Some(rest) = host.strip_prefix('[') {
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

fn is_port(port: &str) -> bool {
    (1..=5).contains(&port.len()) && port.bytes().all(|b| b.is_ascii_digit())
}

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
