//! `notes.txt` at the root of the storage of an Android Tolino: the file to which the device
//! appends an entry for each highlight, note, bookmark, and saved change of a highlight,
//! from firmware 1.6.0 to 16.2.2; firmware 1.2.x writes no file (the private note
//! `tolino.md`; `docs/devices/kobo.md`, "The Android Tolinos").
//!
//! An entry has these lines: the title of the book with its author in parentheses, the line
//! of facts (the kind word, the page part, and the note text), the marked text in double
//! quotation marks, and the date line (a phrase, the date, and the time). An empty line, a
//! line of 35 hyphen-minus characters, and an empty line end it. A bookmark has its name on
//! the line of facts and no line of marked text. The words, the page phrase, the date
//! phrases, and the form of the date are in the language of the device at the time of the
//! entry: one table holds them ([`words::LANGUAGES`]). An entry that no row of the table
//! reads is unknown: it stays out, and the review counts it.
//!
//! The file only grows, and the device never reads it back. A saved change of a highlight
//! appends a second entry, and a deleted highlight keeps its entry. Readwyn never writes
//! the file.

use ryn_api::Timestamp;
use unicode_normalization::UnicodeNormalization;

#[path = "android_tolino_notes_words.rs"]
mod words;

/// The path of the file under the root of the storage.
pub const NOTES: &str = "notes.txt";

/// The start of the position of a highlight from `notes.txt`: `tolino-page:12-13`. The page
/// of the device is no place in the book: the sync never reads a place from this position
/// (`docs/devices/kobo.md`, "The Android Tolinos").
// Not UI text: the position of a highlight in the log.
pub const POSITION_PREFIX: &str = "tolino-page:";

/// The kind of an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Highlight,
    /// A highlight with a note.
    Note,
    Bookmark,
}

/// One highlight, note, or bookmark of `notes.txt`: the entries of the same title, page
/// part, and marked text (or bookmark name), merged in the order of the file.
#[derive(Debug, Clone, PartialEq)]
pub struct NoteEntry {
    /// The ID: `tolino-` and the first 8 bytes of the SHA-1 of the title, the page part, and
    /// the marked text, in hexadecimal ([`entry_id`]). A saved change of a highlight keeps
    /// them, so it keeps the ID, and a second read gives the same IDs.
    pub id: String,
    /// The title. An empty title is a bookmark of a book without a title (from 10.0.1).
    pub title: String,
    pub author: Option<String>,
    /// The kind of the last entry: a saved change can give a highlight a note.
    pub kind: EntryKind,
    /// The first and the last page of the device, at the font settings of that time. It is
    /// no place in the book.
    pub pages: Option<(u32, u32)>,
    /// The note text of the last entry.
    pub note: Option<String>,
    /// The marked text, without its quotation marks; for a bookmark, its name.
    pub marked: String,
    /// The date of the first entry, and the date of the last entry (a saved change), in the
    /// time zone of this computer: the device writes its local time without a zone.
    pub added: Timestamp,
    pub modified: Timestamp,
}

/// What a read of `notes.txt` gives.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Notes {
    /// The highlights, notes, and bookmarks, in the order of their first entry, each ID once.
    pub entries: Vec<NoteEntry>,
    /// The entries that no row of the table reads: no line of facts with a kind word, no
    /// date line with a phrase and a date form of a row, or a highlight without its line
    /// of marked text.
    pub unknown: usize,
}

/// The highlights of the book at the device path `path` from its entries of `notes.txt`:
/// a highlight entry gives a highlight, and a note entry gives a highlight with its note. A
/// bookmark stays out, and so does an entry without marked text. A highlight has no colour:
/// the file has none, so a colour of the library stays, and a new highlight comes in as
/// yellow.
pub fn annotations(path: &str, entries: &[&NoteEntry]) -> Vec<crate::DeviceAnnotation> {
    entries
        .iter()
        .filter(|e| e.kind != EntryKind::Bookmark && !e.marked.trim().is_empty())
        .map(|e| crate::DeviceAnnotation {
            id: e.id.clone(),
            book_path: path.to_owned(),
            on_card: false,
            kind: match e.note {
                Some(_) => ryn_api::AnnotationKind::Note,
                None => ryn_api::AnnotationKind::Highlight,
            },
            text: e.marked.clone(),
            note: e.note.clone(),
            chapter_title: None,
            chapter_index: None,
            chapter_progress: 0.0,
            position: match e.pages {
                Some((first, last)) => format!("{POSITION_PREFIX}{first}-{last}"),
                None => POSITION_PREFIX.to_owned(),
            },
            created: Some(e.added),
            modified: Some(e.modified),
            chapter_entry: None,
            start: None,
            end: None,
            color: None,
            points: None,
        })
        .collect()
}

/// Reads the text of `notes.txt`.
/// The device writes UTF-8 without a byte order mark and LF; a byte order mark and CR LF of
/// a program on a computer count too.
pub fn parse(file: &str) -> Notes {
    let file = ryn_parse::bytes::text_without_boms(file);
    let lines: Vec<&str> = file
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let mut notes = Notes::default();
    let mut index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (n, block) in lines.split(|l| is_separator(l)).enumerate() {
        // The empty line after a separator is the extra line end of the write before.
        let block = match block {
            [first, rest @ ..] if n > 0 && first.is_empty() => rest,
            _ => block,
        };
        let end = block.iter().rposition(|l| !l.trim().is_empty());
        let Some(end) = end else { continue };
        let Some(found) = entry(&block[..=end]) else {
            notes.unknown += 1;
            continue;
        };
        match index.get(&found.id) {
            Some(&at) => {
                let known = &mut notes.entries[at];
                known.kind = found.kind;
                known.note = found.note;
                known.author = found.author;
                known.added = known.added.min(found.added);
                known.modified = known.modified.max(found.modified);
            }
            None => {
                index.insert(found.id.clone(), notes.entries.len());
                notes.entries.push(found);
            }
        }
    }
    notes
}

/// The separator of the entries: exactly 35 hyphen-minus characters.
fn is_separator(line: &str) -> bool {
    line.len() == 35 && line.bytes().all(|b| b == b'-')
}

/// One entry from its lines, without the empty lines around the separator: the title lines,
/// the line of facts (the first line after the title line with a kind word of the table),
/// the lines of the note text and of the marked text, and the date line at the end. For a
/// highlight or a note, the note text is the rest of the line of facts and each line before
/// the line of the marked text; an entry without a line of marked text is unknown.
fn entry(lines: &[&str]) -> Option<NoteEntry> {
    let (date_line, body) = lines.split_last()?;
    let date = words::date_line(date_line)?;
    let at = (1..body.len()).find(|&i| words::facts(body[i]).is_some())?;
    let facts = words::facts(body[at])?;
    let middle = &body[at + 1..];
    let (note, marked) = if facts.kind == EntryKind::Bookmark {
        // The name between the outer quotation marks, on the line of facts and the lines
        // after it.
        let text = std::iter::once(facts.rest)
            .chain(middle.iter().copied())
            .collect::<Vec<_>>()
            .join("\n");
        let name = match (text.find('"'), text.rfind('"')) {
            (Some(open), Some(close)) if open < close => text[open + 1..close].to_owned(),
            _ => text.trim().to_owned(),
        };
        (String::new(), name)
    } else {
        // The marked text starts at the first line after the line of facts that starts
        // with a quotation mark, and ends at the last quotation mark before the date line.
        let quoted = middle.iter().position(|l| l.starts_with('"'))?;
        let marked = middle[quoted..].join("\n");
        let marked = marked.strip_prefix('"')?.strip_suffix('"')?.to_owned();
        let note = std::iter::once(facts.rest)
            .chain(middle[..quoted].iter().copied())
            .collect::<Vec<_>>()
            .join("\n");
        (note.trim().to_owned(), marked)
    };
    let (title, author) = title_and_author(body[..at].join("\n").trim_matches('\n'));
    Some(NoteEntry {
        id: entry_id(facts.kind, &title, facts.pages, &marked),
        title,
        author,
        kind: facts.kind,
        pages: facts.pages,
        note: (!note.is_empty()).then_some(note),
        marked,
        added: date,
        modified: date,
    })
}

/// The title and the author of the title lines. From 10.0.1, a bookmark of a book without a
/// title has no title: its title line starts with the space before the author, or is empty.
fn title_and_author(line: &str) -> (String, Option<String>) {
    if let Some(author) = line.strip_prefix(" (").and_then(|l| l.strip_suffix(')')) {
        return (String::new(), Some(author.trim().to_owned()));
    }
    crate::titles::title_and_author(line.trim())
}

/// The ID of the highlight, note, or bookmark: `tolino-` and the first 8 bytes of the SHA-1
/// of its kind (a bookmark or not), its title, its page part, and its marked text (or
/// name), in NFC. The entries of one highlight match by the title, the page, and the marked
/// text: the author text changes with the firmware, and the kind and the note with a saved
/// change.
fn entry_id(kind: EntryKind, title: &str, pages: Option<(u32, u32)>, marked: &str) -> String {
    use sha1::{Digest, Sha1};
    let bookmark = kind == EntryKind::Bookmark;
    let pages = pages.map_or(String::new(), |(a, b)| format!("{a}-{b}"));
    let text: String = format!("{bookmark}\n{title}\n{pages}\n{marked}")
        .nfc()
        .collect();
    let digest = Sha1::digest(text.as_bytes());
    // Not UI text: the ID of a highlight in the library.
    format!("tolino-{}", hex::encode(&digest[..8]))
}

#[cfg(test)]
#[path = "android_tolino_notes_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "android_tolino_notes_languages_tests.rs"]
mod languages_tests;
