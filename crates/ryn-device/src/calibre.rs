use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;
use std::path::Path;

use ryn_api::BookId;
use serde::Deserializer;
use serde::de::{self, DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use unicode_normalization::UnicodeNormalization;

use crate::files::read_device_file_checked;
use crate::{DeviceBook, DeviceError, io_error, nfc};

/// The list of the books that calibre wrote to a device or a card, at its root.
pub const LIST_FILE: &str = "metadata.calibre";

/// The file of calibre at the root of a device or a card that names it: its location code
/// (`location_code`: `main` for the device, `A` for a card) and its name.
pub const DRIVE_INFO_FILE: &str = "driveinfo.calibre";

/// The files of calibre at the root of a device or a card that the sync reads.
pub const FILES: [&str; 2] = [LIST_FILE, DRIVE_INFO_FILE];

/// The largest `metadata.calibre` that the app reads: 128 MiB. calibre writes some KB for
/// each book, so a device with tens of thousands of books stays far below it. The limit
/// keeps a huge or endless file of a device from taking all memory (`docs/security.md`).
pub const MAX_CALIBRE_LIST: u64 = 128 << 20;

/// The most entries of `metadata.calibre` that the app keeps; the entries after them are
/// not read. The largest library that Readwyn measures has 60,000 books. The reader keeps
/// no other value of the list, so a list of millions of small values costs no memory
/// for each (`docs/security.md`).
pub const MAX_CALIBRE_ENTRIES: usize = 500_000;

fn normalize(text: &str) -> String {
    text.nfc()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// True if the attribution of a device book does not disagree with the authors of a
/// library book of the same title, as [`match_books`] compares them: a device book without
/// an attribution, or a library book without authors, agrees; else the attribution must
/// name one of the authors.
fn authors_agree(attribution: Option<&str>, authors: &[String]) -> bool {
    match attribution.filter(|a| !normalize(a).is_empty()) {
        Some(a) if !authors.is_empty() => names_an_author(a, authors),
        _ => true,
    }
}

/// One entry of `metadata.calibre`, the book list that calibre keeps on each storage of
/// a device. It maps a device path (`lpath`) to calibre's book `uuid` and book ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalibreEntry {
    pub lpath: String,
    pub on_card: bool,
    pub uuid: Option<String>,
    pub application_id: Option<u64>,
    pub title: String,
    /// The authors with `, ` between them, as in [`DeviceBook::attribution`]. None if the
    /// entry names no author: calibre can leave them blank.
    pub authors: Option<String>,
}

/// Reads `metadata.calibre` at a storage root. A missing or damaged file gives no
/// entries; matching then falls back to title and author. A file that the disk cannot read
/// gives no entries too: [`read_calibre_list_checked`] tells it apart. The list is read as
/// a stream: an element that is not an entry is skipped without a value in memory, and at
/// most [`MAX_CALIBRE_ENTRIES`] entries are kept.
pub fn read_calibre_list(root: &Path, on_card: bool) -> Vec<CalibreEntry> {
    read_calibre_list_checked(root, on_card).unwrap_or_default()
}

/// As [`read_calibre_list`], but a fault of the disk is an error, not "no entries": a sync
/// that matched the books without the list would plan other changes (`docs/storage.md`,
/// "Faults of the computer").
pub fn read_calibre_list_checked(
    root: &Path,
    on_card: bool,
) -> Result<Vec<CalibreEntry>, DeviceError> {
    let path = root.join(LIST_FILE);
    let read = read_device_file_checked(&path, MAX_CALIBRE_LIST).map_err(io_error(&path))?;
    let Some(bytes) = read else {
        return Ok(Vec::new());
    };
    Ok(parse_calibre_list(&bytes, on_card))
}

/// The entries of the bytes of a `metadata.calibre` file, as [`read_calibre_list`] reads
/// them. A file that is not a JSON list gives none. An escape of a lone surrogate in a
/// text reads as U+FFFD ([`mend_surrogates`]), so one bad text does not drop the list.
pub fn parse_calibre_list(bytes: &[u8], on_card: bool) -> Vec<CalibreEntry> {
    let bytes = mend_surrogates(bytes);
    let mut reader = serde_json::Deserializer::from_slice(&bytes);
    let Ok(entries) = reader.deserialize_seq(ListVisitor { on_card }) else {
        return Vec::new();
    };
    // Bytes after the list make the file damaged, as for a parse of the whole file.
    if reader.end().is_err() {
        return Vec::new();
    }
    entries
}

/// The bytes of a JSON text with each escape of a lone surrogate (`\ud800` without a low
/// surrogate after it, or `\udc00` without a high one before it) as `\ufffd`, an escape of
/// the same length. JSON allows such an escape, but it names no character, and the
/// parser of the list refuses the whole file for it (`docs/security.md`). A text without
/// such an escape keeps its bytes.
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
                    // A pair: both escapes stay.
                    i += 12;
                    continue;
                }
                if (0xD800..0xE000).contains(&unit) {
                    let mended = out.get_or_insert_with(|| bytes.to_vec());
                    mended[i + 2..i + 6].copy_from_slice(b"fffd");
                }
                i += 6;
            }
            // Another escape: the next byte is part of it.
            b'\\' => i += 2,
            _ => i += 1,
        }
    }
    match out {
        Some(mended) => Cow::Owned(mended),
        None => Cow::Borrowed(bytes),
    }
}

/// The 16-bit unit of the four hexadecimal digits at `at`, if they are there.
fn hex_unit(bytes: &[u8], at: usize) -> Option<u32> {
    let digits = bytes.get(at..at + 4)?;
    let text = std::str::from_utf8(digits).ok()?;
    if !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(text, 16).ok()
}

/// Reads the list one element at a time.
struct ListVisitor {
    on_card: bool,
}

impl<'de> Visitor<'de> for ListVisitor {
    type Value = Vec<CalibreEntry>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not UI text: a parse error of a device file, for developers.
        f.write_str("a list of books")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let mut entries = Vec::new();
        while entries.len() < MAX_CALIBRE_ENTRIES {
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

/// One element of the list: an entry if it is an object with a text `lpath`, else
/// nothing.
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
            // A value of another type is no value. Of two fields of one name, the last
            // counts, as in a JSON object.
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

/// The value of a field of an entry: its text if it is a text, its number if it is a
/// number of `u64`, and the texts of a list that are not blank, with `, ` between them.
/// Another value is read and dropped.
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

/// An element of a list that is the value of a field. A list in the list is skipped without
/// a recursion, so its depth does not matter.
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

/// True if the attribution of a device book names one of `authors`: the attribution holds
/// the author with the spaces and the punctuation left out (`J.R.R. Tolkien` for
/// `J. R. R. Tolkien`, also among other authors), or it has each word of the author in any
/// order (`Austen, Jane` for `Jane Austen`).
fn names_an_author(attribution: &str, authors: &[String]) -> bool {
    let joined = normalize(attribution);
    let words: Vec<String> = attribution
        .split(|c: char| c.is_whitespace() || c == ',')
        .map(normalize)
        .filter(|w| !w.is_empty())
        .collect();
    authors.iter().any(|author| {
        let whole = normalize(author);
        if whole.is_empty() {
            return false;
        }
        joined.contains(&whole)
            || author
                .split(|c: char| c.is_whitespace() || c == ',')
                .map(normalize)
                .filter(|w| !w.is_empty())
                .all(|w| words.contains(&w))
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct LibraryBook {
    pub id: BookId,
    pub title: String,
    pub authors: Vec<String>,
    /// The device key ([`DeviceBook::key`]) that the app recorded.
    pub device_path: Option<String>,
    pub calibre_uuid: Option<String>,
}

/// The entries of calibre's device book lists by storage and device path (`lpath`). A
/// lookup in it does not search the whole list, so a long list and many book files stay
/// linear (`docs/security.md`). Of several entries of one path, the first one counts.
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

    /// The first entry of the path `lpath` on the storage.
    pub fn get(&self, on_card: bool, lpath: &str) -> Option<&'a CalibreEntry> {
        self.first_of(on_card, &[lpath])
    }

    /// The first entry in the list whose path is one of `lpaths`, on the storage.
    pub fn first_of(&self, on_card: bool, lpaths: &[&str]) -> Option<&'a CalibreEntry> {
        let first = lpaths
            .iter()
            .filter_map(|lpath| self.by_path.get(&(on_card, *lpath)))
            .min()?;
        self.entries.get(*first)
    }
}

/// Matches device books to library books, in this order:
/// 1. The device key that the app recorded when it copied or matched the book.
/// 2. calibre's device book list (`metadata.calibre`): the entry for the device path
///    gives calibre's book `uuid`, which the importer keeps. A calibre book ID alone is
///    not enough, because each calibre library numbers its books from 1; it counts only
///    if the title matches too.
/// 3. The title, if the authors do not disagree: if the device book has an attribution
///    (its own, else the authors of its entry in calibre's list) and the library book has
///    authors, the attribution must name one of them (`names_an_author`). A book of the
///    same title by another author is another book: a match would give it the reading
///    state of the device book, and a send would write over the device book. If several
///    library books share the title, the one whose author the attribution names.
///
/// Each rule takes the first library book in library order, and the first entry of a path
/// in calibre's list. The library and the calibre list go into maps once, so the work
/// stays linear in the number of books of the device, of the book files without a row, and
/// of the entries of `metadata.calibre`, also for a device database that lists very many
/// books (`docs/security.md`).
pub fn match_books<'a>(
    device: &'a [DeviceBook],
    library: &[LibraryBook],
    calibre: &[CalibreEntry],
) -> Vec<(BookId, &'a DeviceBook)> {
    let calibre = CalibreIndex::new(calibre);
    let mut by_key: HashMap<String, &LibraryBook> = HashMap::new();
    let mut by_uuid: HashMap<&str, &LibraryBook> = HashMap::new();
    let mut by_id: HashMap<u64, Vec<&LibraryBook>> = HashMap::new();
    let mut by_title: HashMap<String, Vec<&LibraryBook>> = HashMap::new();
    for book in library {
        if let Some(path) = &book.device_path {
            by_key.entry(nfc(path)).or_insert(book);
        }
        if let Some(uuid) = &book.calibre_uuid {
            by_uuid.entry(uuid.as_str()).or_insert(book);
        }
        by_id.entry(book.id.0).or_default().push(book);
        by_title
            .entry(normalize(&book.title))
            .or_default()
            .push(book);
    }
    let mut matches = Vec::new();
    for book in device {
        let by_calibre = || {
            let entry = calibre.get(book.on_card, &book.path)?;
            if let Some(found) = entry.uuid.as_deref().and_then(|u| by_uuid.get(u)) {
                return Some(*found);
            }
            let id = entry.application_id?;
            let title = normalize(&entry.title);
            by_id
                .get(&id)?
                .iter()
                .copied()
                .find(|l| normalize(&l.title) == title)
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
                .get(&normalize(&book.title))
                .map_or(&[][..], Vec::as_slice);
            match candidates {
                // A book of the same title by another author is another book.
                [only] => authors_agree(attribution, &only.authors).then_some(*only),
                many => many
                    .iter()
                    .copied()
                    .find(|l| attribution.is_some_and(|a| names_an_author(a, &l.authors))),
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
