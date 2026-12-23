//! `documents/My Clippings.txt`: the text file to which every Kindle adds each highlight,
//! note, and bookmark, with the title and the author of its book (`docs/devices/kindle.md`,
//! "Highlights from My Clippings.txt").
//!
//! Readwyn reads it only for the books that it cannot read itself (KFX books): their
//! sidecar files give positions in a text that Readwyn does not have, but a clipping holds
//! the highlighted text. The sync finds that text in the library's EPUB
//! ([`crate::capture::capture_by_text`]).
//!
//! The file only grows. A highlight that the reader extends or shortens comes again with
//! the new text, and a highlight that the reader deletes stays in the file, so it stays in
//! the library too.
//!
//! The private note `kindle-clippings.md` describes the lines of the file. Readwyn reads
//! the lines of each firmware version from 1.2 to 5.20.x and of each language: English (US
//! and UK), German, French, Spanish, Italian, Portuguese (Brazil), Japanese, Chinese
//! (simplified), Dutch, and Russian (`crates/ryn-kindle/src/clippings_words.rs`). One file
//! can hold clippings in several languages, because the Kindle writes each clipping in the
//! language of its user interface at that time.
//! Readwyn reads only `My Clippings.txt`: 4.1.x writes the file under a name in the
//! language of the Kindle. Readwyn reads no bookmark, and no highlight without a location:
//! a PDF gives only a page.

use std::collections::HashMap;

use ryn_api::{AnnotationKind, Timestamp};
use ryn_device::DeviceAnnotation;
use ryn_device::titles::ByTitle;
use unicode_normalization::UnicodeNormalization;

#[path = "clippings_words.rs"]
mod words;

use words::Label;

pub const CLIPPINGS: &str = "documents/My Clippings.txt";

const SEPARATOR: &str = "==========";

/// The start of the position of an annotation from a clipping: a Kindle location range,
/// not a byte offset: `loc:<first>-<last>`.
pub const LOCATION_PREFIX: &str = "loc:";

/// The most clippings of one book that [`annotations`] reads, in the order of the file.
/// Years of reading on a real Kindle give some 4,000 clippings for all books together (a
/// private file of the tests). Each highlight is compared with the earlier ones, so
/// the limit bounds the work of a crafted `My Clippings.txt` (`docs/security.md`). It is
/// the limit of the clippings that the sync looks for in the library's EPUB
/// ([`crate::capture::capture_by_text`]).
const MAX_BOOK_CLIPPINGS: usize = 10_000;

/// The most bytes of text that [`annotations`] compares for one book to find the older
/// forms of highlights. A real highlight overlaps a few earlier ones, of some hundred
/// bytes each; a crafted file of long highlights that all overlap would compare each
/// with all others. After the limit, the highlights that are left all stay
/// (`docs/security.md`).
const MAX_COMPARED_BYTES: usize = 256 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipKind {
    Highlight,
    Note,
    Bookmark,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Clipping {
    pub title: String,
    pub author: Option<String>,
    pub kind: ClipKind,
    pub page: Option<u32>,
    /// The first and the last Kindle location. A note or a bookmark has one location:
    /// both are the same.
    pub location: Option<(u32, u32)>,
    pub added: Option<Timestamp>,
    pub text: String,
}

/// The clippings of `My Clippings.txt`, in the order of the file. The file is
/// UTF-8 text with CR LF or LF line ends, and a byte order mark can come before a title. A
/// line of ten `=` separates two clippings, and the line end after the last separator can
/// be missing.
pub fn parse(file: &str) -> Vec<Clipping> {
    let mut out = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    for line in file.lines() {
        let line = ryn_parse::bytes::text_without_boms(line.trim_end_matches('\r'));
        if line.trim() == SEPARATOR {
            out.extend(clipping(&lines));
            lines.clear();
        } else {
            lines.push(line);
        }
    }
    out.extend(clipping(&lines));
    out
}

/// One clipping from its lines: the title line, the line of facts, an empty line, and
/// the text.
///
/// - The title line is `Title (Author)`: the author is the last group in brackets.
/// - The line of facts starts with a hyphen or an en dash (Russian). A `|` separates its
///   parts, with or without spaces (Japanese). The last part is the time ([`added`]) if the
///   line has two parts or more. The parts before it are the places.
/// - The kind words of each language and firmware version give the kind ([`words::label`]).
///   They start the label, except in Japanese and Chinese, where they can be anywhere in the
///   label. Firmware 5.0 to 5.3 gives only the start location of a highlight: its kind
///   words make it a highlight.
/// - The label of a clipping (firmware 1.2 and 4.1.x) or of a clipped article gives no
///   kind: firmware 5.20.x can write the clipped-article label for every kind. For such a
///   label, and for a label without known words, a clipping without text is a bookmark, a
///   clipping with a location range is a highlight, and a clipping with one location is a
///   note.
/// - A number is the page if a page word names it ([`names_page`]). If the line has no
///   page word and has two places or more, the number of the first place is the page. Each
///   other number or range is the location ([`numbers`]).
fn clipping(lines: &[&str]) -> Option<Clipping> {
    let mut lines = lines.iter().skip_while(|l| l.trim().is_empty());
    let (title, author) = ryn_device::titles::title_and_author(lines.next()?.trim());
    let facts = lines.next()?.trim();
    let text = lines
        .map(|l| l.trim_end())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned();
    // A hyphen or, in Russian, an en dash starts the line. A Japanese line has no space
    // at some of its bars.
    let parts: Vec<&str> = facts
        .trim_start_matches(['-', '\u{2013}', ' '])
        .split('|')
        .map(str::trim)
        .collect();
    // The last part is the time it was added; the places are the parts before it.
    let (time, places) = match parts.split_last() {
        Some((time, places)) if !places.is_empty() => (Some(*time), places),
        _ => (None, &parts[..]),
    };
    let lower: Vec<String> = places.iter().map(|p| p.to_lowercase()).collect();
    // Without a page word, the first of several places is the page.
    let worded = lower.iter().any(|p| {
        words::PAGE_BEFORE
            .iter()
            .chain(words::PAGE_AFTER)
            .any(|w| p.contains(w))
    });
    let mut page = None;
    let mut location = None;
    let mut ranged = false;
    for (i, part) in places.iter().enumerate() {
        for number in numbers(part) {
            ranged |= number.ranged;
            let is_page = if worded {
                names_page(part, &number)
            } else {
                places.len() > 1 && i == 0
            };
            if is_page {
                page = page.or(Some(number.first));
            } else {
                location = Some((number.first, number.last));
            }
        }
    }
    let kind = match words::label(&lower.join(" | ")) {
        Some(Label::Kind(kind)) => kind,
        // A clipping or a clipped article, or a label without known words: the place
        // and the text give the kind. Firmware 5.20.x may write the clipped-article
        // label (`Clip This Article …`) for a highlight, a note, or a bookmark, so that
        // label is not a kind.
        Some(Label::Clipping) | None => {
            if text.is_empty() {
                ClipKind::Bookmark
            } else if ranged {
                ClipKind::Highlight
            } else {
                ClipKind::Note
            }
        }
    };
    Some(Clipping {
        title,
        author,
        kind,
        page,
        location,
        added: time.and_then(added),
        text,
    })
}

/// A number or a number range of a place, at the bytes `start..end` of the place.
struct Number {
    start: usize,
    end: usize,
    first: u32,
    last: u32,
    /// The place writes two numbers.
    ranged: bool,
}

/// The words between the two numbers of a range: a hyphen, an en dash (Russian), ` t/m `
/// (Dutch), or ` a ` (Portuguese of firmware 4.1.x).
// Not UI text: the words of the clippings file of a Kindle, data that the app reads.
const RANGE_SEPARATORS: [&str; 4] = ["-", "\u{2013}", " t/m ", " a "];

/// The numbers and the number ranges (`661-662`) of a place, in order.
fn numbers(place: &str) -> Vec<Number> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(offset) = place[at..].find(|c: char| c.is_ascii_digit()) {
        let start = at + offset;
        let (first, mut end) = digits(place, start);
        let mut second = None;
        for separator in RANGE_SEPARATORS {
            let after = end + separator.len();
            if place[end..].starts_with(separator)
                && place[after..].starts_with(|c: char| c.is_ascii_digit())
            {
                let (digits, next) = digits(place, after);
                second = Some(digits);
                end = next;
                break;
            }
        }
        at = end;
        let Ok(value) = first.parse::<u32>() else {
            continue;
        };
        let last = second
            .as_deref()
            .and_then(|second| end_of_range(&first, second))
            .unwrap_or(value);
        out.push(Number {
            start,
            end,
            first: value,
            last: last.max(value),
            ranged: second.is_some(),
        });
    }
    out
}

/// The digits of the number at the byte `start` of `place`, and the end of the number. A
/// `.` and then three digits is a thousands separator (Portuguese of firmware 4.1.x:
/// `1.234`).
fn digits(place: &str, start: usize) -> (String, usize) {
    let bytes = place.as_bytes();
    let digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    let mut out = String::new();
    let mut end = start;
    loop {
        while digit(end) {
            out.push(char::from(bytes[end]));
            end += 1;
        }
        let grouped =
            bytes.get(end) == Some(&b'.') && (end + 1..end + 4).all(digit) && !digit(end + 4);
        if !grouped {
            return (out, end);
        }
        end += 1;
    }
}

/// The end of a range from the digits of its two numbers. Firmware 1.2 and 4.1.x write
/// only the last digits of the end: `1234-36` is 1234 to 1236, `1203-5` is 1203 to 1205.
fn end_of_range(first: &str, second: &str) -> Option<u32> {
    let kept = first.len().saturating_sub(second.len());
    format!("{}{second}", &first[..kept]).parse().ok()
}

/// True if `number` of `place` is a page: a page word comes directly before it
/// (`Seite 3`, `第 3 页`) or directly after it (`3ページ`).
fn names_page(place: &str, number: &Number) -> bool {
    let before = place[..number.start].trim_end().to_lowercase();
    let after = place[number.end..].trim_start();
    words::PAGE_BEFORE.iter().any(|w| before.ends_with(w))
        || words::PAGE_AFTER.iter().any(|w| after.starts_with(w))
}

/// The time of a time part, for example `Added on Monday, September 28, 2026 1:03:31 AM`,
/// `Hinzugefügt am Mittwoch, 5. März 2014 22.43 Uhr MEZ`, or
/// `作成日: 2014年3月5日水曜日 22:43:05`. The Kindle writes its local time without a zone: Readwyn takes the time
/// zone of this computer. A part without known date words gives no time.
///
/// The date has a month name, a day, and a year of four digits in any order
/// ([`named_date`]), or the Japanese or Chinese form `YYYY年M月D日` ([`numbered_date`]).
/// The name of the weekday and the name of the zone (4.1.x) do not count. `AM` and `PM`,
/// and `上午` and `下午` in Chinese, give a 12-hour time.
fn added(part: &str) -> Option<Timestamp> {
    let lower: String = part.trim().nfc().flat_map(char::to_lowercase).collect();
    let word = words::DATE_WORDS
        .iter()
        .filter(|w| lower.starts_with(**w))
        .max_by_key(|w| w.len())?;
    let date = lower[word.len()..].trim_start_matches([' ', ':', '\u{ff1a}', '\u{a0}']);
    let (year, month, day, clock) = if date.contains('年') {
        numbered_date(date)?
    } else {
        named_date(date)?
    };
    let (mut hour, minute, second) = time_of_day(clock)?;
    let half =
        |word: &str, mark: &str| clock.contains(mark) || clock.split([' ', ',']).any(|w| w == word);
    // Not UI text: the words of the clippings file of a Kindle, data that the app reads.
    if half("pm", "下午") && hour < 12 {
        hour += 12;
    } else if half("am", "上午") && hour == 12 {
        hour = 0;
    }
    let local = jiff::civil::DateTime::new(year, month, day, hour, minute, second, 0).ok()?;
    let zoned = local.to_zoned(jiff::tz::TimeZone::system()).ok()?;
    Some(Timestamp(zoned.timestamp().as_millisecond()))
}

/// The year, the month, and the day of a date with a month name, in any order, and the
/// text after the year and the day, where the time of day is. The day is a number of one
/// or two digits, with a `.` in German. The year has four digits.
fn named_date(date: &str) -> Option<(i16, i8, i8, &str)> {
    let digits = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
    let mut month = None;
    let mut year = None;
    let mut day = None;
    for (start, word) in word_spans(date) {
        let end = start + word.len();
        let short = word.trim_end_matches('.');
        if month.is_none() && words::month(word).is_some() {
            month = words::month(word);
        } else if year.is_none() && word.len() == 4 && digits(word) {
            year = Some((word.parse::<i16>().ok()?, end));
        } else if day.is_none() && short.len() <= 2 && digits(short) {
            day = Some((short.parse::<i8>().ok()?, end));
        }
        if month.is_some() && year.is_some() && day.is_some() {
            break;
        }
    }
    let ((year, year_end), (day, day_end)) = (year?, day?);
    Some((year, month?, day, &date[year_end.max(day_end)..]))
}

/// The words of `text` between spaces and commas, each with its first byte.
fn word_spans(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        let gap = c.is_whitespace() || c == ',';
        match (gap, start) {
            (true, Some(s)) => {
                out.push((s, &text[s..i]));
                start = None;
            }
            (false, None) => start = Some(i),
            _ => {}
        }
    }
    out
}

/// The year, the month, and the day of a Japanese or Chinese date `2014年3月5日`, and the
/// text after the date.
fn numbered_date(date: &str) -> Option<(i16, i8, i8, &str)> {
    let (year, rest) = date.split_once('年')?;
    let (month, rest) = rest.split_once('月')?;
    let (day, rest) = rest.split_once('日')?;
    Some((
        year.trim().parse().ok()?,
        month.trim().parse().ok()?,
        day.trim().parse().ok()?,
        rest,
    ))
}

/// The hour, the minute, and the second of the first time of day in `text`: the hour,
/// then the minute after `:`, `.`, or `h` (`22:43`, `22.43 uhr`, `22 h 43`, `22h43'`),
/// then the second after `:` or `min` (`22h43min05s`), if it is there.
fn time_of_day(text: &str) -> Option<(i8, i8, i8)> {
    let (_, hour, rest) = split_number(text)?;
    let (gap, minute, rest) = split_number(rest)?;
    if !matches!(gap.trim(), ":" | "." | "h") {
        return None;
    }
    let second = match split_number(rest) {
        Some((gap, second, _)) if matches!(gap.trim(), ":" | "min") => second,
        _ => "0",
    };
    Some((
        hour.parse().ok()?,
        minute.parse().ok()?,
        second.parse().ok()?,
    ))
}

/// The text before the first number of `text`, the digits of the number, and the text
/// after it.
fn split_number(text: &str) -> Option<(&str, &str, &str)> {
    let start = text.find(|c: char| c.is_ascii_digit())?;
    let len = text[start..]
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len() - start);
    Some((
        &text[..start],
        &text[start..start + len],
        &text[start + len..],
    ))
}

/// The text of a highlight before the mark of the clipping limit or of a protected item,
/// in any language: `<` and the first words of a mark of [`words::LIMIT_MARKS`].
fn before_limit_mark(text: &str) -> &str {
    let mark = text.match_indices('<').map(|(i, _)| i).find(|&i| {
        words::LIMIT_MARKS
            .iter()
            .any(|m| text[i + 1..].starts_with(m))
    });
    text[..mark.unwrap_or(text.len())].trim()
}

/// The key of a title for matching ([`ryn_device::titles::title_key`]).
pub use ryn_device::titles::title_key;

/// The clippings of each book: `books` gives each book's path and the names it can have
/// (its calibre title, its file name). A clipping title goes to the book with the
/// longest name that it names; if two books have that name, to none
/// ([`ryn_device::titles::by_title`], [`ByTitle::shared`]).
pub fn by_book<'a>(
    clippings: &'a [Clipping],
    books: &[(String, Vec<String>)],
) -> ByTitle<'a, Clipping> {
    ryn_device::titles::by_title(clippings, |clip| clip.title.as_str(), books)
}

/// The author of a clipping as a name to show: `Martin, Felix` becomes `Felix Martin`.
pub fn author_name(author: &str) -> String {
    match author.split_once(", ") {
        Some((last, first)) if !first.contains(',') && !first.contains(';') => {
            format!("{first} {last}")
        }
        _ => author.to_owned(),
    }
}

/// The highlights of one book from its clippings, in the order of the file:
/// - A highlight that a later highlight overlaps, where one text holds the other (whitespace
///   ignored), is the older form of that highlight and goes. The later highlight keeps the
///   ID of the oldest form that it replaces.
/// - A note belongs to the highlight that ends at its location, else to one whose range
///   holds it. A later note of the same location replaces an earlier one. A note without a
///   highlight is left out: it has no text to find.
/// - The text of a highlight ends before the clipping-limit mark; a highlight with no text
///   left goes.
/// - The ID is `kindle-<book>-loc<first>-<last>`, where `<book>` is the first 4 bytes of
///   the SHA-1 of the book path in hexadecimal. If two highlights have the same ID, the
///   later ones get `-<n>` at the end: `<n>` is the place of the highlight among every
///   highlight clipping of the same locations in the file, counted before the older forms
///   of a highlight leave. The file only grows, so a highlight keeps its ID when the user
///   extends another highlight of the same locations. A highlight that replaces older
///   forms of itself keeps the ID of the oldest of them, also if its locations changed, so
///   the library has one highlight for it.
///
/// Only the first [`MAX_BOOK_CLIPPINGS`] clippings of the book are read.
pub fn annotations(path: &str, clippings: &[&Clipping]) -> Vec<DeviceAnnotation> {
    struct Found<'a> {
        clip: &'a Clipping,
        text: String,
        squeezed: String,
        range: (u32, u32),
        /// The range and the rank that give the ID: those of the highlight, or of the
        /// oldest form of it that it replaces. The rank is the place of the highlight
        /// among every highlight clipping of its range, in the order of the file: 1 for
        /// the first.
        key: ((u32, u32), u32),
        note: Option<(&'a str, Option<Timestamp>)>,
    }
    let clippings = &clippings[..clippings.len().min(MAX_BOOK_CLIPPINGS)];
    let mut highlights: Vec<Found> = Vec::new();
    // The bytes that the search for older forms may still compare.
    let mut budget = MAX_COMPARED_BYTES;
    // The rank of each highlight among the highlight clippings of its range, counted
    // before the older forms leave: the file only grows, so a highlight keeps its rank
    // and its ID when another highlight of the range is extended.
    let mut ranks: HashMap<(u32, u32), u32> = HashMap::new();
    for clip in clippings.iter().filter(|c| c.kind == ClipKind::Highlight) {
        let Some(range) = clip.location else {
            continue;
        };
        let text = before_limit_mark(&clip.text).to_owned();
        if text.is_empty() {
            continue;
        }
        let squeezed = ryn_device::squeeze(&text);
        let rank = ranks.entry(range).or_insert(0);
        *rank += 1;
        let mut key = (range, *rank);
        let mut replaced = false;
        highlights.retain(|old| {
            let overlaps = old.range.0 <= range.1 && range.0 <= old.range.1;
            if !overlaps {
                return true;
            }
            let cost = old.squeezed.len() + squeezed.len();
            if cost > budget {
                budget = 0;
                return true;
            }
            budget -= cost;
            let older_form = squeezed.contains(old.squeezed.as_str())
                || old.squeezed.contains(squeezed.as_str());
            // The new form keeps the ID of the oldest form that it replaces, so that the
            // library updates that highlight and does not add a second one.
            if older_form && !replaced {
                key = old.key;
                replaced = true;
            }
            !older_form
        });
        highlights.push(Found {
            clip,
            text,
            squeezed,
            range,
            key,
            note: None,
        });
    }
    for clip in clippings.iter().filter(|c| c.kind == ClipKind::Note) {
        let (Some((at, _)), false) = (clip.location, clip.text.is_empty()) else {
            continue;
        };
        let owner = highlights
            .iter()
            .rposition(|h| h.range.1 == at)
            .or_else(|| {
                highlights
                    .iter()
                    .rposition(|h| h.range.0 <= at && at <= h.range.1)
            });
        if let Some(i) = owner {
            highlights[i].note = Some((clip.text.as_str(), clip.added));
        }
    }
    let book = {
        use sha1::{Digest, Sha1};
        let digest = Sha1::digest(ryn_device::nfc(path).as_bytes());
        hex::encode(&digest[..4])
    };
    highlights
        .into_iter()
        .map(|h| {
            let ((first, last), rank) = h.key;
            let base = format!("kindle-{book}-loc{first}-{last}");
            let id = match rank {
                1 => base,
                n => format!("{base}-{n}"),
            };
            let note_time = h.note.and_then(|(_, t)| t);
            DeviceAnnotation {
                id,
                book_path: path.to_owned(),
                on_card: false,
                kind: AnnotationKind::Highlight,
                text: h.text,
                note: h.note.map(|(n, _)| n.to_owned()),
                chapter_title: None,
                chapter_index: None,
                chapter_progress: 0.0,
                position: format!("{LOCATION_PREFIX}{}-{}", h.range.0, h.range.1),
                created: h.clip.added,
                modified: h.clip.added.max(note_time),
                chapter_entry: None,
                start: None,
                end: None,
                color: None,
                points: None,
            }
        })
        .collect()
}

/// The first Kindle location of an annotation from a clipping.
pub fn location_of(annotation: &DeviceAnnotation) -> Option<u32> {
    let rest = annotation.position.strip_prefix(LOCATION_PREFIX)?;
    rest.split('-').next()?.parse().ok()
}

#[cfg(test)]
#[path = "clippings_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "clippings_parsing_tests.rs"]
mod clippings_parsing_tests;

#[cfg(test)]
#[path = "clippings_languages_tests.rs"]
mod clippings_languages_tests;
