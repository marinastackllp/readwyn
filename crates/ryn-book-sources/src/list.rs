//! The limits keep a hostile book list small. The tool that publishes a list uses the same
//! functions, so the app takes each entry that the tool wrote.

use std::collections::HashSet;
use std::fmt;

use ryn_api::{BookEntry, BookListFault, FileHash, MAX_BOOK_LIST_ENTRIES, SourceFile};
use ryn_parse::clean::{clean_lines, clean_value};
use serde::de::{IgnoredAny, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::value::RawValue;

pub const VERSION: u64 = 1;

/// Some thousands of entries with long descriptions.
pub const MAX_LIST_BYTES: u64 = 16 * 1024 * 1024;
/// Larger than each valid entry, also if its writer escapes each character that is not ASCII.
const MAX_ENTRY_BYTES: usize = 256 * 1024;

/// Of ASCII. An entry with a value past this limit, or past one of the next limits, is left out.
const MAX_ID_BYTES: usize = 128;
/// Of the title, and of the subtitle: old books have titles of some hundred characters.
const MAX_TITLE_BYTES: usize = 2_000;
/// Of one author or translator, with each title of the person.
const MAX_NAME_BYTES: usize = 500;
/// Of the authors, and of the translators: a collection names each writer.
const MAX_NAMES: usize = 50;
/// Some thousands of words: the page shows the whole description.
const MAX_DESCRIPTION_BYTES: usize = 20_000;
/// Some words in each script.
const MAX_GENRE_BYTES: usize = 200;
/// Of one entry: a real book has a few.
const MAX_GENRES: usize = 20;
/// The longest known works have some millions of words.
const MAX_WORDS: u64 = 100_000_000;
const YEARS: std::ops::RangeInclusive<i32> = -5_000..=9_999;
/// Far above a book with many pictures. It bounds what one entry can write to the disk.
const MAX_EPUB_BYTES: u64 = 1024 * 1024 * 1024;
/// A JPEG with a width of 480 px takes less than a tenth of it.
pub const MAX_COVER_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadList {
    pub entries: Vec<BookEntry>,
    pub left_out: Vec<LeftOut>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("entry {place}: {fault}")]
pub struct LeftOut {
    /// From 0.
    pub place: usize,
    pub fault: EntryFault,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum EntryFault {
    #[error("it has too many bytes")]
    TooLarge,
    #[error("a field is missing, is there twice, or has the wrong type")]
    NotReadable,
    #[error("the value of `{0}` is not valid")]
    Field(&'static str),
    #[error("an earlier entry has the same `{0}`")]
    Duplicate(&'static str),
    #[error("it and each entry after it are past the limit of the entries")]
    PastLimit,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WriteFault {
    #[error(transparent)]
    Entry(#[from] LeftOut),
    #[error("the book list has too many bytes")]
    TooLarge,
}

#[derive(Deserialize)]
struct Document<'a> {
    version: u64,
    // As raw text: a newer format can have another form here, and one bad entry must not fail the
    // others.
    #[serde(borrow, default)]
    entries: Option<&'a RawValue>,
}

pub fn read_list(bytes: &[u8]) -> Result<ReadList, BookListFault> {
    if bytes.len() as u64 > MAX_LIST_BYTES || !starts_an_object(bytes) {
        return Err(BookListFault::BadAnswer);
    }
    let document: Document = serde_json::from_slice(bytes).map_err(|_| BookListFault::BadAnswer)?;
    match document.version {
        VERSION => {}
        newer if newer > VERSION => return Err(BookListFault::NewerFormat),
        _ => return Err(BookListFault::BadAnswer),
    }
    let entries = document.entries.ok_or(BookListFault::BadAnswer)?;
    serde_json::Deserializer::from_str(entries.get())
        .deserialize_seq(Entries)
        .map_err(|_| BookListFault::BadAnswer)
}

/// Serde also takes an array for a struct.
fn starts_an_object(json: &[u8]) -> bool {
    json.trim_ascii_start().first() == Some(&b'{')
}

struct Entries;

impl<'de> Visitor<'de> for Entries {
    type Value = ReadList;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Not UI text: an error for developers.
        f.write_str("the entries of a book list")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<ReadList, A::Error> {
        let mut list = ReadList {
            entries: Vec::new(),
            left_out: Vec::new(),
        };
        let mut seen = Seen::default();
        for place in 0..MAX_BOOK_LIST_ENTRIES {
            let Some(raw) = seq.next_element::<&RawValue>()? else {
                return Ok(list);
            };
            match read_entry(raw.get()).and_then(|entry| seen.check(entry)) {
                Ok(entry) => list.entries.push(entry),
                Err(fault) => list.left_out.push(LeftOut { place, fault }),
            }
        }
        if seq.next_element::<IgnoredAny>()?.is_some() {
            list.left_out.push(LeftOut {
                place: MAX_BOOK_LIST_ENTRIES,
                fault: EntryFault::PastLimit,
            });
            while seq.next_element::<IgnoredAny>()?.is_some() {}
        }
        Ok(list)
    }
}

/// The page and the queue find an entry by its ID, and the library finds it by its EPUB file.
#[derive(Default)]
struct Seen {
    ids: HashSet<String>,
    epubs: HashSet<FileHash>,
}

impl Seen {
    fn check(&mut self, entry: BookEntry) -> Result<BookEntry, EntryFault> {
        if self.ids.contains(&entry.id) {
            return Err(EntryFault::Duplicate("id"));
        }
        if !self.epubs.insert(entry.epub.sha256.clone()) {
            return Err(EntryFault::Duplicate("epub"));
        }
        self.ids.insert(entry.id.clone());
        Ok(entry)
    }
}

fn read_entry(json: &str) -> Result<BookEntry, EntryFault> {
    if json.len() > MAX_ENTRY_BYTES {
        return Err(EntryFault::TooLarge);
    }
    if !starts_an_object(json.as_bytes()) {
        return Err(EntryFault::NotReadable);
    }
    let entry = serde_json::from_str(json).map_err(|_| EntryFault::NotReadable)?;
    check_entry(entry)
}

pub fn check_entry(entry: BookEntry) -> Result<BookEntry, EntryFault> {
    let subtitle = match entry.subtitle {
        Some(text) if text.len() > MAX_TITLE_BYTES => return Err(EntryFault::Field("subtitle")),
        Some(text) => clean_value(&text),
        None => None,
    };
    if !is_id(&entry.id) {
        return Err(EntryFault::Field("id"));
    }
    if entry.year.is_some_and(|year| !YEARS.contains(&year)) {
        return Err(EntryFault::Field("year"));
    }
    if !ryn_formats::is_language_code(&entry.language) {
        return Err(EntryFault::Field("language"));
    }
    if entry.genres.is_empty() {
        return Err(EntryFault::Field("genres"));
    }
    if !(1..=MAX_WORDS).contains(&entry.words) {
        return Err(EntryFault::Field("words"));
    }
    if !is_day(&entry.added) {
        return Err(EntryFault::Field("added"));
    }
    Ok(BookEntry {
        title: value("title", &entry.title, MAX_TITLE_BYTES)?,
        subtitle,
        authors: values("authors", &entry.authors, MAX_NAMES, MAX_NAME_BYTES)?,
        translators: values("translators", &entry.translators, MAX_NAMES, MAX_NAME_BYTES)?,
        description: paragraphs(&entry.description)?,
        genres: values("genres", &entry.genres, MAX_GENRES, MAX_GENRE_BYTES)?,
        epub: file("epub", entry.epub, MAX_EPUB_BYTES)?,
        cover: file("cover", entry.cover, MAX_COVER_BYTES)?,
        ..entry
    })
}

pub(crate) fn is_title(text: &str) -> bool {
    value("title", text, MAX_TITLE_BYTES).as_deref() == Ok(text)
}

pub(crate) fn is_epub(epub: &SourceFile) -> bool {
    file("epub", epub.clone(), MAX_EPUB_BYTES).is_ok()
}

pub(crate) fn is_id(id: &str) -> bool {
    let in_id = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
    (1..=MAX_ID_BYTES).contains(&id.len()) && id.bytes().all(in_id)
}

fn is_day(text: &str) -> bool {
    text.len() == "YYYY-MM-DD".len()
        && ryn_api::details::parse_pubdate(text).is_ok_and(|day| day.as_deref() == Some(text))
}

fn value(field: &'static str, text: &str, max: usize) -> Result<String, EntryFault> {
    (text.len() <= max)
        .then(|| clean_value(text))
        .flatten()
        .ok_or(EntryFault::Field(field))
}

fn values(
    field: &'static str,
    texts: &[String],
    max: usize,
    max_bytes: usize,
) -> Result<Vec<String>, EntryFault> {
    if texts.len() > max {
        return Err(EntryFault::Field(field));
    }
    texts
        .iter()
        .map(|text| value(field, text, max_bytes))
        .collect()
}

fn paragraphs(text: &str) -> Result<String, EntryFault> {
    let fault = EntryFault::Field("description");
    if text.len() > MAX_DESCRIPTION_BYTES {
        return Err(fault);
    }
    let lines = clean_lines(text);
    let paragraphs: Vec<&str> = lines
        .split('\n')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if paragraphs.is_empty() {
        return Err(fault);
    }
    Ok(paragraphs.join("\n"))
}

fn file(field: &'static str, file: SourceFile, max: u64) -> Result<SourceFile, EntryFault> {
    if (1..=max).contains(&file.size) {
        Ok(file)
    } else {
        Err(EntryFault::Field(field))
    }
}

pub fn write_list(entries: &[BookEntry]) -> Result<Vec<u8>, WriteFault> {
    #[derive(Serialize)]
    struct Document {
        version: u64,
        entries: Vec<BookEntry>,
    }
    let checked = |(place, entry): (usize, &BookEntry)| {
        check_entry(entry.clone()).map_err(|fault| LeftOut { place, fault })
    };
    let document = Document {
        version: VERSION,
        entries: entries
            .iter()
            .enumerate()
            .map(checked)
            .collect::<Result<_, _>>()?,
    };
    let bytes = serde_json::to_vec(&document).map_err(|_| WriteFault::TooLarge)?;
    let read = read_list(&bytes).map_err(|_| WriteFault::TooLarge)?;
    match read.left_out.into_iter().next() {
        Some(left_out) => Err(left_out.into()),
        None => Ok(bytes),
    }
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "list_clean_text_tests.rs"]
mod clean_text_tests;
