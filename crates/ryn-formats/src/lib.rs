//! Reads book files: format detection, embedded metadata, covers, text extraction, and
//! word count. This crate has no UI dependency and no storage dependency.
//!
//! All readers are robust against malformed input: they return a [`FormatError`] and do
//! not panic.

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
pub use anchor::{ANCHOR_CONTEXT, Placement, make_anchor, place, place_in_group};
pub use booktext::{
    BookText, CANONICAL_RULES, ChapterText, Link, MAX_CONTEXT, WalkEvent, carry_range,
    footnote_aside, hidden_by_markup, walk,
};
pub use epub::{
    Book as Epub, MAX_METADATA_LIST, ReadBudget, archive_path, clean_archive_path,
    is_html_document, package_file, package_head as epub_package_head, resolve_href, twin_path,
};
pub use first_entries::{FirstEntries, is_link_entry, open_zip};
pub use markup::{Token, Tokenizer, local_name};
pub use meta::{
    MAX_DECODED_IMAGE_BYTES, checked_image_extension, checked_isbn, classify_identifier,
    decode_cp1252, decode_text_file, decoded_image_bytes, image_extension, image_too_large,
    is_binary_document, is_language_code, is_valid_isbn, normalize_date, normalize_isbn,
};
pub use mobi::{extract_markup as mobi_markup, palmdoc_decompress, trailing_entries_size};
pub use overlay::{Clip, PlacedClip, parse_smil, place_clips, read_media_overlays};
pub use package::{PackageDetails, series_number_text, set_package_details};
pub use palm::split_unique;
pub use point::{
    point_for, points_for, position_for_point, positions_for_points, split_container_path,
};
pub use protection::is_protected;
pub use words::{WORDS_PER_PAGE, count_words, estimate_pages};

/// The largest image, in pixels, that a cover or a spine image may have: 64 MiB pixels, for
/// example 8192 x 8192. The largest cover of `corpus/` is 2325 x 2560 (6 megapixels); a cover
/// for print is rarely above 30 megapixels (`docs/security.md`).
pub const MAX_COVER_PIXELS: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmbeddedMetadata {
    pub title: Option<String>,
    pub authors: Vec<String>,
    /// The languages as written in the file, for example `en` or `ta`.
    pub languages: Vec<String>,
    /// The identifiers by scheme, for example `isbn` -> `9780123456789`. ISBNs hold
    /// digits only (and a final `X` for an ISBN-10).
    pub identifiers: BTreeMap<String, String>,
    pub description: Option<String>,
    pub publisher: Option<String>,
    /// The publication date as `YYYY-MM-DD`.
    pub pubdate: Option<String>,
    pub series: Option<SeriesRef>,
    pub subjects: Vec<String>,
    pub cover: Option<Cover>,
}

impl EmbeddedMetadata {
    /// The metadata under the clean text rule (`ryn_parse::clean`, `docs/security.md`,
    /// "Clean text"): the title, the authors, the languages, the identifiers, the
    /// publisher, the series, and the subjects. A value of only such characters is a
    /// missing value, so the caller uses its fallback (for a title, the name of the file).
    /// The description is text of the book, and keeps its lines and its controls.
    pub fn cleaned(self) -> EmbeddedMetadata {
        use ryn_parse::clean::clean_value;
        let list = |values: Vec<String>| -> Vec<String> {
            values.into_iter().filter_map(|v| clean_value(&v)).collect()
        };
        EmbeddedMetadata {
            title: self.title.as_deref().and_then(clean_value),
            // An author that the file gives only in the sort form "Last, First" is "First
            // Last" (`ryn_parse::names`, `docs/library/view.md`, "The name of an author").
            authors: ryn_parse::names::shown_authors(list(self.authors)),
            // A language that is no language code is left out: the writers put it into
            // attributes and MOBI records (`meta::is_language_code`).
            languages: list(self.languages)
                .into_iter()
                .filter(|language| meta::is_language_code(language))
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

/// The largest number of a book in its series that a book file can give. The longest
/// series of printed books have some thousand volumes. A larger number, for example
/// `1e308`, has hundreds of digits when the app shows it, and can give infinity in a sum
/// (`docs/security.md`).
pub const MAX_SERIES_INDEX: f64 = 100_000.0;

/// The number of a book in its series from a book file: a finite number from 0 to
/// [`MAX_SERIES_INDEX`], else 1, the number of a book without one.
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
    /// The file extension that the magic bytes give: `jpg`, `png`, `gif`, or `webp`.
    pub extension: String,
}

/// The spine image of a book file (`docs/library/3d.md`, "Real covers and spines").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpineImage {
    pub bytes: Vec<u8>,
    /// The file extension that the magic bytes give: `jpg`, `png`, `gif`, or `webp`.
    pub extension: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum FormatError {
    /// An error of the system, also inside a ZIP and a comic archive: never a malformed
    /// file. A fault of the disk is not a damaged book.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("malformed file: {0}")]
    Malformed(String),
    #[error("unsupported: {0}")]
    Unsupported(String),
    /// A comic archive without a page image (`docs/reading/comics.md`).
    #[error("the archive has no page images")]
    NoPages,
}

/// Opens a file from outside for reading. The open does not wait for a writer
/// (`ryn_api::fs_open`), so a named pipe stops nothing. The caller checks the type on the open file
/// (`docs/security.md`, "Files from outside").
pub fn open_no_wait(path: &Path) -> std::io::Result<std::fs::File> {
    ryn_api::fs_open::read_no_wait(path)
}

/// Detects the format of a book file. The magic bytes have priority: a ZIP file with an
/// EPUB `mimetype` entry first, `BOOKMOBI` (or `TEXtREAd`) at offset 60, `%PDF`, the 7z
/// signature (CB7), or `ustar` at offset 257 (CBT). A file that starts with a ZIP local
/// header is a ZIP file: the other signatures do not count for it, because the name of
/// its first entry can put `BOOKMOBI` at offset 60 or `%PDF-` in its first bytes. A ZIP
/// file without the `mimetype` entry is an EPUB if it has `META-INF/container.xml`, and
/// an OEB package if it has a package file (`.opf`) without one, unless it has a
/// `ComicInfo.xml` and a page image: a comic with the `metadata.opf` that a library tool
/// writes beside its pages. Another ZIP file is a CBZ if its extension is `.cbz` or it
/// has a page image. If the magic bytes give no format, the file extension gives it.
pub fn detect_format(path: &Path) -> Option<Format> {
    let head = read_head(path, 1024).ok();
    // A PDF whose first comment puts `BOOKMOBI` at offset 60 is a PDF: it has no Palm
    // record list (`pdf::has_false_palm_type`).
    if let (Some(head), Ok(file)) = (head.as_deref(), std::fs::metadata(path))
        && pdf::has_false_palm_type(head, file.len())
    {
        return Some(Format::Pdf);
    }
    if let Some(format) = head.as_deref().and_then(format_from_magic) {
        // An archive whose `mimetype` names an EPUB, without a container and without a
        // package file, but with page images, is a comic: its pages are a safe form of
        // it (`docs/security.md`).
        if format == Format::Epub && zip_format(path) == Some(Format::Cbz) {
            return Some(Format::Cbz);
        }
        return Some(format);
    }
    if head
        .as_deref()
        .is_some_and(|h| h.starts_with(b"PK\x03\x04"))
        && let Some(format) =
            zip_format(path).or_else(|| has_extension(path, "cbz").then_some(Format::Cbz))
    {
        return Some(format);
    }
    let format = path
        .extension()
        .and_then(|e| e.to_str())
        .and_then(Format::from_extension)?;
    // A whole Palm database header of another type (a Plucker document, for example) is
    // no book that Readwyn reads, whatever its extension.
    if format == Format::Mobi
        && head
            .as_deref()
            .is_some_and(|h| h.len() >= palm::HEADER_LENGTH && !palm::is_book(h))
    {
        return None;
    }
    Some(format)
}

/// True if the first bytes of the file at `path` carry the signature of a book format that
/// the app reads: a ZIP archive (EPUB, OEB, CBZ), a Palm book (MOBI), a PDF header, a 7z
/// archive (CB7), or a tar header (CBT). A file without such a signature, for example a
/// file of zeros, is no book, whatever its extension or the format that a library names
/// for it (`docs/security.md`). Only the first 1,024 bytes are read. A file that does not
/// read gives the error of the read: the caller tells a fault of the computer from a file
/// that is no book (`docs/storage.md`, "Faults of the computer").
pub fn has_book_signature(path: &Path) -> std::io::Result<bool> {
    let head = read_head(path, 1024)?;
    Ok(head.starts_with(b"PK\x03\x04") || format_from_magic(&head).is_some())
}

/// The format of a ZIP file by its entries: EPUB with a container, OEB with only a
/// package file, CBZ with a page image and neither. A package file beside a
/// `ComicInfo.xml` and a page image is the metadata of a comic: the file is a CBZ.
fn zip_format(path: &Path) -> Option<Format> {
    let file = std::fs::File::open(path).ok()?;
    let archive = zip::ZipArchive::new(std::io::BufReader::new(file)).ok()?;
    let names: Vec<String> = archive.file_names().map(str::to_ascii_lowercase).collect();
    let has_page = archive
        .file_names()
        .any(|n| !n.ends_with('/') && comic::is_page_name(n));
    // Not UI text: the name of the metadata file of a comic archive.
    let has_comic_info = names
        .iter()
        .any(|n| n.rsplit(['/', '\\']).next() == Some("comicinfo.xml"));
    if names.iter().any(|n| n == "meta-inf/container.xml") {
        Some(Format::Epub)
    } else if names.iter().any(|n| n.ends_with(".opf")) && !(has_comic_info && has_page) {
        Some(Format::Oeb)
    } else if has_page {
        Some(Format::Cbz)
    } else {
        None
    }
}

fn has_extension(path: &Path, extension: &str) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case(extension))
}

fn format_from_magic(head: &[u8]) -> Option<Format> {
    // A Palm book whose name and dates hold a whole ZIP entry, for example the `mimetype`
    // entry of an EPUB, is a book: the entry ends before the Palm type at offset 60, and
    // no other ZIP header follows it. A real EPUB has its next ZIP header at offset 58,
    // and the entry of a ZIP file whose name puts `BOOKMOBI` at offset 60 reaches past it
    // (`docs/security.md`).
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
    // A ZIP file: the names of its entries can hold any other signature. The rules of a
    // ZIP file decide (`zip_format`).
    if head.starts_with(b"PK\x03\x04") {
        return None;
    }
    if palm::is_book(head) {
        return Some(Format::Mobi);
    }
    // The PDF header may follow some leading bytes.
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

/// True if the first entry of the ZIP local header at the start of `head` ends at or
/// before `offset` and no ZIP header follows it: the bytes from `offset` are no part of an
/// archive. An entry with a data descriptor (flag bit 3) gives no size in its header, so
/// it counts as reaching any offset.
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

/// The embedded metadata of a book file, under the clean text rule
/// ([`EmbeddedMetadata::cleaned`]).
pub fn read_metadata(path: &Path, format: Format) -> Result<EmbeddedMetadata, FormatError> {
    let metadata = match format {
        // An OEB package reads as an EPUB without a container: the first package file.
        Format::Epub | Format::Oeb => epub::read_metadata(path)?,
        Format::Mobi => mobi::read_metadata(path)?,
        Format::Pdf => pdf::read_metadata(path)?,
        Format::Cbz | Format::Cb7 | Format::Cbt => comic::metadata(&comic::scan(path, format)?),
    };
    Ok(metadata.cleaned())
}

/// The spine image of a book file: for an EPUB (also an OEB package), the first image item
/// of the manifest, in the order of the manifest, that meets all of these rules
/// (`docs/library/3d.md`, "Real covers and spines"):
///
/// - Its file name or its `id` contains the word "spine" in any case, with no letter
///   directly before or after it.
/// - It is not a candidate of the cover: the item that `<meta name="cover">` names, an item
///   with the `cover-image` property, or an image item whose id or href contains "cover".
/// - It decodes.
/// - It is at least 3 times as high as wide (`MIN_SPINE_ASPECT`).
///
/// Another format gives `None`.
pub fn read_spine(path: &Path, format: Format) -> Result<Option<SpineImage>, FormatError> {
    match format {
        Format::Epub | Format::Oeb => epub::read_spine(path),
        _ => Ok(None),
    }
}

/// Extracts the visible body text of a book file. For EPUB, the text is in spine order.
pub fn extract_text(path: &Path, format: Format) -> Result<String, FormatError> {
    match format {
        Format::Epub | Format::Oeb => epub::extract_text(path),
        Format::Mobi => mobi::extract_text(path),
        Format::Pdf => pdf::extract_text(path),
        // A comic has pages, not text.
        Format::Cbz | Format::Cb7 | Format::Cbt => {
            // Not UI text: an error of the reader of the file format, for developers.
            Err(FormatError::Unsupported("a comic has no text".to_owned()))
        }
    }
}

/// The bytes of the text of the MOBI or PalmDOC book `data`, decompressed and not decoded,
/// cut at the text length of record 0. A check of a whole file compares their count with
/// that text length.
pub fn mobi_text_bytes(data: &[u8]) -> Result<Vec<u8>, FormatError> {
    mobi::text_bytes(data)
}

/// The `version` of the package of an EPUB (or KEPUB) file, for example `2.0` or `3.0`.
pub fn epub_version(path: &Path) -> Option<String> {
    epub::Book::open(path).ok()?.package_version()
}

/// As [`epub_version`], but an error of the system at the read of the file is an error
/// ([`FormatError::Io`]). A file that is no EPUB, or a package without a version, gives
/// `None`. A step that picks a file by its version uses it: a read error of the disk never
/// makes the step pick another file (`docs/devices/kobo.md`, "A sync that stops").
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

fn read_head(path: &Path, len: usize) -> std::io::Result<Vec<u8>> {
    let mut head = Vec::with_capacity(len);
    std::fs::File::open(path)?
        .take(len as u64)
        .read_to_end(&mut head)?;
    Ok(head)
}

// fuzz_api start
/// The parsers that the fuzz targets of `fuzz/` call (`docs/fuzzing.md`, "Fuzzing"). Not an API.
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
