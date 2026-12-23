use std::fmt::Write;

#[derive(Clone, Copy)]
struct Rules {
    marker: u8,
    plus_is_space: bool,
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

pub fn decode_strict(text: &str) -> Option<String> {
    let (bytes, whole) = scan(text.as_bytes(), PERCENT);
    whole.then(|| String::from_utf8(bytes).ok()).flatten()
}

pub fn decode_signed(text: &str) -> Vec<u8> {
    let rules = Rules {
        signed: true,
        ..PERCENT
    };
    scan(text.as_bytes(), rules).0
}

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

pub fn encode(text: &str) -> String {
    encode_where(text, |c| {
        c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_' | '~')
    })
}

pub fn encode_form(text: &str) -> String {
    encode(text).replace("%20", "+")
}

pub fn encode_path(path: &str) -> String {
    encode_where(path, |c| {
        !c.is_control()
            && !matches!(
                c,
                ' ' | '"' | '<' | '>' | '\\' | '^' | '`' | '{' | '|' | '}' | '%'
            )
    })
}

/// Encode the fragment apart, and join it with `#`. A `:` in the first segment would make it a
/// scheme (RFC 3986, 4.2).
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
