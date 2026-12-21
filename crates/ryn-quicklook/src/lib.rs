//! Reads what the Quick Look extension shows of a book file (`docs/reading/reader.md`, "Quick
//! Look"): its details, its cover, and its first lines. The extension (`macos/preview/`)
//! draws them and links this crate as a static library, through `ffi`.
//!
//! Every value comes from the file itself: the extension reads no library. The file comes
//! from outside, so each read has a size limit and a time limit, and a panic of a parser
//! fails the preview only (`docs/security.md`, "Files from outside").
//!
//! Quick Look is a part of macOS, so only the C entry point (`ffi`) is for macOS. The read
//! itself builds and runs on every system, so that its tests run it in Linux too. The extension decodes the cover with ImageIO
//! (`macos/preview/`); this crate only checks its header.
#![cfg_attr(not(test), warn(clippy::unwrap_used))]

#[cfg(target_os = "macos")]
pub mod ffi;
mod limit;
mod lines;

use ryn_text::text;
use std::path::Path;
use std::time::Duration;

use ryn_api::Format;
use ryn_api::server::size_label;
use ryn_formats::{
    EmbeddedMetadata, FormatError, MAX_COVER_PIXELS, comic, count_words, detect_format,
    extract_text, open_no_wait, read_metadata,
};

pub use lines::first_lines;

/// The time that a preview may take. A panel that stays empty for longer than this tells
/// the reader less than the preview of the system. Each book of `corpus/` takes less than
/// 20 ms in a release build. After the limit, what the read has so far shows.
pub const TIME_LIMIT: Duration = Duration::from_secs(5);

/// The largest EPUB, MOBI, or OEB file that the preview reads. The reader of a MOBI file
/// holds the whole file in memory, and this limit keeps that much of the memory of a small
/// process. The largest book of `corpus/` has 9 MB.
pub const MAX_BOOK_FILE: u64 = 1 << 30;

/// The largest comic that the preview reads: `MAX_OPENED_FILE` of the core. A scan keeps
/// one page at most, so a comic can be larger than a book.
pub const MAX_COMIC_FILE: u64 = 4 << 30;

/// The longest title, author line, or value of a row, in characters. Each title of `corpus/`
/// has fewer than 100.
const MAX_LABEL: usize = 300;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Preview {
    /// The title of the book, else the name of the file without its extension.
    pub title: String,
    pub authors: Vec<String>,
    /// "EPUB", "MOBI", "AZW3", "CBZ", and so on.
    pub format: String,
    pub size: u64,
    /// `None` if the time limit passed, or if the text of the book does not read.
    pub length: Option<Length>,
    /// The name of the first language of the file.
    pub language: Option<String>,
    pub publisher: Option<String>,
    /// The bytes of a cover that the extension can decode. For a comic, its cover page.
    pub cover: Option<Vec<u8>>,
    /// The start of the text ([`first_lines`]). A comic has none.
    pub first_lines: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Length {
    Words(u64),
    Pages(usize),
}

impl Length {
    /// "About 316,000 words", "12 words", or "24 pages".
    fn label(self) -> String {
        match self {
            Length::Words(words) if words < 1000 => {
                text!("quicklook-words", count = words, shown = words.to_string())
            }
            Length::Words(words) => text!(
                "quicklook-about-words",
                shown = ryn_api::group_digits(round(words))
            ),
            Length::Pages(pages) => text!(
                "quicklook-pages",
                count = pages,
                shown = ryn_api::group_digits(pages as u64)
            ),
        }
    }
}

/// `n` to three significant digits: an estimate of words does not claim more.
fn round(n: u64) -> u64 {
    let mut unit = 1;
    while n / unit >= 1000 {
        unit *= 10;
    }
    (n + unit / 2) / unit * unit
}

impl Preview {
    /// The rows of the details, in the order of the board. A value that the file does not
    /// give has no row.
    pub fn rows(&self) -> Vec<(&'static str, String)> {
        let mut rows = vec![(
            text!("quicklook-format"),
            format!("{} · {}", self.format, size_label(self.size)),
        )];
        rows.extend(
            self.length
                .map(|length| (text!("quicklook-length"), length.label())),
        );
        rows.extend(
            self.language
                .clone()
                .map(|name| (text!("quicklook-language"), name)),
        );
        rows.extend(
            self.publisher
                .clone()
                .map(|name| (text!("quicklook-publisher"), name)),
        );
        rows
    }

    pub fn author_line(&self) -> Option<String> {
        (!self.authors.is_empty()).then(|| clean(&ryn_text::join_list(&self.authors)))
    }
}

/// Why a file has no preview. In each case the extension reports an error, and the system
/// shows its generic preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewError {
    /// The file is damaged, it is no book, or a parser panicked.
    Unreadable(String),
    /// The format stays with the Quick Look of the system: a PDF.
    NotCovered,
    /// A folder, a named pipe, or a device.
    NotAFile,
    /// The file is over [`MAX_BOOK_FILE`] or [`MAX_COMIC_FILE`].
    TooLarge,
    /// The details did not read within the time limit.
    TimedOut,
    /// Too many earlier reads still run past their time limit.
    Busy,
}

impl std::fmt::Display for PreviewError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Not UI text: the reason of an error that the extension gives the system, which then shows its own preview: for developers.
        match self {
            PreviewError::Unreadable(reason) => write!(f, "the file does not read: {reason}"),
            PreviewError::NotCovered => f.write_str("the system previews this format"),
            PreviewError::NotAFile => f.write_str("this is not a file"),
            PreviewError::TooLarge => f.write_str("the file is too large"),
            PreviewError::TimedOut => f.write_str("the file takes too long to read"),
            PreviewError::Busy => f.write_str("earlier files still read"),
        }
    }
}

impl std::error::Error for PreviewError {}

impl From<FormatError> for PreviewError {
    fn from(error: FormatError) -> PreviewError {
        PreviewError::Unreadable(error.to_string())
    }
}

/// The colours of Quire that the preview draws with, as `0xRRGGBB`. A test compares them
/// with `design/quire/tokens.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Colours {
    pub win: u32,
    pub ink: u32,
    pub ink_2: u32,
    pub line: u32,
    pub cover_blank: u32,
}

pub fn colours(dark: bool) -> Colours {
    if dark {
        Colours {
            win: 0x0f141d,
            ink: 0xeef2f8,
            ink_2: 0x9ca7ba,
            line: 0x222a38,
            cover_blank: 0x1c2433,
        }
    } else {
        Colours {
            win: 0xffffff,
            ink: 0x0d1017,
            ink_2: 0x5b6270,
            line: 0xe7e9ed,
            cover_blank: 0xeceef2,
        }
    }
}

/// Reads the preview of the file at `path`, within [`TIME_LIMIT`].
pub fn read(path: &Path) -> Result<Preview, PreviewError> {
    read_within(path, TIME_LIMIT)
}

pub fn read_within(path: &Path, time: Duration) -> Result<Preview, PreviewError> {
    let size = regular_file_size(path)?;
    let format = detect_format(path)
        // Not UI text: the reason of an error that the extension gives the system, which then shows its own preview: for developers.
        .ok_or_else(|| PreviewError::Unreadable("the format is unknown".to_owned()))?;
    if format == Format::Pdf {
        return Err(PreviewError::NotCovered);
    }
    let limit = if format.is_comic() {
        MAX_COMIC_FILE
    } else {
        MAX_BOOK_FILE
    };
    if size > limit {
        return Err(PreviewError::TooLarge);
    }
    let details_path = path.to_owned();
    let text_path = path.to_owned();
    let (mut preview, text) = limit::within(
        time,
        move || details(&details_path, format, size),
        move || text_of(&text_path, format),
    )?;
    if let Some((words, lines)) = text.flatten() {
        preview.length = Some(Length::Words(words));
        preview.first_lines = lines;
    }
    Ok(preview)
}

/// The size of a regular file. The path comes from the system, so it is not trusted: the
/// check runs on the open file, and a named pipe does not stop it.
fn regular_file_size(path: &Path) -> Result<u64, PreviewError> {
    let unreadable = |error: std::io::Error| PreviewError::Unreadable(error.to_string());
    let metadata = open_no_wait(path)
        .and_then(|file| file.metadata())
        .map_err(unreadable)?;
    if metadata.is_file() {
        Ok(metadata.len())
    } else {
        Err(PreviewError::NotAFile)
    }
}

/// What the metadata of the file gives. A comic gets its length here, from one scan.
///
/// A comic has the board `FinderQuickLookComic`: the cover page of [`comic::scan`] as the
/// cover (the `FrontCover` page of `ComicInfo.xml`, else the first page), the page count as
/// Length, and no first lines. Its details come from `ComicInfo.xml`, else from the name of
/// the file. A corrupt page does not stop the preview. An archive without pages has no
/// preview (`FormatError::NoPages`).
fn details(path: &Path, format: Format, size: u64) -> Result<Preview, PreviewError> {
    let (meta, length) = if format.is_comic() {
        let scan = comic::scan(path, format)?;
        (
            comic::metadata(&scan),
            Some(Length::Pages(scan.pages.len())),
        )
    } else {
        (read_metadata(path, format)?, None)
    };
    Ok(preview_of(meta, path, format, size, length))
}

fn preview_of(
    meta: EmbeddedMetadata,
    path: &Path,
    format: Format,
    size: u64,
    length: Option<Length>,
) -> Preview {
    let name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    Preview {
        title: meta
            .title
            .as_deref()
            .map(clean)
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| clean(&name)),
        authors: meta.authors,
        format: format_label(path, format),
        size,
        length,
        language: meta.languages.first().and_then(|code| language(code)),
        publisher: meta
            .publisher
            .as_deref()
            .map(clean)
            .filter(|name| !name.is_empty()),
        cover: meta
            .cover
            .map(|cover| cover.bytes)
            .filter(|bytes| usable_cover(bytes)),
        first_lines: None,
    }
}

/// The name of the format. A Kindle file names its kind by its extension: the container of
/// MOBI, AZW, AZW3, and PRC is one format for the parser, not for the reader.
fn format_label(path: &Path, format: Format) -> String {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_uppercase();
    match extension.as_str() {
        "AZW" | "AZW3" | "PRC" | "PDB" if format == Format::Mobi => extension,
        _ => format.to_string(),
    }
}

/// The name of a language as written in a file, for example `en`, `en-GB`, or `eng`. A code
/// without a name shows as it is. `und` says that the file does not know.
fn language(code: &str) -> Option<String> {
    let code = clean(code);
    let primary = code.split(['-', '_']).next()?.to_ascii_lowercase();
    if primary.is_empty() || primary == "und" {
        return None;
    }
    let name = ryn_api::language_name(&primary);
    Some(if name == primary {
        code
    } else {
        name.to_owned()
    })
}

/// A value of a file as a line of text: one line, without control characters, and at most
/// [`MAX_LABEL`] characters. The file is not trusted to give anything shorter.
fn clean(text: &str) -> String {
    // The clean text rule of the library: no character of the direction of the text and
    // no hidden character, also in a title from the name of the file (`docs/security.md`).
    let text = ryn_parse::clean::clean_text(text);
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_LABEL)
        .collect()
}

/// True if the extension can show the cover: a JPEG, PNG, GIF, WebP, BMP, or TIFF of at most
/// [`MAX_COVER_PIXELS`] by its header. ImageIO decodes it; a cover over the limit, or one
/// that does not decode, gives the drawn cover.
fn usable_cover(bytes: &[u8]) -> bool {
    comic::image_size(bytes)
        .is_some_and(|(width, height)| u64::from(width) * u64::from(height) <= MAX_COVER_PIXELS)
}

/// The number of words and the first lines. `None` for a comic, and for a text that does
/// not read, for example the text of a book with DRM.
fn text_of(path: &Path, format: Format) -> Option<(u64, Option<String>)> {
    if format.is_comic() {
        return None;
    }
    let text = extract_text(path, format).ok()?;
    Some((count_words(&text), first_lines(&text)))
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
