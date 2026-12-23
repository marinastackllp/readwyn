//! Converts a PalmDOC (`TEXtREAd`) book: plain text in Windows-1252, and optional
//! bookmark records after the text records. A bookmark record is 20 bytes: a name of 16
//! bytes (NUL-padded) and the offset of the bookmark in the text.
//!
//! The text becomes paragraphs: separated by blank lines if the text has them and its
//! lines are hard-wrapped, else one paragraph for each line. A paragraph break replaces
//! whitespace only, so the canonical text stays. Each bookmark becomes a
//! table-of-contents entry, and a chapter starts at a bookmark that is at the start of a
//! paragraph.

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
    /// In characters of the text.
    pub offset: usize,
}

/// A crafted book can repeat one bookmark in each of 65,000 records, so a repeat is left out.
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

/// The widest column, in characters, to which a tool wraps plain text.
const WIDEST_WRAP: usize = 140;

/// A line of the text that is not blank.
struct TextLine {
    /// The first character that is not whitespace.
    start: usize,
    /// In characters, with the indent.
    length: usize,
    first_word: usize,
    after_blank_line: bool,
}

fn text_lines(chars: &[char]) -> Vec<TextLine> {
    let mut lines: Vec<TextLine> = Vec::new();
    let mut from = 0;
    let mut blank = false;
    for line in chars.split(|&c| c == '\n') {
        if let Some(indent) = line.iter().position(|c| !c.is_whitespace()) {
            let text = &line[indent..];
            let last = text.iter().rposition(|c| !c.is_whitespace());
            let word = text.iter().position(|c| c.is_whitespace());
            lines.push(TextLine {
                start: from + indent,
                length: indent + last.map_or(0, |i| i + 1),
                first_word: word.unwrap_or(text.len()),
                after_blank_line: blank && !lines.is_empty(),
            });
            blank = false;
        } else {
            blank = true;
        }
        from += line.len() + 1;
    }
    lines
}

/// The width of the column that nine of ten lines fit in. `None` if it is over
/// [`WIDEST_WRAP`]: then each line is a whole paragraph.
fn wrap_width(lines: &[TextLine]) -> Option<usize> {
    let mut lengths: Vec<usize> = lines.iter().map(|line| line.length).collect();
    let nine_of_ten = (lengths.len() * 9 / 10).min(lengths.len().checked_sub(1)?);
    let (_, &mut width, _) = lengths.select_nth_unstable(nine_of_ten);
    (width <= WIDEST_WRAP).then_some(width)
}

/// Whether the lines between two blank lines are one wrapped paragraph: the first word of
/// most lines had no room at the end of the line before it. Wrapped lines of a proportional
/// font differ in their count of characters: a line is full from four fifths of the column.
fn is_wrapped(lines: &[TextLine], width: usize) -> bool {
    let longest = lines.iter().map(|line| line.length).max().unwrap_or(0);
    let column = longest.min(width);
    let full = lines
        .windows(2)
        .filter(|pair| (pair[0].length + 1 + pair[1].first_word) * 5 > column * 4)
        .count();
    longest * 2 >= width && full * 2 >= lines.len()
}

/// The start of each paragraph: the first character that is not whitespace after a
/// blank line, or, if the text has few blank lines or the lines are not wrapped, after
/// each line break.
fn paragraph_starts(chars: &[char]) -> Vec<usize> {
    let lines = text_lines(chars);
    let line_breaks = chars.iter().filter(|&&c| c == '\n').count().max(1);
    let blank_lines = lines.iter().filter(|line| line.after_blank_line).count();
    let width = wrap_width(&lines).filter(|_| blank_lines * 50 >= line_breaks);
    let mut starts = Vec::new();
    for block in lines.chunk_by(|_, next| !next.after_blank_line) {
        let one_paragraph = width.is_some_and(|width| is_wrapped(block, width));
        let count = if one_paragraph { 1 } else { block.len() };
        starts.extend(block[..count].iter().map(|line| line.start));
    }
    starts
}

fn text_ends_before(chars: &[char], starts: &[usize]) -> Vec<usize> {
    let mut ends = Vec::with_capacity(starts.len());
    let mut end = 0;
    for (i, &c) in chars.iter().enumerate() {
        if starts.get(ends.len()) == Some(&i) {
            ends.push(end);
        }
        if !c.is_whitespace() {
            end = i + 1;
        }
    }
    ends
}

/// Mobipocket Creator wrote PalmDOC files that hold HTML, and Mobipocket Reader shows them as HTML.
pub fn is_html(text: &str) -> bool {
    text.trim_start()
        .get(..5)
        .is_some_and(|s| s.eq_ignore_ascii_case("<html"))
}

pub fn bookmark_entries(section: &Section) -> Vec<crate::mobi6::NcxEntry> {
    bookmarks(section)
        .into_iter()
        .map(|b| crate::mobi6::NcxEntry {
            offset: Some(b.offset),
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

    // A bookmark with only whitespace before the next paragraph goes to the start of that
    // paragraph.
    // `text_ends` makes each test take the same time however much whitespace there is.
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
