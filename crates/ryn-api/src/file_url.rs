//! `file://` URLs: the form in which the system and a second start of the app name a
//! book file (`docs/reading/reader.md`, "A book file from the desktop").
//!
//! On Unix, a path is bytes, and each byte that is not plain becomes `%XX`. On Windows, a
//! path is WTF-16: the URL holds its WTF-8 bytes, so a name with an unpaired surrogate
//! goes there and back. A drive path `C:\a\b` is `file:///C:/a/b`, and a UNC path
//! `\\host\share\a` is `file://host/share/a`.

use std::path::{Path, PathBuf};

/// The characters that a path keeps in a URL, beside letters and digits.
const PLAIN: &[u8] = b"/-._~";

/// Appends the bytes to the URL, each byte that is not plain as `%XX`.
fn push_encoded(url: &mut String, bytes: &[u8]) {
    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || PLAIN.contains(&byte) {
            url.push(byte as char);
        } else {
            url.push_str(&format!("%{byte:02X}"));
        }
    }
}

/// The bytes of a URL path with each `%XX` decoded. A broken escape stays as it is.
fn decode(rest: &str) -> Vec<u8> {
    let bytes = rest.as_bytes();
    let mut path = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = (bytes[at] == b'%')
            .then(|| bytes.get(at + 1..at + 3))
            .flatten()
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        match hex {
            Some(byte) => {
                path.push(byte);
                at += 3;
            }
            None => {
                path.push(bytes[at]);
                at += 1;
            }
        }
    }
    path
}

/// The URL of the absolute path `path`.
pub fn file_url(path: &Path) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let mut url = String::from("file://");
        push_encoded(&mut url, path.as_os_str().as_bytes());
        url
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = path.as_os_str().encode_wide().collect();
        windows_file_url(&wide)
    }
}

/// The path of a `file://` URL of this computer. A URL of another scheme or of another
/// host, a relative path, and a path with a NUL byte give `None`. On Windows, a URL of
/// another host is a UNC path, and a URL whose bytes are not WTF-8 gives `None`.
pub fn file_url_path(url: &str) -> Option<PathBuf> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let rest = url.strip_prefix("file://")?;
        let rest = rest.strip_prefix("localhost").unwrap_or(rest);
        if !rest.starts_with('/') {
            return None;
        }
        let path = decode(rest);
        if path.contains(&0) {
            return None;
        }
        Some(PathBuf::from(std::ffi::OsString::from_vec(path)))
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        windows_url_path(url).map(|wide| PathBuf::from(std::ffi::OsString::from_wide(&wide)))
    }
}

/// The URL of a Windows path in WTF-16. A verbatim prefix (`\\?\C:\`, `\\?\UNC\`) goes.
#[cfg(any(windows, test))]
fn windows_file_url(wide: &[u16]) -> String {
    let bytes = wtf8(wide);
    let mut text: &[u8] = &bytes;
    let mut unc = false;
    if let Some(rest) = text.strip_prefix(br"\\?\UNC\") {
        text = rest;
        unc = true;
    } else if let Some(rest) = text.strip_prefix(br"\\?\") {
        text = rest;
    } else if let Some(rest) = text.strip_prefix(br"\\") {
        text = rest;
        unc = true;
    }
    let slashed: Vec<u8> = text
        .iter()
        .map(|&b| if b == b'\\' { b'/' } else { b })
        .collect();
    let mut url = String::from("file://");
    if unc {
        // The host and the rest: file://host/share/a.
        push_encoded(&mut url, &slashed);
    } else if slashed.len() >= 2 && slashed[0].is_ascii_alphabetic() && slashed[1] == b':' {
        url.push('/');
        url.push(char::from(slashed[0]));
        url.push(':');
        push_encoded(&mut url, &slashed[2..]);
    } else {
        // A path without a drive: as it is, after a slash.
        if slashed.first() != Some(&b'/') {
            url.push('/');
        }
        push_encoded(&mut url, &slashed);
    }
    url
}

/// The WTF-16 path of a `file://` URL on Windows.
#[cfg(any(windows, test))]
fn windows_url_path(url: &str) -> Option<Vec<u16>> {
    let rest = url.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let bytes = decode(rest);
    if bytes.contains(&0) {
        return None;
    }
    let path: Vec<u8> = if let Some(local) = bytes.strip_prefix(b"/") {
        // file:///C:/a: a drive path.
        if local.len() < 2 || !local[0].is_ascii_alphabetic() || local[1] != b':' {
            return None;
        }
        if local.len() > 2 && local[2] != b'/' {
            return None;
        }
        let mut path = local.to_vec();
        if path.len() == 2 {
            path.push(b'/');
        }
        path
    } else {
        // file://host/share/a: a UNC path.
        if bytes.is_empty() || bytes.first() == Some(&b'/') {
            return None;
        }
        let mut path = b"//".to_vec();
        path.extend_from_slice(&bytes);
        path
    };
    let path: Vec<u8> = path
        .into_iter()
        .map(|b| if b == b'/' { b'\\' } else { b })
        .collect();
    from_wtf8(&path)
}

/// The WTF-8 bytes of WTF-16: UTF-8, with an unpaired surrogate as its three bytes.
#[cfg(any(windows, test))]
fn wtf8(wide: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(wide.len());
    for unit in char::decode_utf16(wide.iter().copied()) {
        match unit {
            Ok(c) => {
                let mut buf = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
            }
            Err(e) => {
                let s = u32::from(e.unpaired_surrogate());
                out.push(0xE0 | (s >> 12) as u8);
                out.push(0x80 | ((s >> 6) & 0x3F) as u8);
                out.push(0x80 | (s & 0x3F) as u8);
            }
        }
    }
    out
}

/// The WTF-16 of WTF-8 bytes, or `None` if the bytes are not WTF-8.
#[cfg(any(windows, test))]
fn from_wtf8(bytes: &[u8]) -> Option<Vec<u16>> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let b0 = bytes[at];
        let (len, min) = match b0 {
            0x00..=0x7F => (1, 0),
            0xC2..=0xDF => (2, 0x80),
            0xE0..=0xEF => (3, 0x800),
            0xF0..=0xF4 => (4, 0x1_0000),
            _ => return None,
        };
        let seq = bytes.get(at..at + len)?;
        let mut cp = if len == 1 {
            u32::from(b0)
        } else {
            u32::from(b0) & (0x7F >> len)
        };
        for &b in &seq[1..] {
            if b & 0xC0 != 0x80 {
                return None;
            }
            cp = (cp << 6) | u32::from(b & 0x3F);
        }
        if cp < min || cp > 0x10_FFFF {
            return None;
        }
        if cp >= 0x1_0000 {
            let v = cp - 0x1_0000;
            out.push(0xD800 | (v >> 10) as u16);
            out.push(0xDC00 | (v & 0x3FF) as u16);
        } else {
            // A surrogate here is unpaired in the source: WTF-8 keeps it.
            out.push(cp as u16);
        }
        at += len;
    }
    Some(out)
}

#[cfg(test)]
#[path = "file_url_tests.rs"]
mod tests;
