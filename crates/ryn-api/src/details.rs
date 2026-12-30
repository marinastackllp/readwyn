use std::collections::BTreeMap;
use std::path::PathBuf;

use ryn_parse::{entities, markup};
use serde::{Deserialize, Serialize};

use crate::SeriesRef;
use crate::covers::{CoverOrigin, CoverSize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverImage {
    pub bytes: Vec<u8>,
    pub extension: String,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub origin: CoverOrigin,
    #[serde(default)]
    pub replaces: Option<CoverSize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoverSource {
    File(PathBuf),
    Pasted(Vec<u8>),
    BookFile,
    Fetch {
        query: Option<FetchQuery>,
    },
    FetchFrom {
        source: String,
        query: Option<FetchQuery>,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchQuery {
    pub title: String,
    pub authors: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BookEdit {
    pub title: Option<String>,
    pub authors: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub series: Option<Option<SeriesRef>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub publisher: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub pubdate: Option<Option<String>>,
    /// An ISO 639-2 code, for example `eng`. It becomes the first language of the book; the other
    /// languages stay.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub language: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub page_count: Option<Option<u32>>,
    pub genres: Option<Vec<String>>,
    pub tags: Option<Vec<String>>,
    /// HTML, or text as [`stored_description`] gives it, so that a `<` that the user typed stays
    /// text.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub description: Option<Option<String>>,
    pub identifiers: BTreeMap<String, Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub cover: Option<Option<CoverImage>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub spine: Option<Option<crate::SpineSource>>,
    /// A BCP 47 tag ("en-GB"; "en" is the system voice).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub voice: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub section: Option<Option<crate::Genre>>,
    #[serde(default)]
    pub fetched_from: Vec<String>,
    #[serde(default, skip_serializing_if = "SeenDetails::is_empty")]
    pub seen: SeenDetails,
}

/// The stored values that the user saw before the edit: a later change of another computer stays.
/// `None`: the value of the edit replaces the stored value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SeenDetails {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authors: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<SeriesRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genres: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

/// `null` is `Some(None)`. With `#[serde(default)]`, a missing field is `None`.
pub(crate) fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

impl SeenDetails {
    fn is_empty(&self) -> bool {
        *self == SeenDetails::default()
    }
}

impl BookEdit {
    pub fn is_empty(&self) -> bool {
        *self == BookEdit::default()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditReport {
    pub changed_fields: Vec<String>,
}

/// The ticked items of a book that is not in the library any more are in no count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedFound {
    pub saved: u32,
    pub changed_since: u32,
    pub covers_gone: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MetadataLookup {
    pub sources_used: Vec<String>,
    pub description: Option<String>,
    pub page_count: Option<u32>,
    pub genres: Vec<String>,
    pub identifiers: BTreeMap<String, String>,
    pub cover: Option<CoverImage>,
    #[serde(default)]
    pub field_sources: BTreeMap<String, String>,
}

fn month_name(month: usize) -> Option<&'static str> {
    Some(match month {
        1 => ryn_text::text!("details-month-1"),
        2 => ryn_text::text!("details-month-2"),
        3 => ryn_text::text!("details-month-3"),
        4 => ryn_text::text!("details-month-4"),
        5 => ryn_text::text!("details-month-5"),
        6 => ryn_text::text!("details-month-6"),
        7 => ryn_text::text!("details-month-7"),
        8 => ryn_text::text!("details-month-8"),
        9 => ryn_text::text!("details-month-9"),
        10 => ryn_text::text!("details-month-10"),
        11 => ryn_text::text!("details-month-11"),
        12 => ryn_text::text!("details-month-12"),
        _ => return None,
    })
}

pub fn pubdate_help() -> &'static str {
    ryn_text::text!("details-pubdate-help")
}

pub fn parse_pubdate(text: &str) -> Result<Option<String>, String> {
    parse_pubdate_with(text, month_name)
}

fn parse_pubdate_with(
    text: &str,
    month_name: impl Fn(usize) -> Option<&'static str>,
) -> Result<Option<String>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let invalid = || pubdate_help().to_owned();
    let year = |word: &str| -> Option<u32> {
        (word.len() == 4 && word.chars().all(|c| c.is_ascii_digit()))
            .then(|| word.parse().ok())
            .flatten()
    };
    let month = |word: &str| -> Option<u32> {
        let plain = |name: &str| name.trim_end_matches('.').to_lowercase();
        let word = plain(word);
        let shown = (1..=12).find(|m| month_name(*m).is_some_and(|name| plain(name) == word));
        if let Some(month) = shown {
            return Some(month as u32);
        }
        if word.len() < 3 {
            return None;
        }
        let full = [
            "january",
            "february",
            "march",
            "april",
            "may",
            "june",
            "july",
            "august",
            "september",
            "october",
            "november",
            "december",
        ];
        full.iter()
            .position(|m| m.starts_with(&word))
            .map(|i| i as u32 + 1)
    };
    let number = |word: &str, max: u32| -> Option<u32> {
        let n: u32 = word.parse().ok()?;
        (1..=max).contains(&n).then_some(n)
    };
    if text.chars().all(|c| c.is_ascii_digit() || c == '-') {
        let parts: Vec<&str> = text.split('-').collect();
        let y = year(parts[0]).ok_or_else(invalid)?;
        return match parts[1..] {
            [] => Ok(Some(format!("{y:04}"))),
            [m] if m.len() == 2 => {
                let m = number(m, 12).ok_or_else(invalid)?;
                Ok(Some(format!("{y:04}-{m:02}")))
            }
            [m, d] if m.len() == 2 && d.len() == 2 => {
                let m = number(m, 12).ok_or_else(invalid)?;
                let d = number(d, days_in_month(y, m)).ok_or_else(invalid)?;
                Ok(Some(format!("{y:04}-{m:02}-{d:02}")))
            }
            _ => Err(invalid()),
        };
    }
    let words: Vec<&str> = text.split([' ', ',']).filter(|w| !w.is_empty()).collect();
    let (y, m, d) = match words[..] {
        [m, y] => (year(y), month(m), None),
        [d, m, y] if d.chars().all(|c| c.is_ascii_digit()) => (year(y), month(m), Some(d)),
        [m, d, y] => (year(y), month(m), Some(d)),
        _ => (None, None, None),
    };
    let (Some(y), Some(m)) = (y, m) else {
        return Err(invalid());
    };
    match d {
        None => Ok(Some(format!("{y:04}-{m:02}"))),
        Some(d) => {
            let d = number(d, days_in_month(y, m)).ok_or_else(invalid)?;
            Ok(Some(format!("{y:04}-{m:02}-{d:02}")))
        }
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

pub fn is_html(text: &str) -> bool {
    markup::next_tag(text).is_some()
}

pub fn tag_breaks_the_line(tag: &str) -> bool {
    let name = tag
        .trim_start_matches(['<', '/'])
        .split(|c: char| c.is_whitespace() || c == '/' || c == '>')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    markup::LINE_TAGS.contains(&name.as_str())
}

pub fn description_text(text: &str) -> String {
    if !is_html(text) {
        return entities::decode_description(text.trim());
    }
    let text = without_code_and_comments(text);
    let mut out = String::new();
    let mut rest: &str = &text;
    let mut space = false;
    loop {
        let tag = markup::next_tag(rest);
        let words = &rest[..tag.as_ref().map_or(rest.len(), |tag| tag.start)];
        for c in words.chars() {
            if c.is_whitespace() {
                space = !out.is_empty() && !out.ends_with('\n');
            } else {
                if space {
                    out.push(' ');
                    space = false;
                }
                out.push(c);
            }
        }
        let Some(tag) = tag else {
            break;
        };
        if tag_breaks_the_line(&rest[tag.clone()]) {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            space = false;
        }
        rest = &rest[tag.end..];
    }
    entities::decode_description(out.trim_end())
}

pub fn stored_description(text: &str) -> String {
    let text = text.trim();
    if !text.contains('<') && entities::decode_description(text) == text {
        return text.to_owned();
    }
    ryn_parse::escape::text(text)
}

const CODE_ELEMENTS: [&str; 2] = ["script", "style"];

pub fn without_code_and_comments(html: &str) -> std::borrow::Cow<'_, str> {
    // ASCII lowercase keeps each byte offset, so an offset of `lower` is one of `html`.
    let lower = html.to_ascii_lowercase();
    let mut out = String::new();
    let mut copied = 0;
    let mut from = 0;
    let mut changed = false;
    let mut comments_end = true;
    while let Some(offset) = lower[from..].find('<') {
        let start = from + offset;
        let rest = &lower[start + 1..];
        if comments_end && rest.starts_with("!--") {
            let Some(length) = markup::comment_end(&lower[start..]) else {
                // No later comment has an end: one search for each reads a long text too often.
                comments_end = false;
                from = start + 1;
                continue;
            };
            out.push_str(&html[copied..start]);
            changed = true;
            copied = start + length;
            from = copied;
            continue;
        }
        let Some(name) = CODE_ELEMENTS.into_iter().find(|name| {
            rest.starts_with(name)
                && rest[name.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| c.is_ascii_whitespace() || c == '>' || c == '/')
        }) else {
            from = start + 1;
            continue;
        };
        out.push_str(&html[copied..start]);
        changed = true;
        let end = match lower[start..].find('>').map(|i| start + i + 1) {
            None => lower.len(),
            Some(open_end) if lower[..open_end].ends_with("/>") => open_end,
            Some(open_end) => match lower[open_end..].find(&format!("</{name}")) {
                Some(i) => {
                    let close = open_end + i;
                    lower[close..]
                        .find('>')
                        .map_or(lower.len(), |j| close + j + 1)
                }
                None => lower.len(),
            },
        };
        copied = end;
        from = end;
    }
    if !changed {
        return std::borrow::Cow::Borrowed(html);
    }
    out.push_str(&html[copied..]);
    std::borrow::Cow::Owned(out)
}

pub fn pubdate_text(stored: &str) -> String {
    pubdate_with(stored, " ", |name| name)
}

pub fn pubdate_shown(stored: &str) -> String {
    pubdate_with(stored, "\u{a0}", crate::text_units::joined)
}

fn pubdate_with(stored: &str, space: &str, month: fn(&'static str) -> &'static str) -> String {
    let parts: Vec<&str> = stored.split('-').collect();
    let all_digits = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit());
    if !parts.iter().all(|p| all_digits(p)) || parts[0].len() != 4 {
        return stored.to_owned();
    }
    let name = |m: &str| m.parse::<usize>().ok().and_then(month_name).map(month);
    match parts[..] {
        [y] => y.to_owned(),
        [y, m] => match name(m) {
            Some(name) => format!("{name}{space}{y}"),
            None => stored.to_owned(),
        },
        [y, m, d] => match (name(m), d.parse::<u32>()) {
            (Some(name), Ok(d)) => format!("{d}{space}{name}{space}{y}"),
            _ => stored.to_owned(),
        },
        _ => stored.to_owned(),
    }
}

pub fn parse_page_count(text: &str) -> Result<Option<u32>, String> {
    let text = text.trim();
    let digits: String = without_estimate_mark(text)
        .unwrap_or(text)
        .trim()
        .chars()
        .filter(|c| *c != ',')
        .collect();
    if digits.is_empty() {
        return Ok(None);
    }
    digits
        .parse::<u32>()
        .map(Some)
        .map_err(|_| ryn_text::text!("details-pages-help").to_owned())
}

pub(crate) fn parse_estimate(text: &str) -> Option<u32> {
    let text = text.trim();
    without_estimate_mark(text)?;
    parse_page_count(text).ok()?
}

fn without_estimate_mark(text: &str) -> Option<&str> {
    if let Some(count) = text.strip_prefix('~') {
        return Some(count);
    }
    const COUNT: char = '\u{FFFC}';
    let form = ryn_text::text!("format-page-count-estimated", pages = COUNT.to_string());
    let (before, after) = form.split_once(COUNT)?;
    text.strip_prefix(before.trim())
        .and_then(|rest| rest.strip_suffix(after.trim()))
}

pub fn parse_series_index(text: &str) -> Result<Option<f64>, String> {
    let text = text.trim().trim_start_matches('#');
    if text.is_empty() {
        return Ok(None);
    }
    text.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite() && *n >= 0.0)
        .map(Some)
        .ok_or_else(|| ryn_text::text!("details-series-index-help").to_owned())
}

pub fn series_index_text(index: f64) -> String {
    index.to_string()
}

pub fn parse_progress(text: &str) -> Result<f32, String> {
    text.trim()
        .trim_end_matches('%')
        .parse::<f32>()
        .map_err(|_| ryn_text::text!("details-progress-help").to_owned())
}

pub const UNKNOWN_AUTHOR: &str = "Unknown"; // Not UI text: a stored value.

pub fn named_authors(authors: &[String]) -> &[String] {
    match authors {
        [one] if one == UNKNOWN_AUTHOR => &[],
        _ => authors,
    }
}

pub fn pubdate_year(pubdate: Option<&str>) -> Option<String> {
    let year = pubdate?.get(..4)?;
    year.chars()
        .all(|c| c.is_ascii_digit())
        .then(|| year.to_owned())
}

/// The key of an identifier. "ISBN" and "isbn" are one key, in each script.
pub fn identifier_key(scheme: &str) -> String {
    scheme.trim().to_lowercase()
}

/// A library can hold a scheme that an older rule made, so the search compares both sides.
pub fn stored_scheme<'a>(
    identifiers: &'a BTreeMap<String, String>,
    scheme: &str,
) -> Option<&'a str> {
    let key = identifier_key(scheme);
    let stored = identifiers.get_key_value(scheme.trim());
    let stored = stored.or_else(|| identifiers.iter().find(|(s, _)| identifier_key(s) == key));
    stored.map(|(stored, _)| stored.as_str())
}

#[cfg(test)]
#[path = "details_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "details_bare_bracket_tests.rs"]
mod bare_bracket_tests;
