//! Reads book files: format detection, embedded metadata, covers, text extraction, and word count.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use ryn_api::{Format, SeriesRef};

mod accessibility;
mod anchor;
pub mod audio;
mod booktext;
pub mod comic;
mod epub;
pub mod epub_check;
mod first_entries;
pub mod font;
mod html;
mod huff;
pub mod image_end;
mod markup;
mod meta;
mod mobi;
pub mod overlay;
mod package;
pub mod palm;
pub mod pdf;
mod point;
mod protection;
pub mod raster;
pub mod refs;
pub mod safe_markup;
pub mod svg;
mod words;

#[cfg(test)]
mod test_zip;

pub use accessibility::read_accessibility;
pub use anchor::{
    ANCHOR_CONTEXT, Placement, carry_bookmarks, carry_by_chapter_number, make_anchor, place,
    place_in_group,
};
pub use booktext::{
    BookText, CANONICAL_RULES, ChapterText, Link, MAX_CONTEXT, NoteText, WalkEvent, carry_range,
    footnote_aside, hidden_by_markup, unless_damaged, walk,
};
pub use epub::{
    Book as Epub, MAX_HREF_SIZE, MAX_METADATA_LIST, ReadBudget, WorkDetails, archive_path,
    clean_archive_path, full_language, is_html_document, names_cover_path, package_file,
    package_head as epub_package_head, resolve_href, rootfile_path, twin_path,
};
pub use first_entries::{FirstEntries, is_link_entry, open_zip};
pub use huff::Huff;
pub use markup::{Token, Tokenizer, local_name};
pub use meta::{
    MAX_DECODED_IMAGE_BYTES, checked_image_extension, checked_isbn, classify_identifier,
    decode_cp1252, decode_text_file, decoded_image_bytes, encode_text_file, image_extension,
    image_too_large, is_binary_document, is_language_code, is_valid_isbn, normalize_date,
    normalize_isbn, publication_date,
};
pub use mobi::{extract_markup as mobi_markup, palmdoc_decompress, trailing_entries_size};
pub use overlay::{Clip, PlacedClip, parse_smil, place_clips, read_media_overlays};
pub use package::{PackageDetails, series_number_text, set_package_details};
pub use palm::split_unique;
pub use point::{
    point_for, points_for, position_for_point, positions_for_points, split_container_path,
};
pub use protection::{Protection, is_protected, protection};
pub use words::{WORDS_PER_PAGE, count_words, estimate_pages};

/// The largest cover of `corpus/` has 6 megapixels; a cover for print is rarely above 30.
pub const MAX_COVER_PIXELS: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmbeddedMetadata {
    pub title: Option<String>,
    pub authors: Vec<String>,
    pub languages: Vec<String>,
    pub identifiers: BTreeMap<String, String>,
    pub description: Option<String>,
    pub publisher: Option<String>,
    /// As `YYYY-MM-DD`.
    pub pubdate: Option<String>,
    pub series: Option<SeriesRef>,
    pub subjects: Vec<String>,
    pub cover: Option<Cover>,
}

impl EmbeddedMetadata {
    /// The description is text of the book, so it keeps its lines and its controls.
    pub fn cleaned(self) -> EmbeddedMetadata {
        use ryn_parse::clean::clean_value;
        let list = |values: Vec<String>| -> Vec<String> {
            values.into_iter().filter_map(|v| clean_value(&v)).collect()
        };
        EmbeddedMetadata {
            title: self.title.as_deref().and_then(clean_value),
            authors: ryn_parse::names::shown_authors(list(self.authors)),
            languages: list(self.languages)
                .into_iter()
                .filter(|language| meta::is_language_code(language))
                .filter(|language| !ryn_api::language_code::is_unknown(language))
                .collect(),
            identifiers: self
                .identifiers
                .into_iter()
                .filter_map(|(scheme, value)| Some((scheme, clean_value(&value)?)))
                .collect(),
            publisher: self.publisher.as_deref().and_then(clean_value),
            series: self.series.and_then(|series| {
                Some(SeriesRef {
                    name: clean_value(&series.name)?,
                    index: series_index(series.index),
                })
            }),
            subjects: list(self.subjects),
            ..self
        }
    }
}

/// The longest series have some thousand volumes. `1e308` shows hundreds of digits, and can give
/// infinity in a sum.
pub const MAX_SERIES_INDEX: f64 = 100_000.0;

pub fn series_index(index: f64) -> f64 {
    if (0.0..=MAX_SERIES_INDEX).contains(&index) {
        index
    } else {
        1.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cover {
    pub bytes: Vec<u8>,
    pub extension: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpineImage {
    pub bytes: Vec<u8>,
    pub extension: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum FormatError {
    /// An error of the system, also inside a ZIP or a comic archive. A fault of the disk is not a
    /// damaged book.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("malformed file: {0}")]
    Malformed(String),
    #[error("unsupported: {0}")]
    Unsupported(String),
    #[error("the archive has no page images")]
    NoPages,
}

impl FormatError {
    /// For a file of a book of the library: the text tells the user to add the book again.
    pub fn into_error(self, path: &Path) -> ryn_api::ApiError {
        self.into_error_with(path, ryn_text::text!("formats-book-does-not-read"))
    }

    /// For a file that no add replaces: an opened file, or an offline copy.
    pub fn into_error_of_copy(self, path: &Path) -> ryn_api::ApiError {
        self.into_error_with(path, ryn_text::text!("formats-file-does-not-read"))
    }

    fn into_error_with(self, path: &Path, text: &str) -> ryn_api::ApiError {
        match self {
            FormatError::Io(error) => ryn_api::fault::io_error(path, &error),
            error => {
                log::warn!("a book file does not read: {}: {error}", path.display());
                ryn_api::ApiError::invalid(text)
            }
        }
    }
}

pub fn open_no_wait(path: &Path) -> std::io::Result<std::fs::File> {
    ryn_api::fs_open::read_no_wait(path)
}

pub fn detect_format(path: &Path) -> Option<Format> {
    detect_format_checked(path).unwrap_or_else(|_| format_from_extension(path))
}

pub fn detect_format_checked(path: &Path) -> std::io::Result<Option<Format>> {
    // Windows refuses to open a folder.
    if path.is_dir() {
        return Ok(None);
    }
    let file = open_no_wait(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Ok(None);
    }
    let head = head_of(&file, 1024)?;
    if pdf::has_false_palm_type(&head, metadata.len()) {
        return Ok(Some(Format::Pdf));
    }
    if let Some(format) = format_from_magic(&head) {
        if format == Format::Epub && zip_format(&file)? == Some(Format::Cbz) {
            return Ok(Some(Format::Cbz));
        }
        return Ok(Some(format));
    }
    if head.starts_with(b"PK\x03\x04")
        && let Some(format) =
            zip_format(&file)?.or_else(|| has_extension(path, "cbz").then_some(Format::Cbz))
    {
        return Ok(Some(format));
    }
    let palm_without_book = head.len() >= palm::HEADER_LENGTH && !palm::is_book(&head);
    Ok(format_from_extension(path).filter(|format| *format != Format::Mobi || !palm_without_book))
}

fn format_from_extension(path: &Path) -> Option<Format> {
    path.extension()
        .and_then(|e| e.to_str())
        .and_then(Format::from_extension)
}

pub fn has_book_signature(path: &Path) -> std::io::Result<bool> {
    let head = head_of(&open_no_wait(path)?, 1024)?;
    Ok(head.starts_with(b"PK\x03\x04") || format_from_magic(&head).is_some())
}

fn zip_format(file: &std::fs::File) -> std::io::Result<Option<Format>> {
    let archive = match zip::ZipArchive::new(std::io::BufReader::new(file)) {
        Ok(archive) => archive,
        Err(zip::result::ZipError::Io(error)) if error.raw_os_error().is_some() => {
            return Err(error);
        }
        Err(_) => return Ok(None),
    };
    let names: Vec<String> = archive.file_names().filter_map(epub::entry_key).collect();
    let has_page = archive
        .file_names()
        .any(|n| !n.ends_with('/') && comic::is_page_name(n));
    // Not UI text: the name of the metadata file of a comic archive.
    let has_comic_info = names
        .iter()
        .any(|n| n.rsplit('/').next() == Some("comicinfo.xml"));
    Ok(if names.iter().any(|n| n == "meta-inf/container.xml") {
        Some(Format::Epub)
    } else if names.iter().any(|n| n.ends_with(".opf")) && !(has_comic_info && has_page) {
        Some(Format::Oeb)
    } else if has_page {
        Some(Format::Cbz)
    } else {
        None
    })
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

fn format_from_magic(head: &[u8]) -> Option<Format> {
    // The name and the dates of a Palm book can hold a whole ZIP entry before the type at offset
    // 60. A real EPUB has its next ZIP header at offset 58.
    if palm::is_book(head) && head.starts_with(b"PK\x03\x04") && zip_entry_ends_before(head, 60) {
        return Some(Format::Mobi);
    }
    if head.starts_with(b"PK\x03\x04")
        && head.get(30..38) == Some(b"mimetype")
        && head
            .get(38..58)
            .is_some_and(|m| m == b"application/epub+zip")
    {
        return Some(Format::Epub);
    }
    // Before the other signatures: the names of the entries of a ZIP file can hold any of them.
    if head.starts_with(b"PK\x03\x04") {
        return None;
    }
    if palm::is_book(head) {
        return Some(Format::Mobi);
    }
    if pdf::has_header(head) {
        return Some(Format::Pdf);
    }
    if head.starts_with(b"7z\xBC\xAF\x27\x1C") {
        return Some(Format::Cb7);
    }
    if head.get(257..262) == Some(b"ustar") {
        return Some(Format::Cbt);
    }
    None
}

/// An entry with a data descriptor (flag bit 3) gives no size in its header.
fn zip_entry_ends_before(head: &[u8], offset: usize) -> bool {
    use ryn_parse::bytes::{le_u16, le_u32};
    let (Some(flags), Some(size), Some(name), Some(extra)) = (
        le_u16(head, 6),
        le_u32(head, 18),
        le_u16(head, 26),
        le_u16(head, 28),
    ) else {
        return false;
    };
    if flags & 0x08 != 0 {
        return false;
    }
    let end = (30 + usize::from(name) + usize::from(extra)).saturating_add(size as usize);
    end <= offset && head.get(end..end.saturating_add(2)) != Some(b"PK")
}

pub fn read_metadata(path: &Path, format: Format) -> Result<EmbeddedMetadata, FormatError> {
    let metadata = match format {
        Format::Epub | Format::Oeb => epub::read_metadata(path)?,
        Format::Mobi => mobi::read_metadata(path)?,
        Format::Pdf => pdf::read_metadata(path)?,
        Format::Cbz | Format::Cb7 | Format::Cbt => comic::metadata(&comic::scan(path, format)?),
    };
    Ok(metadata.cleaned())
}

pub fn read_spine(path: &Path, format: Format) -> Result<Option<SpineImage>, FormatError> {
    match format {
        Format::Epub | Format::Oeb => epub::read_spine(path),
        _ => Ok(None),
    }
}

pub fn extract_text(path: &Path, format: Format) -> Result<String, FormatError> {
    match format {
        Format::Epub | Format::Oeb => epub::extract_text(path),
        Format::Mobi => mobi::extract_text(path),
        Format::Pdf => pdf::extract_text(path),
        Format::Cbz | Format::Cb7 | Format::Cbt => {
            // Not UI text: an error of the reader of the file format, for developers.
            Err(FormatError::Unsupported("a comic has no text".to_owned()))
        }
    }
}

pub fn mobi_text_bytes(data: &[u8]) -> Result<Vec<u8>, FormatError> {
    mobi::text_bytes(data)
}

pub fn epub_version(path: &Path) -> Option<String> {
    epub::Book::open(path).ok()?.package_version()
}

pub fn epub_version_checked(path: &Path) -> Result<Option<String>, FormatError> {
    match epub::Book::open(path) {
        Ok(book) => Ok(book.package_version()),
        Err(FormatError::Io(error)) => Err(FormatError::Io(error)),
        Err(_) => Ok(None),
    }
}

#[cfg(test)]
#[path = "lib_epub_version_checked_tests.rs"]
mod epub_version_checked_tests;

pub fn word_count(path: &Path, format: Format) -> Result<u64, FormatError> {
    Ok(count_words(&extract_text(path, format)?))
}

fn head_of(file: &std::fs::File, len: usize) -> std::io::Result<Vec<u8>> {
    let mut head = Vec::with_capacity(len);
    file.take(len as u64).read_to_end(&mut head)?;
    Ok(head)
}

// fuzz_api start
#[doc(hidden)]
pub mod fuzz_api {
    pub use crate::html::html_to_text as markup_html_to_text;
    pub use crate::markup::parse_document as markup_parse_document;
    pub use crate::meta::cover_from_bytes as meta_cover_from_bytes;
    pub use crate::meta::is_valid_isbn as meta_is_valid_isbn;
    pub use crate::pdf::ccitt::decode as pdf_ccitt_decode;
    pub use crate::pdf::cmap::CMap as PdfFontCMap;
    pub use crate::pdf::document::Document as PdfFontDocument;
    pub use crate::pdf::document::Document as PdfRawDocument;
    pub use crate::pdf::encoding::decode_text_string as pdf_font_decode_text_string;
    pub use crate::pdf::encoding::glyph_text as pdf_font_glyph_text;
    pub use crate::pdf::font::Font as PdfFontFont;
    pub use crate::pdf::object::Lexer as pdf_object_lexer;
    pub use crate::pdf::object::Object as PdfObject;
    pub use crate::pdf::truetype::TrueType as PdfFontTrueType;
}
// fuzz_api end
