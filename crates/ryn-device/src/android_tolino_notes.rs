//! The device only appends to `notes.txt`: a saved change of a highlight adds a second entry, and a
//! deleted highlight keeps its entry.

use std::collections::HashMap;

use ryn_api::Timestamp;
use unicode_normalization::UnicodeNormalization;

#[path = "android_tolino_notes_words.rs"]
mod words;

pub const NOTES: &str = "notes.txt";

/// The page of the device is no place in the book: never read a place from this position.
// Not UI text: the position of a highlight in the log.
pub const POSITION_PREFIX: &str = "tolino-page:";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Highlight,
    Note,
    Bookmark,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NoteEntry {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub kind: EntryKind,
    pub pages: Option<(u32, u32)>,
    pub note: Option<String>,
    pub marked: String,
    pub added: Timestamp,
    pub modified: Timestamp,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Notes {
    pub entries: Vec<NoteEntry>,
    pub unknown: usize,
}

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
            headings: None,
        })
        .collect()
}

pub fn parse(file: &str) -> Notes {
    let file = ryn_parse::bytes::text_without_boms(file);
    let lines: Vec<&str> = file
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    let mut notes = Notes::default();
    let mut index: HashMap<String, usize> = HashMap::new();
    // `None`: the text is marked on several pages, so a change on another page names none of them.
    let mut by_text: HashMap<String, Option<usize>> = HashMap::new();
    for (n, block) in lines.split(|l| is_separator(l)).enumerate() {
        // The empty line after a separator is the extra line end of the write before.
        let block = match block {
            [first, rest @ ..] if n > 0 && first.is_empty() => rest,
            _ => block,
        };
        let end = block.iter().rposition(|l| !l.trim().is_empty());
        let Some(end) = end else { continue };
        let Some((saved, found)) = entry(&block[..=end]) else {
            notes.unknown += 1;
            continue;
        };
        let text = entry_id(found.kind, &found.title, None, &found.marked);
        // The page of a change is another one after a change of the font size.
        let known = index.get(&found.id).copied().or_else(|| {
            (saved == words::Saved::Changed)
                .then(|| by_text.get(&text).copied().flatten())
                .flatten()
        });
        match known {
            Some(at) => {
                let known = &mut notes.entries[at];
                known.kind = found.kind;
                known.note = found.note;
                known.author = found.author;
                known.added = known.added.min(found.added);
                known.modified = known.modified.max(found.modified);
            }
            None => {
                let at = notes.entries.len();
                index.insert(found.id.clone(), at);
                by_text
                    .entry(text)
                    .and_modify(|only| *only = None)
                    .or_insert(Some(at));
                notes.entries.push(found);
            }
        }
    }
    notes
}

fn is_separator(line: &str) -> bool {
    line.len() == 35 && line.bytes().all(|b| b == b'-')
}

fn entry(lines: &[&str]) -> Option<(words::Saved, NoteEntry)> {
    let (date_line, body) = lines.split_last()?;
    let (saved, date) = words::date_line(date_line)?;
    let at = (1..body.len()).find(|&i| words::facts(body[i]).is_some())?;
    let facts = words::facts(body[at])?;
    let middle = &body[at + 1..];
    let (note, marked) = if facts.kind == EntryKind::Bookmark {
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
    let entry = NoteEntry {
        id: entry_id(facts.kind, &title, facts.pages, &marked),
        title,
        author,
        kind: facts.kind,
        pages: facts.pages,
        note: (!note.is_empty()).then_some(note),
        marked,
        added: date,
        modified: date,
    };
    Some((saved, entry))
}

/// From 10.0.1, the title line of a bookmark of a book without a title starts with the space before
/// the author, or is empty.
fn title_and_author(line: &str) -> (String, Option<String>) {
    if let Some(author) = line.strip_prefix(" (").and_then(|l| l.strip_suffix(')')) {
        return (String::new(), Some(author.trim().to_owned()));
    }
    crate::titles::title_and_author(line.trim())
}

/// The ID has no author, no note, and only the bookmark part of the kind: the author text changes
/// with the firmware, and the kind and the note with a saved change.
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
