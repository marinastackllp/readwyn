//! The Notebook: the search in the highlights and notes of a library, and the export of
//! the highlights of a book (`docs/features.md` row 10).

use serde::{Deserialize, Serialize};

use ryn_parse::clean::clean_lines;

use crate::{Annotation, ApiError, ApiResult, BookDetail, BookId, Filter, PlacedHighlight};

/// The spine index of the chapter of the anchor of a highlight, if the book has that
/// chapter. The reader places the highlight in this chapter only. `chapters` holds the
/// chapter paths of the book in spine order.
pub fn anchor_chapter(chapters: &[String], annotation: &Annotation) -> Option<u32> {
    let anchor = annotation.anchor.as_ref()?;
    let index = chapters.iter().position(|c| *c == anchor.chapter)?;
    u32::try_from(index).ok()
}

/// Where a highlight opens the reader ("Show in book"), as a chapter and an offset. If
/// the book has the chapter of its anchor: the start of the highlight as the reader
/// places it, else the stored start of the anchor. Else its chapter and its progress in
/// the chapter. `chapters` and `lengths` are the chapter paths and lengths of the book in
/// spine order. `placed` holds the highlights of the chapter of the anchor as the reader
/// places them (`RenderChapter::highlights`, by the rules of `docs/storage.md`, "Highlight
/// anchors"). The stored offsets of an anchor apply only to the file that it was made in:
/// after a merge of duplicates or another book file, the reader finds the text elsewhere.
pub fn place_in_book(
    chapters: &[String],
    lengths: &[u32],
    annotation: &Annotation,
    placed: &[PlacedHighlight],
) -> Option<(u32, u32)> {
    if let Some(anchor) = &annotation.anchor
        && let Some(index) = anchor_chapter(chapters, annotation)
    {
        let start = placed
            .iter()
            .find(|h| h.id == annotation.id)
            .map_or(anchor.start, |h| h.start);
        return Some((index, start));
    }
    let index = annotation.chapter_index?;
    let length = *lengths.get(index as usize)?;
    let offset = (annotation.chapter_progress.clamp(0., 1.) * length as f32) as u32;
    Some((index, offset.min(length)))
}

impl Annotation {
    /// True if this copy of the book does not have the text of the highlight: it has no
    /// anchor, no page, and no context. It stays in the highlights list, under "Not found in
    /// this copy", and does not show in the book.
    pub fn is_unplaced(&self) -> bool {
        self.anchor.is_none() && self.page.is_none() && self.context.is_none()
    }

    /// True if "Show in book" has a place to go to: the highlight is in this copy, and it
    /// has an anchor or a chapter.
    pub fn shows_in_book(&self) -> bool {
        (self.anchor.is_some() || self.chapter_index.is_some()) && !self.is_unplaced()
    }
}

/// A note without text is no note.
pub fn clean_note(note: Option<String>) -> Option<String> {
    note.filter(|n| !n.trim().is_empty())
}

/// One annotation as plain text: the highlight in quotes and its page, then the note.
pub fn annotation_copy_text(annotation: &Annotation) -> String {
    let mut text = ryn_text::quoted(&annotation.text);
    if let Some(page) = &annotation.page {
        text.push_str(&format!(" ({})", page.label()));
    }
    if let Some(note) = &annotation.note {
        text.push_str("\n\n");
        text.push_str(note);
    }
    text
}

/// All annotations of a book as plain text: the book, then each chapter heading where
/// the chapter changes, then each annotation. The highlights that are not in this copy of
/// the book come last, under "Not found in this copy" ([`with_headings`]).
pub fn annotations_copy_text(
    title: &str,
    authors: &[String],
    annotations: &[Annotation],
) -> String {
    let mut text = title.to_owned();
    if !authors.is_empty() {
        text.push_str(" — ");
        text.push_str(&ryn_text::join_list(authors));
    }
    text.push('\n');
    for (heading, annotation) in with_headings(annotations) {
        if let Some(heading) = heading {
            text.push_str(&format!("\n## {heading}\n"));
        }
        text.push('\n');
        text.push_str(&annotation_copy_text(annotation));
        text.push('\n');
    }
    text
}

/// Each annotation of `annotations` with the heading that "Copy all" and "Export" write
/// before it, in the groups of the list of the app: the highlights of this copy of the
/// book in their order, with a chapter title where the chapter changes, then the
/// highlights that are not in this copy (`Annotation::is_unplaced`) under "Not found in
/// this copy". Such a highlight has no chapter, so it never stands under the heading of
/// the chapter before it.
fn with_headings(annotations: &[Annotation]) -> Vec<(Option<&str>, &Annotation)> {
    let mut out = Vec::with_capacity(annotations.len());
    let mut last: Option<&str> = None;
    for annotation in annotations.iter().filter(|a| !a.is_unplaced()) {
        let chapter = annotation.chapter_title.as_deref();
        let heading = if chapter.is_some() && chapter != last {
            last = chapter;
            chapter
        } else {
            None
        };
        out.push((heading, annotation));
    }
    let mut unplaced = annotations.iter().filter(|a| a.is_unplaced());
    if let Some(first) = unplaced.next() {
        out.push((Some(ryn_text::text!("book-not-in-copy")), first));
        out.extend(unplaced.map(|a| (None, a)));
    }
    out
}

/// True if `text` holds `query` by the matching rules of the find in the book
/// (`docs/reading/search.md`, "Matching rules"): anywhere, also inside a word, without regard to
/// case, with the final sigma as the medial sigma; accents, spaces, and punctuation match
/// as typed; an invisible character inside a word (a soft hyphen) is no character for a
/// match. An empty query matches nothing. The matcher is the one of the find in the book
/// (`ryn_search::find`).
pub fn matches_query(text: &str, query: &str) -> bool {
    let text: Vec<char> = text.chars().collect();
    !ryn_search::find(&[&text], &ryn_search::query_chars(query)).is_empty()
}

/// The most characters of a Notebook search query. A query is what the user types in the
/// search field, a few words; 1024 characters (about 170 words) is far above that, and
/// equals the most characters of match text in a find context (`ryn_reading::search`). With
/// it, a search compares at most 1024 characters at each place of each highlight and
/// note. `docs/security.md` gives the rule.
const MAX_QUERY_CHARS: usize = 1024;

/// Refuses a search text of a client over `MAX_QUERY_CHARS` characters: the Notebook
/// search, and the text filter of a book list or of a feed of the catalogue. A search
/// compares the text at each place of each title, author, and series, and of each
/// highlight and note, so its cost is the length of the texts times the length of the
/// query (`docs/security.md`).
pub fn check_query(query: &str) -> ApiResult<()> {
    if query.chars().nth(MAX_QUERY_CHARS).is_some() {
        return Err(ApiError::invalid(ryn_text::text!(
            "core-notebook-search-too-long",
            max = MAX_QUERY_CHARS
        )));
    }
    Ok(())
}

/// `check_query` of the text filter of `filter`.
pub fn check_filter(filter: &Filter) -> ApiResult<()> {
    filter.text.as_deref().map_or(Ok(()), check_query)
}

/// The highlights and notes of one book that match a Notebook search.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HighlightHits {
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
    /// The matching highlights and notes, in reading order, with their pages.
    pub annotations: Vec<Annotation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExportFormat {
    Markdown,
    PlainText,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 2] = [ExportFormat::Markdown, ExportFormat::PlainText];

    pub fn label(self) -> &'static str {
        match self {
            ExportFormat::Markdown => ryn_text::text!("notebook-format-markdown"),
            ExportFormat::PlainText => ryn_text::text!("notebook-format-plain-text"),
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            ExportFormat::Markdown => "md",
            ExportFormat::PlainText => "txt",
        }
    }
}

/// The highlights of a book as the text of a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightExport {
    /// A file name for the save dialog, for example "Middlemarch - Highlights.md".
    pub file_name: String,
    pub text: String,
}

/// Saves the text of an export at `path`, the file that the user chose in the save dialog.
/// The file is written in one step (`fs_temp::replace`): a stop of the app or a fault of the
/// disk leaves the old file or the new file, never a part of one. The temporary files that a
/// stopped save left in the folder go first. The error is the message for the user: the
/// message of a fault of the computer, else the words of the error.
pub fn save_export(path: &std::path::Path, text: &str) -> Result<(), String> {
    if let Some(folder) = path.parent() {
        crate::fs_temp::sweep(folder);
    }
    crate::fs_temp::replace_chosen(path, text.as_bytes()).map_err(|error| {
        match crate::fault::Fault::of_io(path, &error) {
            Some(fault) => fault.message(),
            None => {
                log::warn!("an export of the notebook: {}: {error}", path.display());
                ryn_text::text!("notebook-could-not-save").to_owned()
            }
        }
    })
}

/// The highlights and notes of `detail` in `format`: the title and the authors, then each
/// chapter title where the chapter changes, then each highlight with its page and its
/// note, in reading order. The highlights that are not in this copy of the book come
/// last, under "Not found in this copy" ([`with_headings`]).
///
/// A highlight and a note come from a book or a device, so the export frames each of
/// their lines in both formats: no line of them starts a line of the export that a reader
/// of the format takes as structure: a heading, a list, a code fence, the separator of a
/// clippings record, a front-matter block, or raw HTML.
///
/// - In Markdown, each line of a highlight is a line of a quote (`> `, or `>` alone for a
///   line that is empty), and the note is a list item: `- ` before its first line, and
///   two spaces before each other line that is not empty. Each of these lines loses the
///   white space at its ends and is escaped (`markdown_line`).
/// - In plain text, each line that is not empty of a highlight after its first line, and
///   each line that is not empty of a note, starts with four spaces (`PLAIN_FRAME`):
///   Markdown reads a line that starts so as text or code. An empty line starts no
///   structure, so it needs no frame.
/// - Each highlight and each note also gets `clean_lines`, so a carriage return, U+2028,
///   or U+2029 cannot start a line that the frame misses.
pub fn export_highlights(detail: &BookDetail, format: ExportFormat) -> HighlightExport {
    let title = &detail.row.title;
    let authors = ryn_text::join_list(&detail.row.authors);
    let mut text = String::new();
    match format {
        ExportFormat::Markdown => {
            text.push_str(&format!("# {}\n", markdown_line(title)));
            if !authors.is_empty() {
                text.push_str(&format!("\n{}\n", markdown_line(&authors)));
            }
        }
        ExportFormat::PlainText => {
            text.push_str(&format!("{}\n", title.trim()));
            if !authors.is_empty() {
                text.push_str(&format!("\n{authors}\n"));
            }
        }
    }
    for (heading, annotation) in with_headings(&detail.annotations) {
        if let Some(heading) = heading {
            match format {
                ExportFormat::Markdown => {
                    text.push_str(&format!("\n## {}\n", markdown_line(heading)));
                }
                ExportFormat::PlainText => text.push_str(&format!("\n{heading}\n")),
            }
        }
        let page = annotation.page.as_ref().map(|p| p.label());
        let quote = clean_lines(annotation.text.trim());
        text.push('\n');
        match format {
            ExportFormat::Markdown => {
                for line in quote.split('\n') {
                    let line = markdown_line(line);
                    if line.is_empty() {
                        text.push_str(">\n");
                    } else {
                        text.push_str(&format!("> {line}\n"));
                    }
                }
                if let Some(page) = page {
                    text.push_str(&format!(">\n> — {page}\n"));
                }
            }
            ExportFormat::PlainText => {
                text.push('“');
                for (index, line) in quote.split('\n').enumerate() {
                    if index > 0 {
                        text.push('\n');
                        if !line.is_empty() {
                            text.push_str(PLAIN_FRAME);
                        }
                    }
                    text.push_str(line);
                }
                text.push('”');
                if let Some(page) = page {
                    text.push_str(&format!(" ({page})"));
                }
                text.push('\n');
            }
        }
        if let Some(note) = annotation.note.as_deref().filter(|n| !n.trim().is_empty()) {
            let note = clean_lines(note.trim());
            text.push('\n');
            for (index, line) in note.split('\n').enumerate() {
                let line = match format {
                    ExportFormat::Markdown => markdown_line(line),
                    ExportFormat::PlainText => line.trim_end().to_owned(),
                };
                let frame = match format {
                    ExportFormat::Markdown if index == 0 => "- ",
                    ExportFormat::Markdown => "  ",
                    ExportFormat::PlainText => PLAIN_FRAME,
                };
                if !line.is_empty() {
                    text.push_str(frame);
                    text.push_str(&line);
                }
                text.push('\n');
            }
        }
    }
    HighlightExport {
        file_name: ryn_text::text!(
            "notebook-export-file",
            title = file_safe(title),
            extension = format.extension()
        ),
        text,
    }
}

/// The start of each framed line of a plain-text export: four spaces. No reader of plain
/// text takes a line that starts so as a heading, a list, a fence, the separator of a
/// clippings record, front matter, or HTML: Markdown reads four spaces as text or code.
const PLAIN_FRAME: &str = "    ";

/// One line of a book or a device as Markdown that shows its characters and makes no
/// structure ([`export_highlights`]). The white
/// space at its ends goes. Each character that starts inline markup (`\`, `` ` ``, `*`,
/// `_`, `[`, `]`, `<`, `>`, `#`, `!`, `|`, `~`, `&`) gets a backslash. So does a `-`, `+`,
/// or `=` at the start, and the `.` or `)` after the number at the start of a list item.
fn markdown_line(line: &str) -> String {
    let line = line.trim();
    let mut out = String::with_capacity(line.len() + 8);
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    for (index, c) in line.chars().enumerate() {
        let markup = matches!(
            c,
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '!' | '|' | '~' | '&'
        );
        let starts_block = index == 0 && matches!(c, '-' | '+' | '=');
        let ends_number = index == digits && digits > 0 && matches!(c, '.' | ')');
        if markup || starts_block || ends_number {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// A title without the characters that a file name cannot hold on macOS (`/` and `:`).
fn file_safe(title: &str) -> String {
    let name: String = title
        .trim()
        .chars()
        .map(|c| {
            if matches!(c, '/' | ':') || c.is_control() {
                '-'
            } else {
                c
            }
        })
        .collect();
    if name.is_empty() {
        ryn_text::text!("notebook-untitled").to_owned()
    } else {
        name
    }
}

/// The counts of the Notebook: the highlights and notes of one library, and My Words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NotebookCounts {
    /// The highlights of the library. A highlight with a note counts too.
    pub highlights: u32,
    /// The highlights of the library that have a note.
    pub notes: u32,
    /// The books of the library that have at least one highlight.
    pub books: u32,
    /// The terms of My Words. My Words belongs to the app, not to one library.
    pub words: u32,
}

#[cfg(test)]
#[path = "notebook_tests.rs"]
mod tests;
