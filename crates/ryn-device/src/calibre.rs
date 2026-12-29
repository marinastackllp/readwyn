use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::path::Path;

use ryn_api::{BookId, Format};
use serde::Deserializer;
use serde::de::{self, DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use unicode_normalization::UnicodeNormalization;

use crate::files::read_device_file_checked;
use crate::titles::title_char;
use crate::{DeviceBook, DeviceError, nfc, read_error, squeeze};

pub const LIST_FILE: &str = "metadata.calibre";

pub const DRIVE_INFO_FILE: &str = "driveinfo.calibre";

pub const FILES: [&str; 2] = [LIST_FILE, DRIVE_INFO_FILE];

/// calibre writes some KB for each book, so a list of tens of thousands of books stays far below
/// it.
pub const MAX_CALIBRE_LIST: u64 = 128 << 20;

/// The most entries that the app keeps. The largest library that Readwyn measures has 60,000 books.
pub const MAX_CALIBRE_ENTRIES: usize = 500_000;

fn normalize(text: &str) -> String {
    text.nfc()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn title_key(title: &str) -> String {
    title
        .nfc()
        .filter_map(title_char)
        .flat_map(char::to_lowercase)
        .collect()
}

fn authors_agree(attribution: Option<&str>, authors: &[String]) -> bool {
    match attribution.filter(|a| !normalize(a).is_empty()) {
        Some(a) if !authors.is_empty() => names_an_author(a, authors),
        _ => true,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalibreEntry {
    pub lpath: String,
    pub on_card: bool,
    pub uuid: Option<String>,
    pub application_id: Option<u64>,
    pub title: String,
    pub authors: Option<String>,
}

pub fn read_calibre_list(root: &Path, on_card: bool) -> Vec<CalibreEntry> {
    read_calibre_list_checked(root, on_card).unwrap_or_default()
}

/// A fault of the disk is an error: a sync that matches the books without the list plans other
/// changes.
pub fn read_calibre_list_checked(
    root: &Path,
    on_card: bool,
) -> Result<Vec<CalibreEntry>, DeviceError> {
    let path = root.join(LIST_FILE);
    let read = read_device_file_checked(&path, MAX_CALIBRE_LIST).map_err(read_error(&path))?;
    let Some(bytes) = read else {
        return Ok(Vec::new());
    };
    Ok(parse_calibre_list(&bytes, on_card))
}

pub fn parse_calibre_list(bytes: &[u8], on_card: bool) -> Vec<CalibreEntry> {
    parse_entries(bytes, on_card, MAX_CALIBRE_ENTRIES)
}

fn parse_entries(bytes: &[u8], on_card: bool, most: usize) -> Vec<CalibreEntry> {
    let bytes = mend_surrogates(bytes);
    let mut reader = serde_json::Deserializer::from_slice(&bytes);
    let Ok(entries) = reader.deserialize_seq(ListVisitor { on_card, most }) else {
        return Vec::new();
    };
    if reader.end().is_err() {
        return Vec::new();
    }
    entries
}

/// JSON allows the escape of a lone surrogate, but the parser refuses the whole file for it.
/// `\ufffd` has the same length.
fn mend_surrogates(bytes: &[u8]) -> Cow<'_, [u8]> {
    let mut out: Option<Vec<u8>> = None;
    let mut in_text = false;
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if !in_text {
            in_text = byte == b'"';
            i += 1;
            continue;
        }
        match byte {
            b'"' => {
                in_text = false;
                i += 1;
            }
            b'\\' if bytes.get(i + 1) == Some(&b'u') => {
                let Some(unit) = hex_unit(bytes, i + 2) else {
                    i += 2;
                    continue;
                };
                let low = if bytes.get(i + 6..i + 8) == Some(b"\\u".as_slice()) {
                    hex_unit(bytes, i + 8)
                } else {
                    None
                };
                let low_after = low.is_some_and(|low| (0xDC00..0xE000).contains(&low));
                if (0xD800..0xDC00).contains(&unit) && low_after {
                    i += 12;
                    continue;
                }
                if (0xD800..0xE000).contains(&unit) {
                    let mended = out.get_or_insert_with(|| bytes.to_vec());
                    mended[i + 2..i + 6].copy_from_slice(b"fffd");
                }
                i += 6;
            }
            b'\\' => i += 2,
            _ => i += 1,
        }
    }
    match out {
        Some(mended) => Cow::Owned(mended),
        None => Cow::Borrowed(bytes),
    }
}

fn hex_unit(bytes: &[u8], at: usize) -> Option<u32> {
    let digits = bytes.get(at..at + 4)?;
    let text = std::str::from_utf8(digits).ok()?;
    if !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(text, 16).ok()
}

struct ListVisitor {
    on_card: bool,
    most: usize,
}

impl<'de> Visitor<'de> for ListVisitor {
    type Value = Vec<CalibreEntry>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not UI text: a parse error of a device file, for developers.
        f.write_str("a list of books")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut entries = Vec::new();
        while entries.len() < self.most {
            match seq.next_element_seed(EntrySeed {
                on_card: self.on_card,
            })? {
                Some(Some(entry)) => entries.push(entry),
                Some(None) => {}
                None => return Ok(entries),
            }
        }
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(entries)
    }
}

struct EntrySeed {
    on_card: bool,
}

impl<'de> DeserializeSeed<'de> for EntrySeed {
    type Value = Option<CalibreEntry>;

    fn deserialize<D: Deserializer<'de>>(self, reader: D) -> Result<Self::Value, D::Error> {
        reader.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for EntrySeed {
    type Value = Option<CalibreEntry>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not UI text: a parse error of a device file, for developers.
        f.write_str("a book of the list")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut lpath = None;
        let mut uuid = None;
        let mut application_id = None;
        let mut title = None;
        let mut authors = None;
        while let Some(key) = map.next_key::<String>()? {
            let value = map.next_value::<Field>()?;
            match key.as_str() {
                "lpath" => lpath = value.text,
                "uuid" => uuid = value.text,
                "application_id" => application_id = value.number,
                "title" => title = value.text,
                "authors" => authors = value.list,
                _ => {}
            }
        }
        Ok(lpath.map(|lpath: String| CalibreEntry {
            lpath: nfc(lpath.trim_start_matches('/')),
            on_card: self.on_card,
            uuid,
            application_id,
            title: title.unwrap_or_default(),
            authors,
        }))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(None)
    }

    fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
        Ok(None)
    }

    fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(None)
    }
}

#[derive(Default)]
struct Field {
    text: Option<String>,
    number: Option<u64>,
    list: Option<String>,
}

impl<'de> de::Deserialize<'de> for Field {
    fn deserialize<D: Deserializer<'de>>(reader: D) -> Result<Field, D::Error> {
        reader.deserialize_any(FieldVisitor { in_list: false })
    }
}

/// A list in the list is skipped without a recursion, so its depth does not matter.
struct ElementSeed;

impl<'de> DeserializeSeed<'de> for ElementSeed {
    type Value = Field;

    fn deserialize<D: Deserializer<'de>>(self, reader: D) -> Result<Field, D::Error> {
        reader.deserialize_any(FieldVisitor { in_list: true })
    }
}

struct FieldVisitor {
    in_list: bool,
}

impl<'de> Visitor<'de> for FieldVisitor {
    type Value = Field;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not UI text: a parse error of a device file, for developers.
        f.write_str("a value of a book")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Field, E> {
        Ok(Field {
            text: Some(text.to_owned()),
            ..Field::default()
        })
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<Field, E> {
        Ok(Field {
            number: Some(number),
            ..Field::default()
        })
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<Field, E> {
        Ok(Field {
            number: u64::try_from(number).ok(),
            ..Field::default()
        })
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Field, E> {
        Ok(Field::default())
    }

    fn visit_bool<E: de::Error>(self, _: bool) -> Result<Field, E> {
        Ok(Field::default())
    }

    fn visit_unit<E: de::Error>(self) -> Result<Field, E> {
        Ok(Field::default())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Field, A::Error> {
        if self.in_list {
            while seq.next_element::<IgnoredAny>()?.is_some() {}
            return Ok(Field::default());
        }
        let mut list: Option<String> = None;
        while let Some(element) = seq.next_element_seed(ElementSeed)? {
            let Some(text) = element.text.filter(|t| !t.trim().is_empty()) else {
                continue;
            };
            match &mut list {
                Some(list) => {
                    list.push_str(", ");
                    list.push_str(&text);
                }
                None => list = Some(text),
            }
        }
        Ok(Field {
            list,
            ..Field::default()
        })
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Field, A::Error> {
        while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
        Ok(Field::default())
    }
}

fn names_an_author(attribution: &str, authors: &[String]) -> bool {
    let attribution = AuthorText::of(attribution);
    authors
        .iter()
        .any(|author| attribution.names(&AuthorText::of(author)))
}

pub(crate) struct AuthorText {
    whole: String,
    words: Vec<String>,
}

impl AuthorText {
    pub(crate) fn of(text: &str) -> AuthorText {
        AuthorText {
            whole: normalize(text),
            words: text
                .split(|c: char| c.is_whitespace() || c == ',')
                .map(normalize)
                .filter(|w| !w.is_empty())
                .collect(),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.whole.is_empty()
    }

    pub(crate) fn names(&self, author: &AuthorText) -> bool {
        !author.is_empty()
            && (self.whole.contains(&author.whole)
                || author.words.iter().all(|w| self.words.contains(w)))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LibraryBook {
    pub id: BookId,
    pub title: String,
    pub authors: Vec<String>,
    /// The device key ([`DeviceBook::key`]).
    pub device_path: Option<String>,
    pub calibre_uuid: Option<String>,
    pub comic: bool,
}

pub struct CalibreIndex<'a> {
    entries: &'a [CalibreEntry],
    by_path: HashMap<(bool, &'a str), usize>,
}

impl<'a> CalibreIndex<'a> {
    pub fn new(entries: &'a [CalibreEntry]) -> CalibreIndex<'a> {
        let mut by_path = HashMap::with_capacity(entries.len());
        for (i, entry) in entries.iter().enumerate() {
            by_path
                .entry((entry.on_card, entry.lpath.as_str()))
                .or_insert(i);
        }
        CalibreIndex { entries, by_path }
    }

    pub fn get(&self, on_card: bool, lpath: &str) -> Option<&'a CalibreEntry> {
        self.first_of(on_card, &[lpath])
    }

    pub fn first_of(&self, on_card: bool, lpaths: &[&str]) -> Option<&'a CalibreEntry> {
        let first = lpaths
            .iter()
            .filter_map(|lpath| self.by_path.get(&(on_card, *lpath)))
            .min()?;
        self.entries.get(*first)
    }
}

fn is_comic(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|extension| Format::from_extension(extension.to_str()?))
        .is_some_and(|format| format.is_comic())
}

fn of_kind<'a>(books: &[&'a LibraryBook], comic: bool) -> Vec<&'a LibraryBook> {
    let of: Vec<&LibraryBook> = books.iter().copied().filter(|b| b.comic == comic).collect();
    if of.is_empty() { books.to_vec() } else { of }
}

/// A calibre book ID counts only with the same title, because each calibre library numbers its
/// books from 1.
pub fn match_books<'a>(
    device: &'a [DeviceBook],
    library: &[LibraryBook],
    calibre: &[CalibreEntry],
) -> Vec<(BookId, &'a DeviceBook)> {
    let calibre = CalibreIndex::new(calibre);
    let mut by_key: HashMap<String, &LibraryBook> = HashMap::new();
    let mut by_uuid: HashMap<&str, Vec<&LibraryBook>> = HashMap::new();
    let mut by_id: HashMap<u64, Vec<&LibraryBook>> = HashMap::new();
    let mut by_title: HashMap<String, Vec<&LibraryBook>> = HashMap::new();
    for book in library {
        if let Some(path) = &book.device_path {
            by_key.entry(nfc(path)).or_insert(book);
        }
        if let Some(uuid) = &book.calibre_uuid {
            by_uuid.entry(uuid.as_str()).or_default().push(book);
        }
        by_id.entry(book.id.0).or_default().push(book);
        by_title
            .entry(title_key(&book.title))
            .or_default()
            .push(book);
    }
    let mut matches = Vec::new();
    for book in device {
        let comic = is_comic(&book.path);
        let by_calibre = || {
            let entry = calibre.get(book.on_card, &book.path)?;
            if let Some(found) = entry.uuid.as_deref().and_then(|u| by_uuid.get(u)) {
                return of_kind(found, comic).first().copied();
            }
            let id = entry.application_id?;
            let title = title_key(&entry.title);
            by_id
                .get(&id)?
                .iter()
                .copied()
                .find(|l| title_key(&l.title) == title)
        };
        let by_title = || {
            let attribution = book
                .attribution
                .as_deref()
                .filter(|a| !normalize(a).is_empty())
                .or_else(|| {
                    calibre
                        .get(book.on_card, &book.path)?
                        .authors
                        .as_deref()
                        .filter(|a| !normalize(a).is_empty())
                });
            let candidates = by_title
                .get(&title_key(&book.title))
                .map(|books| of_kind(books, comic))
                .unwrap_or_default();
            match candidates.as_slice() {
                [only] => authors_agree(attribution, &only.authors).then_some(*only),
                many => {
                    let attribution = attribution?;
                    let whole = |title: &str| squeeze(title).to_lowercase();
                    let title = whole(&book.title);
                    let of_author = |l: &&LibraryBook| names_an_author(attribution, &l.authors);
                    let mut books = many.iter().copied();
                    books
                        .clone()
                        .find(|l| whole(&l.title) == title && of_author(l))
                        .or_else(|| books.find(of_author))
                }
            }
        };
        let found = by_key
            .get(&book.key())
            .copied()
            .or_else(by_calibre)
            .or_else(by_title);
        if let Some(found) = found {
            matches.push((found.id, book));
        }
    }
    matches
}

#[cfg(test)]
#[path = "calibre_title_match_needs_the_author_tests.rs"]
mod calibre_title_match_needs_the_author_tests;

#[cfg(test)]
#[path = "calibre_authors_of_the_list_tests.rs"]
mod calibre_authors_of_the_list_tests;

#[cfg(test)]
#[path = "calibre_many_books_tests.rs"]
mod calibre_many_books_tests;

#[cfg(test)]
#[path = "calibre_stream_and_maps_tests.rs"]
mod calibre_stream_and_maps_tests;

#[cfg(test)]
#[path = "calibre_lone_surrogates_tests.rs"]
mod calibre_lone_surrogates_tests;

#[cfg(test)]
#[path = "calibre_comic_and_text_tests.rs"]
mod calibre_comic_and_text_tests;
