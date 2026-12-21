//! Percent-encoding: `%` and two hexadecimal digits stand for one byte (RFC 3986, 2.1).
//!
//! The decoders differ in what they do with input that is not a clean escape:
//!
//! | Input | [`decode`] | [`decode_form`] | [`decode_strict`] | [`decode_signed`] |
//! |---|---|---|---|---|
//! | A broken escape: `%`, `%4`, `%zz` | stays | stays | `None` | stays |
//! | A sign: `%+4` | stays | `% 4` | `None` | the byte 4 |
//! | `+` | stays | a space | stays | stays |
//! | Bytes that are not UTF-8 | U+FFFD | U+FFFD | `None` | the bytes |
//!
//! Each caller keeps its decoder: a strict parser stays strict.
//!
//! The encoders: [`encode`] keeps only the unreserved characters of RFC 3986.
//! [`encode_path`] keeps `/`, `#`, `?`, `:`, and the letters of every script.
//! [`encode_file_path`] is [`encode_path`] that also encodes `#`, `?`, and `:`: a relative
//! path that names a file, without its fragment.

use std::fmt::Write;

#[derive(Clone, Copy)]
struct Rules {
    marker: u8,
    plus_is_space: bool,
    /// True if an escape can be a `+` and one digit, as `u8::from_str_radix` reads them.
    signed: bool,
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn escape_value(first: Option<&u8>, second: Option<&u8>, signed: bool) -> Option<u8> {
    let low = hex_digit(*second?)?;
    match *first? {
        b'+' if signed => Some(low),
        first => Some(hex_digit(first)? << 4 | low),
    }
}

/// The bytes of `text` with each escape decoded and each broken escape kept, and whether
/// every marker started a whole escape.
fn scan(text: &[u8], rules: Rules) -> (Vec<u8>, bool) {
    let mut out = Vec::with_capacity(text.len());
    let mut whole = true;
    let mut i = 0;
    while i < text.len() {
        let byte = text[i];
        if byte == rules.marker {
            match escape_value(text.get(i + 1), text.get(i + 2), rules.signed) {
                Some(value) => {
                    out.push(value);
                    i += 3;
                    continue;
                }
                None => whole = false,
            }
        }
        out.push(if byte == b'+' && rules.plus_is_space {
            b' '
        } else {
            byte
        });
        i += 1;
    }
    (out, whole)
}

const PERCENT: Rules = Rules {
    marker: b'%',
    plus_is_space: false,
    signed: false,
};

/// Decodes a path of a book. A `%` without two hexadecimal digits after it stays. Bytes
/// that are not UTF-8 become U+FFFD.
pub fn decode(text: &str) -> String {
    let (bytes, _) = scan(text.as_bytes(), PERCENT);
    String::from_utf8_lossy(&bytes).into_owned()
}

pub fn decode_form(text: &str) -> String {
    let rules = Rules {
        plus_is_space: true,
        ..PERCENT
    };
    let (bytes, _) = scan(text.as_bytes(), rules);
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Decodes text from outside that must be clean, for example a request of a reader app.
/// `None` for a broken escape, and for bytes that are not UTF-8. An escape is `%` and
/// exactly two hexadecimal digits: a sign such as the `+` of `%+A` is no digit.
pub fn decode_strict(text: &str) -> Option<String> {
    let (bytes, whole) = scan(text.as_bytes(), PERCENT);
    whole.then(|| String::from_utf8(bytes).ok()).flatten()
}

/// The bytes of a path as `u8::from_str_radix` reads each escape: `%+4` is the byte 4. A
/// broken escape stays. The caller says what bytes that are not UTF-8 mean.
pub fn decode_signed(text: &str) -> Vec<u8> {
    let rules = Rules {
        signed: true,
        ..PERCENT
    };
    scan(text.as_bytes(), rules).0
}

/// The bytes of `raw`, with `marker` and two hexadecimal digits as one byte. A marker
/// without them stays. A PDF name has `#` as its marker.
pub fn decode_marked(raw: &[u8], marker: u8) -> Vec<u8> {
    let rules = Rules { marker, ..PERCENT };
    scan(raw, rules).0
}

fn encode_where(text: &str, keep: impl Fn(char) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    let mut buffer = [0; 4];
    for c in text.chars() {
        if keep(c) {
            out.push(c);
        } else {
            for byte in c.encode_utf8(&mut buffer).bytes() {
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

/// Encodes a path segment or a query value: every byte except the unreserved characters
/// of RFC 3986 becomes `%XX`.
pub fn encode(text: &str) -> String {
    encode_where(text, |c| {
        c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_' | '~')
    })
}

pub fn encode_form(text: &str) -> String {
    // A `%` of the text is `%25`, so each `%20` of the result is a space.
    encode(text).replace("%20", "+")
}

/// Encodes the characters of a path that a URL cannot hold. Other characters stay, also
/// `/` and letters of every script.
pub fn encode_path(path: &str) -> String {
    encode_where(path, |c| {
        !c.is_control()
            && !matches!(
                c,
                ' ' | '"' | '<' | '>' | '\\' | '^' | '`' | '{' | '|' | '}' | '%'
            )
    })
}

/// Encodes the relative path of a file for a URL: as [`encode_path`], and also `#` and
/// `?`, which would start a fragment or a query, and `:`, which would make the first
/// segment a scheme (RFC 3986, 4.2). A file name can hold them (`C#.xhtml`,
/// `Plate 1: The Island.png`). Encode the path and its fragment apart, and join them
/// with `#`.
pub fn encode_file_path(path: &str) -> String {
    encode_where(path, |c| {
        !c.is_control()
            && !matches!(
                c,
                ' ' | '"' | '<' | '>' | '\\' | '^' | '`' | '{' | '|' | '}' | '%' | '#' | '?' | ':'
            )
    })
}

#[cfg(test)]
#[path = "percent_tests.rs"]
mod tests;
