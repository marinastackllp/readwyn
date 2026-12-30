//! The file only grows: a highlight that the reader extends or shortens comes again, and a deleted
//! one stays.
//! One file can hold several languages: the Kindle writes each clipping in the language of its user
//! interface at that time.

use std::collections::HashMap;

use ryn_api::{AnnotationKind, Timestamp};
use ryn_device::DeviceAnnotation;
use ryn_device::titles::{ByTitle, NamedBook, TitleRule};
use unicode_normalization::UnicodeNormalization;

#[path = "clippings_words.rs"]
mod words;

use words::Label;

pub const CLIPPINGS: &str = "documents/My Clippings.txt";

const SEPARATOR: &str = "==========";

/// A Kindle location range, not a byte offset: `loc:<first>-<last>`.
pub const LOCATION_PREFIX: &str = "loc:";

/// The most clippings read of one book: each highlight is compared with the earlier ones. Years of
/// reading give some 4,000 for all books.
const MAX_BOOK_CLIPPINGS: usize = 10_000;

/// The most bytes compared for one book to find the older forms of highlights. After the limit, the
/// highlights that are left all stay.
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
    pub location: Option<(u32, u32)>,
    pub added: Option<Timestamp>,
    pub text: String,
}

/// A byte order mark can come before a title.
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

/// Firmware 5.0 to 5.3 gives only the start location of a highlight.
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
    let parts: Vec<&str> = facts
        .trim_start_matches(['-', '\u{2013}', ' '])
        .split('|')
        .map(str::trim)
        .collect();
    let (time, places) = match parts.split_last() {
        Some((time, places)) if !places.is_empty() => (Some(*time), places),
        _ => (None, &parts[..]),
    };
    let lower: Vec<String> = places.iter().map(|p| p.to_lowercase()).collect();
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
        // Firmware 5.20.x may write the clipped-article label (`Clip This Article …`) for a
        // highlight, a note, or a bookmark.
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

struct Number {
    start: usize,
    end: usize,
    first: u32,
    last: u32,
    ranged: bool,
}

// Not UI text: the words of the clippings file of a Kindle, data that the app reads.
const RANGE_SEPARATORS: [&str; 4] = ["-", "\u{2013}", " t/m ", " a "];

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

/// A `.` and then three digits is a thousands separator (Portuguese of firmware 4.1.x: `1.234`).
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

/// Firmware 1.2 and 4.1.x write only the last digits of the end: `1234-36` is 1234 to 1236.
fn end_of_range(first: &str, second: &str) -> Option<u32> {
    let kept = first.len().saturating_sub(second.len());
    format!("{}{second}", &first[..kept]).parse().ok()
}

fn names_page(place: &str, number: &Number) -> bool {
    let before = place[..number.start].trim_end().to_lowercase();
    let after = place[number.end..].trim_start();
    words::PAGE_BEFORE.iter().any(|w| before.ends_with(w))
        || words::PAGE_AFTER.iter().any(|w| after.starts_with(w))
}

/// The Kindle writes its local time without a zone: Readwyn takes the time zone of this computer.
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

fn before_limit_mark(text: &str) -> &str {
    let mark = text.match_indices('<').map(|(i, _)| i).find(|&i| {
        words::LIMIT_MARKS
            .iter()
            .any(|m| text[i + 1..].starts_with(m))
    });
    text[..mark.unwrap_or(text.len())].trim()
}

pub use ryn_device::titles::title_key;

pub fn by_book<'a>(clippings: &'a [Clipping], books: &[NamedBook]) -> ByTitle<'a, Clipping> {
    ryn_device::titles::by_title(
        clippings,
        |clip| (clip.title.as_str(), clip.author.as_deref()),
        books,
        TitleRule::Start,
    )
}

pub fn author_name(author: &str) -> String {
    ryn_parse::names::first_last(author).unwrap_or_else(|| author.to_owned())
}

struct Form {
    place: usize,
    range: (u32, u32),
    added: Option<Timestamp>,
}

impl Form {
    fn distance(
        &self,
        place: usize,
        note: &Clipping,
        at: u32,
    ) -> Option<(bool, bool, bool, usize)> {
        let (first, last) = self.range;
        let ends_there = last == at;
        if !ends_there && !(first..=last).contains(&at) {
            return None;
        }
        // Some firmware writes a new note before its highlight, with the same time.
        let other_time = self.added != note.added;
        let after = self.place > place;
        Some((other_time, after, !ends_there, self.place.abs_diff(place)))
    }
}

pub fn annotations(path: &str, clippings: &[&Clipping]) -> Vec<DeviceAnnotation> {
    struct Found<'a> {
        clip: &'a Clipping,
        text: String,
        squeezed: String,
        range: (u32, u32),
        forms: Vec<Form>,
        key: ((u32, u32), u32),
        note: Option<(&'a str, Option<Timestamp>)>,
    }
    let clippings = &clippings[..clippings.len().min(MAX_BOOK_CLIPPINGS)];
    let mut highlights: Vec<Found> = Vec::new();
    let mut budget = MAX_COMPARED_BYTES;
    // Count before the older forms leave: the file only grows, so a highlight keeps its rank and
    // its ID when another highlight of the range is extended.
    let mut ranks: HashMap<(u32, u32), u32> = HashMap::new();
    let of_kind = |kind: ClipKind| {
        let places = clippings.iter().enumerate();
        places.filter(move |(_, clip)| clip.kind == kind)
    };
    for (place, clip) in of_kind(ClipKind::Highlight) {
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
        let mut forms = vec![Form {
            place,
            range,
            added: clip.added,
        }];
        highlights.retain_mut(|old| {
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
            let older_form = !squeezed.is_empty()
                && !old.squeezed.is_empty()
                && (squeezed.contains(old.squeezed.as_str())
                    || old.squeezed.contains(squeezed.as_str()));
            // The new form keeps the ID of the oldest form, so that the library updates that
            // highlight and does not add a second one.
            if older_form && !replaced {
                key = old.key;
                replaced = true;
            }
            if older_form {
                forms.append(&mut old.forms);
            }
            !older_form
        });
        highlights.push(Found {
            clip,
            text,
            squeezed,
            range,
            forms,
            key,
            note: None,
        });
    }
    for (place, clip) in of_kind(ClipKind::Note) {
        let (Some((at, _)), false) = (clip.location, clip.text.is_empty()) else {
            continue;
        };
        let owner = highlights
            .iter_mut()
            .filter_map(|h| {
                let distances = h.forms.iter().filter_map(|f| f.distance(place, clip, at));
                Some((distances.min()?, h))
            })
            .min_by_key(|(distance, _)| *distance);
        if let Some((_, highlight)) = owner {
            highlight.note = Some((clip.text.as_str(), clip.added));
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
                headings: None,
            }
        })
        .collect()
}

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
