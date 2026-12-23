use std::ops::Range;

use ryn_api::Timestamp;

use crate::markup::instruction_end;
use crate::{Cover, Token, Tokenizer, local_name};

/// calibre writes the year 101 for an undefined date, and a published date as local midnight of its
/// computer in UTC. A date with another offset comes from another program, which wrote its own day.
pub fn normalize_date(text: &str) -> Option<String> {
    normalize_date_at(text, ryn_api::local_offset)
}

pub fn publication_date<'e, T>(
    events_and_dates: impl IntoIterator<Item = (Option<&'e str>, T)>,
) -> Option<T> {
    let mut other = None;
    for (event, date) in events_and_dates {
        let event = event.map(str::to_ascii_lowercase);
        if event.as_deref().is_none_or(|e| e.contains("publication")) {
            return Some(date);
        }
        if other.is_none() && event.is_some_and(|e| !e.contains("modification")) {
            other = Some(date);
        }
    }
    other
}

fn normalize_date_at(text: &str, offset_at: impl Fn(i64) -> i64) -> Option<String> {
    let text = text.trim();
    if let Some(instant) = Timestamp::parse_rfc3339(text) {
        let in_utc = ["Z", "z", "+00:00", "-00:00"];
        if !in_utc.iter().any(|offset| text.ends_with(offset)) {
            return text.get(..10).and_then(date_part);
        }
        return date_part(&instant.entered_date(offset_at));
    }
    date_part(text)
}

fn date_part(text: &str) -> Option<String> {
    let text = text.strip_prefix("D:").unwrap_or(text).as_bytes();
    let (year, rest) = take_digits(text, 4, 4)?;
    let (month, day) = match rest.first() {
        Some(b'-' | b'/') => {
            let (month, rest) = take_digits(&rest[1..], 1, 2)?;
            match rest.first() {
                Some(b'-' | b'/') => {
                    let (day, rest) = take_digits(&rest[1..], 1, 2)?;
                    ends_date(rest)?;
                    (month, day)
                }
                _ => {
                    ends_date(rest)?;
                    (month, 1)
                }
            }
        }
        Some(c) if c.is_ascii_digit() => {
            let (month, rest) = take_digits(rest, 2, 2)?;
            if rest.first().is_some_and(u8::is_ascii_digit) {
                let (day, _) = take_digits(rest, 2, 2)?;
                (month, day)
            } else {
                ends_date(rest)?;
                (month, 1)
            }
        }
        _ => {
            ends_date(rest)?;
            (1, 1)
        }
    };
    if year < 1000 || !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

fn take_digits(text: &[u8], min: usize, max: usize) -> Option<(u32, &[u8])> {
    let len = text
        .iter()
        .take(max)
        .take_while(|c| c.is_ascii_digit())
        .count();
    if len < min {
        return None;
    }
    let value = text[..len]
        .iter()
        .fold(0u32, |acc, c| acc * 10 + u32::from(c - b'0'));
    Some((value, &text[len..]))
}

fn ends_date(rest: &[u8]) -> Option<()> {
    match rest.first() {
        None => Some(()),
        Some(c) if c.is_ascii_digit() || c.is_ascii_alphabetic() && *c != b'T' => None,
        Some(_) => Some(()),
    }
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub fn normalize_isbn(text: &str) -> Option<String> {
    let lower = text.trim().to_ascii_lowercase();
    let rest = lower.strip_prefix("urn:").unwrap_or(&lower);
    let Some(rest) = rest.strip_prefix("isbn") else {
        return isbn_characters(rest);
    };
    let label = rest.trim_start_matches(is_isbn_separator);
    label
        .strip_prefix("13")
        .or_else(|| label.strip_prefix("10"))
        .filter(|number| number.starts_with(|c: char| c == ':' || c.is_whitespace()))
        .and_then(isbn_characters)
        .or_else(|| isbn_characters(rest))
}

fn is_isbn_separator(c: char) -> bool {
    matches!(c, '-' | ':' | '\u{2010}'..='\u{2015}') || c.is_whitespace()
}

fn isbn_characters(text: &str) -> Option<String> {
    let mut isbn = String::new();
    for c in text.chars() {
        match c {
            '0'..='9' => isbn.push(c),
            'x' => isbn.push('X'),
            c if is_isbn_separator(c) => {}
            _ => return None,
        }
    }
    let x_ok = !isbn[..isbn.len().saturating_sub(1)].contains('X');
    match isbn.len() {
        10 if x_ok => Some(isbn),
        13 if !isbn.contains('X') => Some(isbn),
        _ => None,
    }
}

pub fn is_valid_isbn(isbn: &str) -> bool {
    let digits: Vec<u32> = isbn
        .chars()
        .map(|c| {
            if c == 'X' {
                10
            } else {
                c.to_digit(10).unwrap_or(99)
            }
        })
        .collect();
    if digits.iter().any(|&d| d > 10) {
        return false;
    }
    match digits.len() {
        10 => {
            if digits[..9].contains(&10) {
                return false;
            }
            let sum: u32 = digits
                .iter()
                .enumerate()
                .map(|(i, d)| (10 - i as u32) * d)
                .sum();
            sum.is_multiple_of(11)
        }
        13 => {
            if digits.contains(&10) {
                return false;
            }
            let sum: u32 = digits
                .iter()
                .enumerate()
                .map(|(i, d)| if i % 2 == 0 { *d } else { 3 * d })
                .sum();
            sum.is_multiple_of(10)
        }
        _ => false,
    }
}

/// Give the value as it comes, before the clean text rule: a removed hidden character can join two
/// parts into another ISBN.
pub fn checked_isbn(value: &str) -> Option<String> {
    let isbn = normalize_isbn(value)?;
    let prefix = isbn.len() == 10 || isbn.starts_with("978") || isbn.starts_with("979");
    (prefix && is_valid_isbn(&isbn)).then_some(isbn)
}

pub fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

const PREFIX_SCHEMES: [&str; 11] = [
    "goodreads",
    "amazon",
    "google",
    "asin",
    "mobi-asin",
    "doi",
    "calibre",
    "kobo",
    "barnesnoble",
    "issn",
    "isbn",
];

pub fn classify_identifier(scheme: Option<&str>, value: &str) -> Option<(String, String)> {
    let value = value.trim();
    if value.is_empty() {
        return None;
    }
    let isbn = |v: &str| normalize_isbn(v).map(|v| ("isbn".to_owned(), v));
    let lower = value.to_ascii_lowercase();
    let uuid = |v: &str| {
        let lower = v.to_ascii_lowercase();
        let start = lower
            .strip_prefix("urn:uuid:")
            .or_else(|| lower.strip_prefix("uuid:"))
            .map_or(0, |rest| v.len() - rest.len());
        Some(("uuid".to_owned(), v[start..].trim().to_owned()))
    };
    match scheme.map(|s| s.trim().to_ascii_lowercase()) {
        Some(s) if s == "isbn" || s == "15" || s == "02" => isbn(value),
        Some(s) if s == "uuid" => uuid(value),
        Some(s) if !s.is_empty() => Some((s, value.to_owned())),
        _ => {
            if lower.starts_with("urn:isbn:") || lower.starts_with("isbn:") {
                isbn(value)
            } else if lower.starts_with("urn:uuid:") || lower.starts_with("uuid:") {
                uuid(value)
            } else if let Some((prefix, rest)) = lower.split_once(':')
                && PREFIX_SCHEMES.contains(&prefix)
            {
                let rest = value[value.len() - rest.len()..].trim();
                (!rest.is_empty()).then(|| (prefix.to_owned(), rest.to_owned()))
            } else {
                normalize_isbn(value)
                    .filter(|v| is_valid_isbn(v))
                    .map(|v| ("isbn".to_owned(), v))
            }
        }
    }
}

pub fn decode_cp1252(bytes: &[u8]) -> String {
    const HIGH: [char; 32] = [
        '\u{20AC}', '\u{81}', '\u{201A}', '\u{192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{2C6}', '\u{2030}', '\u{160}', '\u{2039}', '\u{152}', '\u{8D}', '\u{17D}',
        '\u{8F}', '\u{90}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}',
        '\u{2014}', '\u{2DC}', '\u{2122}', '\u{161}', '\u{203A}', '\u{153}', '\u{9D}', '\u{17E}',
        '\u{178}',
    ];
    bytes
        .iter()
        .map(|&b| match b {
            0x80..=0x9F => HIGH[usize::from(b - 0x80)],
            _ => char::from(b),
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WideForm {
    Utf16 { big_endian: bool },
    Utf32 { big_endian: bool },
}

/// The first bytes of the XML specification, appendix F. `FF FE 00 00` is the mark of UTF-32LE, so
/// it comes before `FF FE`.
fn wide_form(bytes: &[u8]) -> Option<(WideForm, usize)> {
    use WideForm::{Utf16, Utf32};
    let head = bytes.get(..4).unwrap_or(bytes);
    let found = match head {
        [0xFF, 0xFE, 0, 0] => (Utf32 { big_endian: false }, 4),
        [0, 0, 0xFE, 0xFF] => (Utf32 { big_endian: true }, 4),
        [0xFE, 0xFF, ..] => (Utf16 { big_endian: true }, 2),
        [0xFF, 0xFE, ..] => (Utf16 { big_endian: false }, 2),
        [b'<', 0, 0, 0] => (Utf32 { big_endian: false }, 0),
        [0, 0, 0, b'<'] => (Utf32 { big_endian: true }, 0),
        [b'<', 0, b'?', 0] => (Utf16 { big_endian: false }, 0),
        [0, b'<', 0, b'?'] => (Utf16 { big_endian: true }, 0),
        _ => return None,
    };
    Some(found)
}

fn is_wide_text(bytes: &[u8]) -> bool {
    wide_form(bytes).is_some()
}

/// A name of UTF-16 counts as UTF-8: a text whose declaration reads as ASCII is not in UTF-16.
fn declared_encoding(bytes: &[u8]) -> Option<&'static encoding_rs::Encoding> {
    let head = &bytes[..bytes.len().min(DECLARATION_HEAD)];
    let lower = head.to_ascii_lowercase();
    let key_end = xml_encoding_key(&lower).or_else(|| charset_key(&lower))?;
    encoding_rs::Encoding::for_label(&head[label_after(head, key_end)?])
        .map(|e| e.output_encoding())
}

/// The end of the key `encoding` of the XML declaration in a text in lower case.
fn xml_encoding_key(lower: &[u8]) -> Option<usize> {
    let start = lower.iter().position(|b| !b.is_ascii_whitespace())?;
    if !lower[start..].starts_with(b"<?xml") {
        return None;
    }
    let end = lower[start..]
        .windows(2)
        .position(|w| w == b"?>")
        .map_or(lower.len(), |e| start + e);
    find_bytes(&lower[start..end], b"encoding").map(|at| start + at + b"encoding".len())
}

fn charset_key(lower: &[u8]) -> Option<usize> {
    find_bytes(lower, b"charset").map(|at| at + b"charset".len())
}

fn label_after(text: &[u8], key_end: usize) -> Option<Range<usize>> {
    let rest = text[key_end..]
        .trim_ascii_start()
        .strip_prefix(b"=")?
        .trim_ascii_start();
    let rest = rest
        .strip_prefix(b"\"")
        .or_else(|| rest.strip_prefix(b"'"))
        .unwrap_or(rest);
    let label_end = rest
        .iter()
        .position(|b| !(b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':')))
        .unwrap_or(rest.len());
    let start = text.len() - rest.len();
    Some(start..start + label_end)
}

/// The HTML specification looks at 1,024 bytes.
const DECLARATION_HEAD: usize = 1024;

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// A text in Windows-1252 almost never holds one: its letters with accents are single bytes.
fn has_utf8_sequence(bytes: &[u8]) -> bool {
    bytes.utf8_chunks().any(|chunk| !chunk.valid().is_ascii())
}

pub fn decode_text_file(bytes: &[u8]) -> String {
    if let Some(rest) = ryn_parse::bytes::after_utf8_bom(bytes) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    if let Some((form, mark)) = wide_form(bytes) {
        let rest = &bytes[mark..];
        return match form {
            WideForm::Utf16 { big_endian } => {
                let units = rest.chunks_exact(2).map(|pair| {
                    if big_endian {
                        u16::from_be_bytes([pair[0], pair[1]])
                    } else {
                        u16::from_le_bytes([pair[0], pair[1]])
                    }
                });
                char::decode_utf16(units)
                    .map(|c| c.unwrap_or('\u{FFFD}'))
                    .collect()
            }
            WideForm::Utf32 { big_endian } => rest
                .chunks_exact(4)
                .map(|unit| {
                    let unit = [unit[0], unit[1], unit[2], unit[3]];
                    let value = if big_endian {
                        u32::from_be_bytes(unit)
                    } else {
                        u32::from_le_bytes(unit)
                    };
                    char::from_u32(value).unwrap_or('\u{FFFD}')
                })
                .collect(),
        };
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_owned();
    }
    match declared_encoding(bytes) {
        Some(encoding) if encoding == encoding_rs::UTF_8 => {
            String::from_utf8_lossy(bytes).into_owned()
        }
        Some(encoding) => encoding.decode_without_bom_handling(bytes).0.into_owned(),
        None if has_utf8_sequence(bytes) => String::from_utf8_lossy(bytes).into_owned(),
        None => decode_cp1252(bytes),
    }
}

/// A strict parser reads a text in the encoding that it names, not in UTF-8: each named encoding
/// of the text becomes `utf-8`.
pub fn encode_text_file(text: String) -> Vec<u8> {
    const CHARSET: &str = "@charset \"";
    let label = |part: Range<usize>, key: &str| {
        let bytes = text.as_bytes().get(part.clone())?;
        let at = find_bytes(&bytes.to_ascii_lowercase(), key.as_bytes())?;
        let label = label_after(bytes, at + key.len())?;
        Some(part.start + label.start..part.start + label.end)
    };
    let mut labels = Vec::new();
    if let Some(rest) = text.strip_prefix(CHARSET) {
        labels.extend(rest.find('"').map(|end| CHARSET.len()..CHARSET.len() + end));
    } else {
        let start = text.len() - text.trim_ascii_start().len();
        if text[start..].starts_with("<?xml") {
            let end = instruction_end(&text[start..]);
            labels.extend(label(start..start + end, "encoding"));
        }
        let mut tokens = Tokenizer::new(&text);
        while let Some(token) = tokens.next() {
            if let Token::Start { name, .. } = token {
                match local_name(name).as_str() {
                    "meta" => labels.extend(label(tokens.token_range(), "charset")),
                    "html" | "head" | "title" | "link" | "style" | "script" | "base" => {}
                    _ => break,
                }
            }
        }
    }
    labels.retain(|label| {
        let label = &text.as_bytes()[label.clone()];
        encoding_rs::Encoding::for_label(label) != Some(encoding_rs::UTF_8)
    });
    if labels.is_empty() {
        return text.into_bytes();
    }
    let mut out = Vec::with_capacity(text.len());
    let mut copied = 0;
    for label in labels {
        // The labels of a crafted text can overlap.
        if label.start < copied {
            continue;
        }
        out.extend_from_slice(&text.as_bytes()[copied..label.start]);
        out.extend_from_slice(b"utf-8");
        copied = label.end;
    }
    out.extend_from_slice(&text.as_bytes()[copied..]);
    out
}

const BINARY_HEAD: usize = 1024;

pub fn is_binary_document(data: &[u8]) -> bool {
    if image_extension(data).is_some() {
        return true;
    }
    if is_wide_text(data) {
        return false;
    }
    data.iter().take(BINARY_HEAD).any(|&b| b == 0)
}

/// A GIF header can stand before any bytes, for example an HTML page, so its first frame must
/// decode. A decode of each image of the other formats costs too much time.
pub fn checked_image_extension(bytes: &[u8]) -> Option<&'static str> {
    let extension = image_extension(bytes)?;
    let header = crate::raster::header(bytes)?;
    if header.pixels() > crate::MAX_COVER_PIXELS {
        return None;
    }
    if header.format == image::ImageFormat::Gif && !crate::raster::first_frame_decodes(bytes) {
        return None;
    }
    Some(extension)
}

pub fn checked_cover(bytes: Vec<u8>) -> Option<Cover> {
    let extension = checked_image_extension(&bytes)?;
    if !crate::raster::decodes(&bytes) {
        return None;
    }
    Some(Cover {
        bytes,
        extension: extension.to_owned(),
    })
}

pub fn cover_from_bytes(bytes: Vec<u8>) -> Option<Cover> {
    let extension = image_extension(&bytes)?;
    Some(Cover {
        bytes,
        extension: extension.to_owned(),
    })
}

/// An image under the pixel limit can take more: 8,000 x 8,000 pixels of RGBA with 16 bits take 512
/// MB.
pub const MAX_DECODED_IMAGE_BYTES: u64 = crate::MAX_COVER_PIXELS * 4;

pub fn decoded_image_bytes(bytes: &[u8]) -> Option<u64> {
    crate::raster::decoded_bytes(bytes)
}

/// The writers put the language into attributes and MOBI records without an escape, so a quote or a
/// `<` must not pass.
pub fn is_language_code(value: &str) -> bool {
    (1..=35).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn image_too_large(bytes: &[u8]) -> bool {
    decoded_image_bytes(bytes).is_some_and(|size| size > MAX_DECODED_IMAGE_BYTES)
}

#[cfg(test)]
#[path = "meta_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "meta_encodings_tests.rs"]
mod encodings_tests;
