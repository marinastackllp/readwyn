//! The edit of a book's details by hand: what the edit details sheet sends, and the text
//! forms of the values that the user types.

use std::collections::BTreeMap;
use std::path::PathBuf;

use ryn_parse::{entities, markup};
use serde::{Deserialize, Serialize};

use crate::SeriesRef;
use crate::covers::{CoverOrigin, CoverSize};

/// A cover image: the bytes of a JPEG, PNG, or GIF file, its extension, and its size in
/// pixels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverImage {
    pub bytes: Vec<u8>,
    /// `jpg`, `png`, or `gif`.
    pub extension: String,
    pub width: u32,
    pub height: u32,
    /// Where the image comes from. A save of the edit records it in `cover_set`. An image
    /// without an origin counts as chosen by the user.
    #[serde(default)]
    pub origin: CoverOrigin,
    /// For a fetched image: the size of the stored cover of the book, or `None` if the
    /// book has no cover. "Fetch a cover" shows both sizes.
    #[serde(default)]
    pub replaces: Option<CoverSize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoverSource {
    File(PathBuf),
    Pasted(Vec<u8>),
    /// The cover that the book file marks.
    BookFile,
    /// The metadata sources: the tallest cover of Open Library and Google Books. The
    /// sources search with `query`, else with the stored title and authors.
    Fetch {
        query: Option<FetchQuery>,
    },
    /// One metadata source, by its ID `source`: `openlibrary` or `google`. The source
    /// searches with `query`, else with the stored title and authors.
    FetchFrom {
        source: String,
        query: Option<FetchQuery>,
    },
}

/// The title and the authors that the edit details sheet shows, typed and not yet saved:
/// "Fetch details" and "Fetch a cover" search with them in place of the stored values. A
/// title without characters searches with the stored title. The identifiers stay the
/// stored ones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchQuery {
    pub title: String,
    pub authors: Vec<String>,
}

/// The changes of one edit of a book's details. Each `None` keeps the stored value.
/// Nothing changes until the backend applies the whole edit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BookEdit {
    /// The title exactly as typed, in any script. It cannot be empty.
    pub title: Option<String>,
    /// The authors in order. No author is stored as "Unknown".
    pub authors: Option<Vec<String>>,
    /// The series and the number in it. `Some(None)` removes the book from its series.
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
    /// The publication date in the stored form of [`parse_pubdate`].
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub pubdate: Option<Option<String>>,
    /// The language as an ISO 639-2 code, for example `eng`. It becomes the first
    /// language of the book; the other languages stay.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub language: Option<Option<String>>,
    /// A page count that the user typed. It replaces the estimate from the word count.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub page_count: Option<Option<u32>>,
    pub genres: Option<Vec<String>>,
    pub tags: Option<Vec<String>>,
    /// The description in its stored form: HTML, or text as [`stored_description`] gives it.
    /// Text that a user typed goes through that function, so that a `<` of it stays text.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub description: Option<Option<String>>,
    /// Each changed identifier by scheme, for example `isbn`. `None` removes it.
    pub identifiers: BTreeMap<String, Option<String>>,
    /// `Some(None)` removes the cover.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub cover: Option<Option<CoverImage>>,
    /// The spine image of the 3D library. `Some(None)` removes the spine: the book then
    /// gets the spine made from its cover. `None` leaves the field out of the JSON, so
    /// that `Some(None)` (`null`) reads again as a removal.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub spine: Option<Option<crate::SpineSource>>,
    /// The voice of the speech, as a BCP 47 tag ("en-GB"; "en" is the system voice).
    /// `Some(None)` returns the book to the automatic voice.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub voice: Option<Option<String>>,
    /// The section of the book in the 3D library ("Section in the 3D library").
    /// `Some(None)` returns the book to the automatic genre.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub section: Option<Option<crate::Genre>>,
    /// The IDs of the metadata sources whose fetched values the edit saves, for example
    /// `openlibrary`. A save records the fetch (`BookDetail::metadata_fetched`) if the edit
    /// changes a field. Empty if the edit has no fetched value.
    #[serde(default)]
    pub fetched_from: Vec<String>,
}

/// Reads a field of the type `Option<Option<T>>` that is in the JSON: `null` is
/// `Some(None)`. With `#[serde(default)]`, a missing field is `None`.
pub(crate) fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

impl BookEdit {
    pub fn is_empty(&self) -> bool {
        *self == BookEdit::default()
    }
}

/// What an edit changed: the names of the changed fields, for example `title`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditReport {
    pub changed_fields: Vec<String>,
}

/// What the metadata sources know about a book. A lookup stores nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MetadataLookup {
    pub sources_used: Vec<String>,
    pub description: Option<String>,
    pub page_count: Option<u32>,
    pub genres: Vec<String>,
    pub identifiers: BTreeMap<String, String>,
    pub cover: Option<CoverImage>,
    /// The source of each value, by field: `description`, `pages`, `genres`, `cover`, and
    /// `<scheme> identifier` (for example `isbn identifier`). The value is the name of the
    /// source, for example "Open Library".
    #[serde(default)]
    pub field_sources: BTreeMap<String, String>,
}

/// The short name of month `month` (1 to 12): "Apr".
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

/// The message for a publication date that does not read.
pub fn pubdate_help() -> &'static str {
    ryn_text::text!("details-pubdate-help")
}

/// The publication date that the user typed, in the stored form: `YYYY`, `YYYY-MM`, or
/// `YYYY-MM-DD`. Empty text is no date. The text can be a year ("1871"), a month and a
/// year ("Apr 2003"), a day, a month and a year ("29 Apr 2003", "April 29, 2003"), or
/// the stored form itself.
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
    // The stored form: digits and hyphens.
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

/// True if `text` is HTML: it has a tag ([`markup::next_tag`]). Any other text is plain
/// text, also with a `<` or a `>` in it ("<3", "a < b").
pub fn is_html(text: &str) -> bool {
    markup::next_tag(text).is_some()
}

/// A description as plain text for display. In HTML, every run of white space is one
/// space, and a paragraph, a `div`, a list item, a heading, or a `br` starts one new
/// line. A `<` that opens no tag ([`markup::next_tag`]) is text, and the words after it
/// stay. A description without tags is plain text: it keeps its line breaks. Named and
/// numeric character references are decoded in both.
pub fn description_text(text: &str) -> String {
    if !is_html(text) {
        return entities::decode_description(text.trim());
    }
    let text = without_code_elements(text);
    let mut out = String::new();
    let mut rest: &str = &text;
    // A space is written only before the next word, and never at the start of a line.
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
        let name = rest[tag.start + 1..tag.end - 1]
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let block = matches!(
            name.as_str(),
            "p" | "br"
                | "div"
                | "li"
                | "ul"
                | "ol"
                | "blockquote"
                | "h1"
                | "h2"
                | "h3"
                | "h4"
                | "h5"
                | "h6"
        );
        if block {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            space = false;
        }
        rest = &rest[tag.end..];
    }
    entities::decode_description(out.trim_end())
}

/// Plain text (typed by a user, or shown in a sheet) as the stored description that
/// [`description_text`] reads back as this text, without the space around it. Text with a
/// `<` or with a character reference gets `&amp;`, `&lt;`, and `&gt;`, so no part of it
/// reads as a tag or decodes again. Any other text stays as it is.
pub fn stored_description(text: &str) -> String {
    let text = text.trim();
    if !text.contains('<') && entities::decode_description(text) == text {
        return text.to_owned();
    }
    ryn_parse::escape::text(text)
}

/// The elements whose content is code, not text: their content never shows
/// ([`without_code_elements`]).
const CODE_ELEMENTS: [&str; 2] = ["script", "style"];

/// `html` without the elements `script` and `style` and their content, as a reader shows
/// HTML: the content of such an element is code, not words of the text. An element without
/// its end tag runs to the end of `html`, and an element that closes itself (`<script/>`)
/// has no content. The names compare without regard to case. A description and a review of
/// calibre are HTML from outside.
pub fn without_code_elements(html: &str) -> std::borrow::Cow<'_, str> {
    // ASCII lowercase keeps each byte offset, so an offset of `lower` is one of `html`.
    let lower = html.to_ascii_lowercase();
    let mut out = String::new();
    let mut copied = 0;
    let mut from = 0;
    let mut changed = false;
    while let Some(offset) = lower[from..].find('<') {
        let start = from + offset;
        let rest = &lower[start + 1..];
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

/// The stored publication date as the sheet shows it: "1871", "Apr 2003",
/// "29 Apr 2003". A date of another form shows as it is stored.
pub fn pubdate_text(stored: &str) -> String {
    pubdate_with(stored, " ", |name| name)
}

/// A stored date in a sentence ("62% · read 9 Oct 2026"): [`pubdate_text`] with no-break
/// spaces between its parts, and its month whole ([`crate::text_units::joined`]). A line
/// never breaks inside a date. The field of the sheet keeps [`pubdate_text`], which a user
/// types.
pub fn pubdate_shown(stored: &str) -> String {
    pubdate_with(stored, "\u{a0}", crate::text_units::joined)
}

/// The stored publication date with `space` between its parts, and its month as `month`
/// gives it.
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

/// The page count that the user typed. An estimate keeps its mark: "~880", or the form of
/// the language that Edit details shows ("約880", "약 880": `format-page-count-estimated`).
/// Empty text is no page count.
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

/// The count of a text with the mark of an estimate: 880 of "~ 880".
pub(crate) fn parse_estimate(text: &str) -> Option<u32> {
    let text = text.trim();
    without_estimate_mark(text)?;
    parse_page_count(text).ok()?
}

/// `text` without the mark of an estimate: "~", or the words of the language of the app around
/// its count (`format-page-count-estimated`): "880" of "約880".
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

/// The number of a book in its series that the user typed: "2" or "2.5". Empty text is
/// no number.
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

/// The number of a book in its series as the sheet shows it: "2", "2.5".
pub fn series_index_text(index: f64) -> String {
    index.to_string()
}

/// The percent that the user typed: "34%" or "34". The range is the rule of the backend.
pub fn parse_progress(text: &str) -> Result<f32, String> {
    text.trim()
        .trim_end_matches('%')
        .parse::<f32>()
        .map_err(|_| ryn_text::text!("details-progress-help").to_owned())
}

/// The stored author of a book without an author ([`BookEdit::authors`]). The store compares
/// it (`ryn_store::author_sort`), so it stays in English.
pub const UNKNOWN_AUTHOR: &str = "Unknown"; // Not UI text: a stored value.

/// The authors of a book that a screen names: none for the stored [`UNKNOWN_AUTHOR`] alone, so
/// that the book page and Edit details do not show it as a real author.
pub fn named_authors(authors: &[String]) -> &[String] {
    match authors {
        [one] if one == UNKNOWN_AUTHOR => &[],
        _ => authors,
    }
}

/// The year of a stored publication date: its first four characters, if they are digits.
pub fn pubdate_year(pubdate: Option<&str>) -> Option<String> {
    let year = pubdate?.get(..4)?;
    year.chars()
        .all(|c| c.is_ascii_digit())
        .then(|| year.to_owned())
}

#[cfg(test)]
#[path = "details_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "details_bare_bracket_tests.rs"]
mod bare_bracket_tests;
