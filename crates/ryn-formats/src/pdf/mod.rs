//! Reads PDF files: the Info dictionary, the text of the page content streams, and (for
//! the conversion to EPUB 3) the layout of each page: positioned text, images, rules,
//! links, and the outline.
//!
//! Limits: encrypted PDFs are unsupported. XMP metadata is not read. Text extraction
//! needs a ToUnicode CMap for composite (Type0) fonts. Covers are not extracted.

pub(crate) mod ccitt;
pub(crate) mod cmap;
mod content;
pub(crate) mod document;
pub(crate) mod encoding;
pub(crate) mod font;
mod image;
mod nav;
pub(crate) mod object;
mod text;
pub(crate) mod truetype;

use std::collections::HashSet;
use std::path::Path;

pub use content::{ImageSource, PageContent, PlacedImage, Rule, TextSpan, WORD_GAP};
use document::Document;
use encoding::decode_text_string;
pub use font::FontFace;
pub use image::PdfImage;
pub use nav::{Destination, LinkTarget, OutlineItem, PageLink};
use ryn_parse::names::{
    ends_with_initials, first_last, is_last_name_of, is_name_ending, is_name_suffix,
};

use crate::epub::MAX_METADATA_LIST;
use crate::{EmbeddedMetadata, FormatError};

/// The bytes at the start of a file in which a PDF has its header `%PDF-`: 1,024. A PDF
/// may have some bytes before its header.
pub const HEADER_WINDOW: usize = 1024;

/// True if `head`, the start of a file, has the PDF header `%PDF-` in its first
/// [`HEADER_WINDOW`] bytes. The reader of PDF files reads no file without it.
pub fn has_header(head: &[u8]) -> bool {
    head[..head.len().min(HEADER_WINDOW)]
        .windows(5)
        .any(|w| w == b"%PDF-")
}

/// True if `head`, the start of a file of `len` bytes, is a PDF whose bytes 60 to 67
/// only look like the type of a Palm book: the file has the PDF header and a Palm book
/// type at offset 60, but no Palm record list that fits the file
/// ([`crate::palm::has_record_list`]). A comment after the PDF header can put `BOOKMOBI`
/// there. A Palm book whose name holds `%PDF-` has its record list and stays a Palm
/// book. A ZIP file is neither.
pub fn has_false_palm_type(head: &[u8], len: u64) -> bool {
    crate::palm::is_book(head)
        && !head.starts_with(b"PK\x03\x04")
        && has_header(head)
        && !crate::palm::has_record_list(head, len)
}

/// Reads the start of the file at `path`, and tells if it has the PDF header
/// ([`has_header`]).
pub fn file_has_header(path: &Path) -> std::io::Result<bool> {
    use std::io::Read;
    let mut head = Vec::with_capacity(HEADER_WINDOW);
    crate::open_no_wait(path)?
        .take(HEADER_WINDOW as u64)
        .read_to_end(&mut head)?;
    Ok(has_header(&head))
}

pub fn read_metadata(path: &Path) -> Result<EmbeddedMetadata, FormatError> {
    read_metadata_bytes(&std::fs::read(path)?)
}

/// True if the document at `path` has an `Encrypt` entry: the app does not read it.
pub(crate) fn is_encrypted(path: &Path) -> Result<bool, FormatError> {
    let mut data = Vec::new();
    std::io::Read::read_to_end(&mut crate::open_no_wait(path)?, &mut data)?;
    match Document::load(&data) {
        Ok(_) => Ok(false),
        Err(e) if document::is_encrypted_error(&e) => Ok(true),
        Err(e) => Err(e),
    }
}

pub fn read_metadata_bytes(data: &[u8]) -> Result<EmbeddedMetadata, FormatError> {
    metadata_of(&Document::load(data)?)
}

fn metadata_of(doc: &Document) -> Result<EmbeddedMetadata, FormatError> {
    let info = doc.info();
    let catalog = doc.catalog();
    if info.is_none() && catalog.is_none() {
        return Err(FormatError::Malformed(
            // Not UI text: an error of the reader of the file format, for developers.
            "no document catalog or Info dictionary".into(),
        ));
    }
    let text = |dict: Option<&object::Dict>, key: &[u8]| -> Option<String> {
        let bytes = doc.get(dict?, key)?.as_bytes()?;
        let text = decode_text_string(bytes).trim().to_owned();
        (!text.is_empty()).then_some(text)
    };
    let mut meta = EmbeddedMetadata {
        title: text(info, b"Title").and_then(title_without_tex),
        authors: text(info, b"Author")
            .map(|a| split_authors(&a))
            .unwrap_or_default(),
        description: text(info, b"Subject"),
        // No publication date: the CreationDate of the Info dictionary is the date that a
        // tool made the file, and the Published row would show it as the date of the book.
        ..EmbeddedMetadata::default()
    };
    if let Some(keywords) = text(info, b"Keywords") {
        // A set finds a repeated keyword in constant time: a field of many keywords
        // must not take time quadratic in their number.
        let mut seen = HashSet::new();
        // At most `MAX_METADATA_LIST` keywords, as for an EPUB: the library, the event
        // log, and the converted book repeat each one.
        for keyword in keywords.split([',', ';']).map(str::trim) {
            if meta.subjects.len() >= MAX_METADATA_LIST {
                break;
            }
            if !keyword.is_empty() && seen.insert(keyword) {
                meta.subjects.push(keyword.to_owned());
            }
        }
    }
    meta.languages.extend(text(catalog, b"Lang"));
    Ok(meta)
}

/// The title of an Info dictionary without the TeX code that some tools leave in it:
/// "Plays: 1856 {protect edef U00{U00 }let enc@update" gives "Plays: 1856". The code
/// starts at a TeX control word (a backslash and a letter), or at a brace if the title
/// also has a TeX name with "@" inside it (a PDF string drops an unknown backslash).
/// `None` if no title is left.
fn title_without_tex(title: String) -> Option<String> {
    let control = title
        .char_indices()
        .zip(title.chars().skip(1))
        .find(|((_, c), next)| *c == '\\' && next.is_ascii_alphabetic())
        .map(|((at, _), _)| at);
    let inner_at = |word: &str| {
        let word = word.trim_matches(|c: char| !c.is_alphanumeric());
        word.find('@')
            .is_some_and(|at| at > 0 && at + 1 < word.len())
    };
    let brace = if title.split_whitespace().any(inner_at) {
        title.find(['{', '}'])
    } else {
        None
    };
    let cut = match (control, brace) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) | (None, Some(a)) => a,
        (None, None) => return Some(title),
    };
    let kept = title[..cut]
        .trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ':' | ';' | ',' | '-'))
        .to_owned();
    (!kept.is_empty()).then_some(kept)
}

pub fn extract_text(path: &Path) -> Result<String, FormatError> {
    let data = std::fs::read(path)?;
    let doc = Document::load(&data)?;
    let pages = doc.pages();
    if pages.is_empty() && doc.catalog().is_none() {
        return Err(FormatError::Malformed(
            // Not UI text: an error of the reader of the file format, for developers.
            "no document catalog or pages".into(),
        ));
    }
    let mut out = String::new();
    // The fonts and the content budget of the document, over all its pages.
    let mut fonts = text::DocumentFonts::default();
    for page in pages {
        // After the text limit or the content budget of the document, the later pages
        // give no text.
        if out.len() >= MAX_DOCUMENT_TEXT || fonts.content_spent() {
            break;
        }
        // A stream with an unsupported filter is skipped.
        let content = content::joined_contents(&doc, page.dict);
        fonts.run_content(content.len());
        out.push_str(&text::page_text_in(
            &doc,
            &content,
            page.resources,
            &mut fonts,
        ));
        out.push('\n');
    }
    Ok(normalize_lines(&out))
}

/// The bytes of text that [`extract_text`] takes from one document: the pages after it
/// give no text. The text of a real book is some megabytes; a file whose pages share one
/// content stream must not multiply it without a limit.
const MAX_DOCUMENT_TEXT: usize = 256 * 1024 * 1024;

/// A PDF opened for layout: the content of its pages, its images, its outline, and its
/// links.
pub struct PdfDocument {
    doc: Document,
    fonts: content::FontCache,
}

#[derive(Debug, Clone, Default)]
pub struct PdfPage {
    pub content: PageContent,
    pub links: Vec<PageLink>,
}

impl PdfDocument {
    pub fn load(data: &[u8]) -> Result<PdfDocument, FormatError> {
        let doc = Document::load(data)?;
        if doc.catalog().is_none() && doc.pages().is_empty() {
            return Err(FormatError::Malformed(
                // Not UI text: an error of the reader of the file format, for developers.
                "no document catalog or pages".into(),
            ));
        }
        Ok(PdfDocument {
            doc,
            fonts: content::FontCache::default(),
        })
    }

    pub fn page_count(&self) -> usize {
        self.doc.pages().len()
    }

    pub fn pages(&self, threads: usize) -> Vec<PdfPage> {
        let pages = self.doc.pages();
        let navigator = nav::Navigator::new(&self.doc, &pages);
        let read = |index: usize| PdfPage {
            content: content::page_content(&self.doc, &self.fonts, &pages[index]),
            links: navigator.links(&pages[index]),
        };
        let threads = threads.clamp(1, 64).min(pages.len().max(1));
        if threads == 1 {
            return (0..pages.len()).map(read).collect();
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let results = parking_lot::Mutex::new(Vec::with_capacity(pages.len()));
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| {
                    loop {
                        let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if index >= pages.len() {
                            break;
                        }
                        let page = read(index);
                        results.lock().push((index, page));
                    }
                });
            }
        });
        let mut results = results.into_inner();
        results.sort_by_key(|(index, _)| *index);
        results.into_iter().map(|(_, page)| page).collect()
    }

    /// The metadata of the document under the clean text rule
    /// ([`EmbeddedMetadata::cleaned`]), as [`crate::read_metadata`] gives it: a `/Lang`
    /// that is no language code is left out, so no converted file repeats it.
    pub fn metadata(&self) -> Result<EmbeddedMetadata, FormatError> {
        metadata_of(&self.doc).map(EmbeddedMetadata::cleaned)
    }

    pub fn outline(&self) -> Vec<OutlineItem> {
        let pages = self.doc.pages();
        nav::Navigator::new(&self.doc, &pages).outline()
    }

    pub fn image(&self, page: &PdfPage, source: &ImageSource) -> Result<PdfImage, FormatError> {
        self.image_counted(page, source, &mut 0)
    }

    /// Decodes as [`PdfDocument::image`] does, and adds the bytes that the filters of the
    /// image gave to `spent`, also on an error.
    pub fn image_counted(
        &self,
        page: &PdfPage,
        source: &ImageSource,
        spent: &mut u64,
    ) -> Result<PdfImage, FormatError> {
        match source {
            ImageSource::XObject(id) => match self.doc.object(*id) {
                object::Object::Stream(stream) => self.doc.image(stream, spent),
                // Not UI text: an error of the reader of the file format, for developers.
                _ => Err(FormatError::Malformed("an image is not a stream".into())),
            },
            ImageSource::Inline(index) => {
                let (dict, data) = page
                    .content
                    .inline_images
                    .get(*index)
                    // Not UI text: an error of the reader of the file format, for developers.
                    .ok_or_else(|| FormatError::Malformed("no such inline image".into()))?;
                self.doc.inline_image(dict, data, spent)
            }
        }
    }

    /// The pixels that [`PdfDocument::image`] makes at most for this image, from its
    /// declared size, with a soft mask of the same size: 0 for an image without a size.
    /// The decode takes some bytes for each of these pixels, so a caller that decodes
    /// images at one time bounds their memory with this count.
    pub fn image_pixels(&self, page: &PdfPage, source: &ImageSource) -> u64 {
        match source {
            ImageSource::XObject(id) => match self.doc.object(*id) {
                object::Object::Stream(stream) => self.doc.declared_pixels(&stream.dict),
                _ => 0,
            },
            ImageSource::Inline(index) => page
                .content
                .inline_images
                .get(*index)
                .map_or(0, |(dict, _)| self.doc.declared_pixels(dict)),
        }
    }

    /// The image filter of an image XObject, for example `DCTDecode`, if it has one.
    pub fn image_filter(&self, id: u32) -> Option<String> {
        let object::Object::Stream(stream) = self.doc.object(id) else {
            return None;
        };
        let decoded = self.doc.decode_stream_parts(stream).ok()?;
        decoded
            .image_filter
            .map(|(name, _)| String::from_utf8_lossy(&name).into_owned())
    }

    /// The `/Producer` of the Info dictionary.
    pub fn producer(&self) -> Option<String> {
        let info = self.doc.info()?;
        let bytes = self.doc.get(info, b"Producer")?.as_bytes()?;
        Some(decode_text_string(bytes).trim().to_owned())
    }
}

/// The most bytes of a name that takes a further ending: each ending reads the name again,
/// so without a limit a hostile field of many endings takes quadratic time.
const MAX_JOINED_NAME: usize = 256;

/// Splits an author field on `;`, then each part on `,`, `&`, and the word `and`. A last
/// part that holds only the dates of a life goes ("Austen, Jane, 1775-1817"). A part in the
/// form "Last, First" is one author, "First Last" ([`last_first`]), and the end of a name
/// after a comma stays with it ("Jane Doe, MBA"). The time is linear in the length
/// of the field, and the result keeps at most `MAX_METADATA_LIST` names, as
/// for an EPUB.
fn split_authors(field: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let has_semicolon = field.contains(';');
    for part in field.split(';').map(without_dates) {
        match last_first(part, has_semicolon) {
            Some(name) => names.push(name),
            None => split_names(part, &mut names),
        }
    }
    let mut seen = HashSet::new();
    names
        .into_iter()
        .filter(|name| !name.is_empty() && seen.insert(name.clone()))
        .take(MAX_METADATA_LIST)
        .collect()
}

/// Adds each name of a list to `names`: "A, B & C and D".
fn split_names(list: &str, names: &mut Vec<String>) {
    for group in list.split('&') {
        for (index, part) in group.split(',').enumerate() {
            // ASCII lowercase keeps the byte offsets, so an offset in `lower` is an offset
            // in `part` at a character boundary. Each part is lowercased once.
            let lower = part.to_ascii_lowercase();
            let mut after_comma = index > 0;
            let mut start = 0;
            loop {
                let and = lower[start..].find(" and ").map(|i| start + i);
                let piece = part[start..and.unwrap_or(part.len())].trim();
                match names.last_mut() {
                    Some(name)
                        if after_comma
                            && !name.is_empty()
                            && name.len() <= MAX_JOINED_NAME
                            && is_name_ending(name, piece) =>
                    {
                        name.push_str(", ");
                        name.push_str(piece);
                    }
                    _ => names.push(piece.to_owned()),
                }
                let Some(and) = and else { break };
                after_comma = false;
                start = and + " and ".len();
            }
        }
    }
}

/// The field without its last comma part if that part holds only the dates of a life:
/// digits with `-`, `–`, `?`, `.`, and spaces ("1775-1817", "1775-").
fn without_dates(field: &str) -> &str {
    match field.rsplit_once(',') {
        Some((head, last)) if is_dates(last) && !head.trim().is_empty() => head,
        _ => field,
    }
}

fn is_dates(part: &str) -> bool {
    let part = part.trim();
    part.chars().any(|c| c.is_ascii_digit())
        && part
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '-' | '–' | '?' | '.' | ' '))
}

/// "First Last" of a field in the form "Last, First", as library catalogues and many
/// PDF tools write one author: no `&` or word `and`, and a text before the first comma that
/// is only a last name ([`is_last_name_of`]). If a semicolon separates the authors
/// (`has_semicolon`), the comma belongs to the name, so the rule of an EPUB counts too
/// ([`first_last`]): "García Márquez, Gabriel". The end of the name stays at the end:
/// "Vonnegut, Kurt, Jr." and "Vonnegut, Kurt Jr." are "Kurt Vonnegut, Jr.".
fn last_first(field: &str, has_semicolon: bool) -> Option<String> {
    let (last, rest) = field.split_once(',')?;
    let (first, endings) = match rest.split_once(',') {
        Some((first, endings)) => (first, Some(endings.trim())),
        None => (rest, None),
    };
    let (last, first) = (last.trim(), first.trim());
    let only_endings = endings.is_none_or(|e| is_name_ending(last, &e.replace(',', " ")));
    let one_name = is_last_name_of(last, first)
        || (has_semicolon && first_last(&format!("{last}, {first}")).is_some());
    if !only_endings
        || is_name_ending(last, first)
        || !one_name
        || ends_with_initials(last)
        || field.contains('&')
        || field.to_ascii_lowercase().contains(" and ")
    {
        return None;
    }
    let words: Vec<&str> = first.split_whitespace().collect();
    let first_names = words.iter().rposition(|word| !is_name_suffix(word))? + 1;
    let (first_names, suffixes) = words.split_at(first_names);
    let mut name = format!("{} {last}", first_names.join(" "));
    for ending in [suffixes.join(" ").as_str(), endings.unwrap_or_default()] {
        if !ending.is_empty() {
            name.push_str(", ");
            name.push_str(ending);
        }
    }
    Some(name)
}

/// Collapses runs of whitespace inside each line into one space, trims the lines, and
/// removes empty lines.
fn normalize_lines(text: &str) -> String {
    text.lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "mod_font_bad_input_tests.rs"]
mod font_bad_input_tests;

#[cfg(test)]
#[path = "mod_metadata_list_limits_tests.rs"]
mod metadata_list_limits_tests;
