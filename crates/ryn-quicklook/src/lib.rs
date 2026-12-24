//! Reads what the Quick Look extension shows of a book file: its details, its cover, and its first
//! lines.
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
    extract_text, is_protected, open_no_wait, read_metadata,
};

pub use lines::first_lines;

/// A panel that stays empty for longer tells the reader less than the preview of the system.
pub const TIME_LIMIT: Duration = Duration::from_secs(5);

/// The reader of a MOBI file holds the whole file in memory. The largest book of `corpus/` has 9
/// MB.
pub const MAX_BOOK_FILE: u64 = 1 << 30;

/// The same as `MAX_OPENED_FILE` of the core. A scan keeps one page at most, so a comic can be
/// larger than a book.
pub const MAX_COMIC_FILE: u64 = 4 << 30;

/// The longest title, author line, or value of a row, in characters.
const MAX_LABEL: usize = 300;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Preview {
    pub title: String,
    pub authors: Vec<String>,
    pub format: String,
    pub size: u64,
    pub length: Option<Length>,
    pub language: Option<String>,
    pub publisher: Option<String>,
    pub cover: Option<Vec<u8>>,
    pub first_lines: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Length {
    Words(u64),
    Pages(usize),
}

impl Length {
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

fn round(n: u64) -> u64 {
    let mut unit = 1;
    while n / unit >= 1000 {
        unit *= 10;
    }
    (n + unit / 2) / unit * unit
}

impl Preview {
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PreviewError {
    Unreadable(String),
    NotCovered,
    NotAFile,
    TooLarge,
    TimedOut,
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

/// In points, as on the board.
const LABEL_COLUMN: f64 = 72.0;

pub fn label_column(widest_label: f64) -> f64 {
    widest_label.ceil().max(LABEL_COLUMN)
}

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

fn clean(text: &str) -> String {
    let text = ryn_parse::clean::clean_text(text);
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_LABEL)
        .collect()
}

fn usable_cover(bytes: &[u8]) -> bool {
    comic::image_size(bytes)
        .is_some_and(|(width, height)| u64::from(width) * u64::from(height) <= MAX_COVER_PIXELS)
}

fn text_of(path: &Path, format: Format) -> Option<(u64, Option<String>)> {
    if format.is_comic() || matches!(is_protected(path, format), Ok(true)) {
        return None;
    }
    let text = extract_text(path, format).ok()?;
    let words = count_words(&text);
    (words > 0).then(|| (words, first_lines(&text)))
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
