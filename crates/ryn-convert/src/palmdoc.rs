//! Converts a PalmDOC (`TEXtREAd`) book: plain text in Windows-1252, and optional
//! bookmark records after the text records. A bookmark record is 20 bytes: a name of 16
//! bytes (NUL-padded) and the offset of the bookmark in the text.
//!
//! The text becomes paragraphs: separated by blank lines if the text has them, else one
//! paragraph for each line. A paragraph break replaces whitespace only, so the canonical
//! text stays. Each bookmark becomes a table-of-contents entry, and a chapter starts at a
//! bookmark that is at the start of a paragraph.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ryn_parse::bytes::be_u32;
use ryn_parse::escape;

use crate::ConvertError;
use crate::book::{Book, CLEANER_SHEET, DIR, TEXT, cleaner_sheet, uuid_for};
use crate::epub_out::{Dc, Metadata, TocEntry, relative};
use crate::html::{self, xml_text};
use crate::mobi::Section;
use crate::mobi6::{ANCHOR, MAX_TOC_ENTRIES, build_parts, href_of, link_parts};

#[derive(Debug, Clone, PartialEq)]
pub struct Bookmark {
    pub name: String,
    /// The offset in the text, in characters (Windows-1252 has one byte per character).
    pub offset: usize,
}

/// The bookmarks of the book, in the order of their records. A bookmark with the name
/// and the offset of an earlier one is left out: a crafted book can repeat one bookmark
/// in each of 65,000 records, and each one would become an anchor and an entry of the
/// table of contents at the same place (`docs/security.md`). At most
/// [`MAX_TOC_ENTRIES`] bookmarks.
pub fn bookmarks(section: &Section) -> Vec<Bookmark> {
    let mut out = Vec::new();
    let mut seen: HashSet<(String, usize)> = HashSet::new();
    let mut index = section.header.text_records + 1;
    while let Some(record) = section.record(index) {
        if out.len() >= MAX_TOC_ENTRIES {
            break;
        }
        index += 1;
        if record.len() != 20 {
            continue;
        }
        let Some(offset) = be_u32(record, 16) else {
            continue;
        };
        let offset = offset as usize;
        if section.header.text_length > 0 && offset > section.header.text_length {
            continue;
        }
        let name = &record[..16];
        let name = &name[..name.iter().position(|&b| b == 0).unwrap_or(16)];
        let name = ryn_formats::decode_cp1252(name).trim().to_owned();
        if !seen.insert((name.clone(), offset)) {
            continue;
        }
        out.push(Bookmark { name, offset });
    }
    out
}

pub fn text(section: &Section) -> Result<String, ConvertError> {
    Ok(ryn_formats::decode_cp1252(&section.text()?))
}

/// The start of each paragraph: the first character that is not whitespace after a
/// blank line, or, if the text has few blank lines, after each line break.
fn paragraph_starts(chars: &[char]) -> Vec<usize> {
    let lines = chars.iter().filter(|&&c| c == '\n').count().max(1);
    let mut blank_lines = 0usize;
    let mut newlines_in_run = 0usize;
    for &c in chars {
        if c == '\n' {
            newlines_in_run += 1;
            if newlines_in_run == 2 {
                blank_lines += 1;
            }
        } else if !c.is_whitespace() {
            newlines_in_run = 0;
        }
    }
    let by_blank_lines = blank_lines * 50 >= lines;
    let mut starts = Vec::new();
    let mut newlines = 0usize;
    let mut seen_text = false;
    for (i, &c) in chars.iter().enumerate() {
        if c == '\n' {
            newlines += 1;
        } else if !c.is_whitespace() {
            let needed = if by_blank_lines { 2 } else { 1 };
            if !seen_text || newlines >= needed {
                starts.push(i);
            }
            seen_text = true;
            newlines = 0;
        }
    }
    starts
}

/// For each paragraph start of `starts` (in order): the end of the last character before
/// it that is not whitespace, or 0. The characters from `b` to a start `s` (with
/// `b <= s`) are all whitespace if and only if `b` is at or after this end. The result
/// has one entry for each start, not for each character, so that a long text costs no
/// extra memory for each character (`docs/security.md`).
fn text_ends_before(chars: &[char], starts: &[usize]) -> Vec<usize> {
    let mut ends = Vec::with_capacity(starts.len());
    let mut end = 0;
    for (i, &c) in chars.iter().enumerate() {
        // The starts are positions of `chars` in increasing order.
        if starts.get(ends.len()) == Some(&i) {
            ends.push(end);
        }
        if !c.is_whitespace() {
            end = i + 1;
        }
    }
    ends
}

/// Whether the text of a PalmDOC book is an HTML document: Mobipocket Creator wrote such
/// files, and Mobipocket Reader shows them as HTML. Such a book reads like a Mobipocket
/// book, with its bookmarks as the table of contents.
pub fn is_html(text: &str) -> bool {
    text.trim_start()
        .get(..5)
        .is_some_and(|s| s.eq_ignore_ascii_case("<html"))
}

pub fn bookmark_entries(section: &Section) -> Vec<crate::mobi6::NcxEntry> {
    bookmarks(section)
        .into_iter()
        .map(|b| crate::mobi6::NcxEntry {
            offset: b.offset,
            label: b.name,
            depth: 0,
            parent: None,
        })
        .collect()
}

pub fn convert(section: &Section, file: &[u8]) -> Result<Book, ConvertError> {
    let text = text(section)?;
    if is_html(&text) {
        return crate::mobi6::convert_with(section, file, bookmark_entries(section));
    }
    let chars: Vec<char> = text.chars().collect();
    let marks = bookmarks(section);
    let starts = paragraph_starts(&chars);
    let start_set: BTreeSet<usize> = starts.iter().copied().collect();

    // Where each bookmark anchor goes, and which paragraphs start a chapter. A bookmark
    // with only whitespace before the next paragraph start goes to that start. A
    // paragraph start is a character that is not whitespace, so the text from the
    // previous start to the bookmark is all whitespace only if the bookmark is at that
    // start, and then that start is also the next start. `text_ends` makes each test
    // take the same time however much whitespace is before the bookmark.
    let text_ends = text_ends_before(&chars, &starts);
    let mut anchors: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut chapter_starts: BTreeSet<usize> = BTreeSet::new();
    for mark in &marks {
        let b = mark.offset.min(chars.len());
        let next = starts.partition_point(|&s| s < b);
        let place = match starts.get(next) {
            Some(&s) if b >= text_ends[next] => {
                chapter_starts.insert(s);
                s
            }
            _ => b,
        };
        anchors.entry(place).or_default().push(mark.offset);
    }

    let mut out = String::with_capacity(text.len() + text.len() / 8);
    out.push_str("<p>");
    let mut buffer = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if start_set.contains(&i) && i != starts[0] {
            out.push_str("</p>\n");
            if chapter_starts.contains(&i) {
                out.push_str("<mbp:pagebreak/>");
            }
            out.push_str("<p>");
        }
        if let Some(offsets) = anchors.get(&i) {
            for o in offsets {
                out.push_str(&format!("<a id=\"{ANCHOR}{o}\"></a>"));
            }
        }
        buffer.clear();
        buffer.push(c);
        escape::write_text(&xml_text(&buffer), &mut out);
    }
    if let Some(offsets) = anchors.get(&chars.len()) {
        for o in offsets {
            out.push_str(&format!("<a id=\"{ANCHOR}{o}\"></a>"));
        }
    }
    out.push_str("</p>\n");

    // Not UI text: a text of the converted book file, not of the UI.
    let title = section.full_name().unwrap_or_else(|| "Untitled".to_owned());
    let metadata = Metadata {
        uid: uuid_for(file),
        dc: vec![Dc::new("title", title.clone())],
        ..Metadata::default()
    };
    let (nodes, head) = html::take_head(html::parse(&out));
    let text_dir = format!("{DIR}{TEXT}");
    let sheet = relative(&text_dir, &format!("{DIR}{CLEANER_SHEET}"));
    let mut parts = build_parts(nodes, &head, &title, None, &[sheet]);
    link_parts(&mut parts, &Default::default());
    let toc = marks
        .iter()
        .filter_map(|m| {
            Some(TocEntry {
                label: m.name.clone(),
                href: href_of(&parts, &format!("{ANCHOR}{}", m.offset))?,
                children: Vec::new(),
            })
        })
        .collect();
    Ok(Book {
        metadata,
        chapters: parts.chapters,
        resources: vec![cleaner_sheet()],
        toc,
        ..Book::default()
    })
}

#[cfg(test)]
#[path = "palmdoc_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "palmdoc_bookmark_repeats_tests.rs"]
mod palmdoc_bookmark_repeats_tests;
