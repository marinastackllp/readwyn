use serde::{Deserialize, Serialize};

use ryn_parse::clean::clean_lines;

use crate::{Annotation, ApiError, ApiResult, BookDetail, BookId, Filter, PlacedHighlight};

pub fn anchor_chapter(chapters: &[String], annotation: &Annotation) -> Option<u32> {
    let anchor = annotation.anchor.as_ref()?;
    let index = chapters.iter().position(|c| *c == anchor.chapter)?;
    u32::try_from(index).ok()
}

/// The stored offsets of an anchor apply only to the file that it was made in, so the place that
/// the reader found (`placed`) wins.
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
    pub fn is_unplaced(&self) -> bool {
        self.anchor.is_none() && self.page.is_none() && self.context.is_none()
    }

    pub fn has_no_known_chapter(&self) -> bool {
        self.chapter_title.is_none() && self.chapter_index.is_none() && !self.is_unplaced()
    }

    pub fn shows_in_book(&self) -> bool {
        (self.anchor.is_some() || self.chapter_index.is_some()) && !self.is_unplaced()
    }
}

pub fn clean_note(note: Option<String>) -> Option<String> {
    note.filter(|n| !n.trim().is_empty())
}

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

fn with_headings(annotations: &[Annotation]) -> Vec<(Option<&str>, &Annotation)> {
    let mut out = Vec::with_capacity(annotations.len());
    let mut last: Option<&str> = None;
    let in_a_chapter = |a: &&Annotation| !a.is_unplaced() && !a.has_no_known_chapter();
    for annotation in annotations.iter().filter(in_a_chapter) {
        let chapter = annotation.chapter_title.as_deref();
        let heading = if chapter.is_some() && chapter != last {
            last = chapter;
            chapter
        } else {
            None
        };
        out.push((heading, annotation));
    }
    let mut push_group = |heading, in_group: fn(&Annotation) -> bool| {
        let group = annotations.iter().filter(|a| in_group(a)).enumerate();
        out.extend(group.map(|(at, a)| ((at == 0).then_some(heading), a)));
    };
    push_group(
        ryn_text::text!("book-no-chapter"),
        Annotation::has_no_known_chapter,
    );
    push_group(ryn_text::text!("book-not-in-copy"), Annotation::is_unplaced);
    out
}

pub fn matches_query(text: &str, query: &str) -> bool {
    let text: Vec<char> = text.chars().collect();
    !ryn_search::find(&[&text], &ryn_search::query_chars(query)).is_empty()
}

/// The cost of a search is the length of the texts times the length of the query. 1024 characters
/// are about 170 words.
const MAX_QUERY_CHARS: usize = 1024;

pub fn check_query(query: &str) -> ApiResult<()> {
    if query.chars().nth(MAX_QUERY_CHARS).is_some() {
        return Err(ApiError::invalid(ryn_text::text!(
            "core-notebook-search-too-long",
            max = MAX_QUERY_CHARS
        )));
    }
    Ok(())
}

pub fn check_filter(filter: &Filter) -> ApiResult<()> {
    filter.text.as_deref().map_or(Ok(()), check_query)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HighlightHits {
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightExport {
    pub file_name: String,
    pub text: String,
}

pub fn save_export(path: &std::path::Path, text: &str) -> Result<(), String> {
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

/// The text of a highlight or a note comes from a book or a device, so each of its lines is framed
/// or escaped: no line may start a heading, a list, a code fence, the separator of a clippings
/// record, a front-matter block, or raw HTML.
/// `clean_lines` takes out a carriage return, U+2028, and U+2029, which start a line that the frame
/// misses.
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
    let mut file_title = crate::file_name::of_title(title, '-');
    if file_title.is_empty() {
        file_title = ryn_text::text!("notebook-untitled").to_owned();
    }
    HighlightExport {
        file_name: ryn_text::text!(
            "notebook-export-file",
            title = file_title,
            extension = format.extension()
        ),
        text,
    }
}

/// Markdown reads a line that starts with four spaces as text or code, never as structure.
const PLAIN_FRAME: &str = "    ";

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NotebookCounts {
    pub highlights: u32,
    pub notes: u32,
    pub books: u32,
    pub words: u32,
}

#[cfg(test)]
#[path = "notebook_tests.rs"]
mod tests;
