use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{
    Annotation, ApiError, BookOrigin, BookSection, BookVoice, Bookmark, ComicFacts, MetadataFetch,
    SeriesGroup, SeriesRef, ServiceReview, SpineInfo, Timestamp, comic_direction,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BookId(pub u64);

impl fmt::Display for BookId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadingStatus {
    ToRead,
    NextUp,
    CurrentlyReading,
    Read,
    DidNotFinish,
}

impl ReadingStatus {
    pub const ALL: [ReadingStatus; 5] = [
        ReadingStatus::ToRead,
        ReadingStatus::NextUp,
        ReadingStatus::CurrentlyReading,
        ReadingStatus::Read,
        ReadingStatus::DidNotFinish,
    ];

    /// The shelf names of Goodreads and the calibre plugins.
    pub fn as_str(self) -> &'static str {
        match self {
            ReadingStatus::ToRead => "to-read",
            ReadingStatus::NextUp => "next-up",
            ReadingStatus::CurrentlyReading => "currently-reading",
            ReadingStatus::Read => "read",
            ReadingStatus::DidNotFinish => "did-not-finish",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ReadingStatus::ToRead => ryn_text::text!("book-status-to-read"),
            ReadingStatus::NextUp => ryn_text::text!("book-status-next-up"),
            ReadingStatus::CurrentlyReading => ryn_text::text!("book-status-reading"),
            ReadingStatus::Read => ryn_text::text!("book-status-read"),
            ReadingStatus::DidNotFinish => ryn_text::text!("book-status-did-not-finish"),
        }
    }
}

impl FromStr for ReadingStatus {
    type Err = ApiError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        ReadingStatus::ALL
            .into_iter()
            .find(|status| status.as_str() == s)
            // Not UI text: an error for developers.
            .ok_or_else(|| ApiError::invalid(format!("unknown reading status `{s}`")))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Format {
    Epub,
    Mobi,
    Pdf,
    Oeb,
    Cbz,
    Cb7,
    Cbt,
}

impl Format {
    /// An EPUB 2 converts too, but only the converter can tell that a file is an EPUB 2.
    pub fn converts_on_add(self) -> bool {
        matches!(self, Format::Mobi | Format::Pdf | Format::Oeb)
    }

    pub const ALL: [Format; 7] = [
        Format::Epub,
        Format::Mobi,
        Format::Pdf,
        Format::Oeb,
        Format::Cbz,
        Format::Cb7,
        Format::Cbt,
    ];

    pub fn is_comic(self) -> bool {
        matches!(self, Format::Cbz | Format::Cb7 | Format::Cbt)
    }

    pub fn extension(self) -> &'static str {
        match self {
            Format::Epub => "epub",
            Format::Mobi => "mobi",
            Format::Pdf => "pdf",
            Format::Oeb => "zip",
            Format::Cbz => "cbz",
            Format::Cb7 => "cb7",
            Format::Cbt => "cbt",
        }
    }

    pub fn from_extension(extension: &str) -> Option<Format> {
        match extension.to_ascii_lowercase().as_str() {
            "epub" => Some(Format::Epub),
            "mobi" | "azw" | "azw3" | "prc" | "pdb" => Some(Format::Mobi),
            "pdf" => Some(Format::Pdf),
            "zip" | "oeb" => Some(Format::Oeb),
            "cbz" => Some(Format::Cbz),
            "cb7" => Some(Format::Cb7),
            "cbt" => Some(Format::Cbt),
            _ => None,
        }
    }
}

impl fmt::Display for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Format::Oeb => f.write_str("OEB"),
            other => f.write_str(&other.extension().to_ascii_uppercase()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookRow {
    pub id: BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub series: Option<SeriesRef>,
    #[serde(default, deserialize_with = "crate::newer::known_or_none")]
    pub status: Option<ReadingStatus>,
    pub shelves: Vec<String>,
    /// In quarter stars, 1 to 20.
    pub rating: Option<u8>,
    /// 0 to 100.
    pub percent_read: Option<f32>,
    pub last_read: Option<Timestamp>,
    pub date_added: Timestamp,
    pub languages: Vec<String>,
    #[serde(deserialize_with = "crate::newer::known_entries")]
    pub formats: Vec<Format>,
    #[serde(default)]
    pub readable: bool,
    pub cover_path: Option<PathBuf>,
    #[serde(default)]
    pub thumb_path: Option<PathBuf>,
    #[serde(default)]
    pub highlights: u32,
    #[serde(default)]
    pub notes: u32,
    #[serde(default)]
    pub reviewed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_group: Option<Box<SeriesGroup>>,
}

impl BookRow {
    pub fn book_ids(&self) -> Vec<BookId> {
        match &self.series_group {
            Some(group) => group.rows.iter().map(|row| row.id).collect(),
            None => vec![self.id],
        }
    }

    pub fn book_count(&self) -> u32 {
        self.series_group
            .as_ref()
            .map_or(1, |group| group.rows.len() as u32)
    }
}

pub fn book_rows(rows: &[BookRow]) -> impl Iterator<Item = &BookRow> {
    rows.iter().flat_map(|row| match &row.series_group {
        Some(group) => group.rows.as_slice(),
        None => std::slice::from_ref(row),
    })
}

pub fn book_rows_mut(rows: &mut [BookRow]) -> impl Iterator<Item = &mut BookRow> {
    rows.iter_mut().flat_map(|row| match row {
        BookRow {
            series_group: Some(group),
            ..
        } => group.rows.as_mut_slice(),
        row => std::slice::from_mut(row),
    })
}

impl BookRow {
    pub fn in_progress(&self) -> bool {
        started(self.percent_read)
    }

    pub fn is_finished(&self) -> bool {
        self.status == Some(ReadingStatus::Read) || self.percent_read.is_some_and(|p| p >= 100.0)
    }

    pub fn read_to_end(&self) -> bool {
        read_to_end(self.percent_read)
    }

    pub fn cover_strip(&self) -> CoverStrip {
        let progress = self.percent_read.filter(|percent| *percent > 0.0);
        let fill = progress.map_or(StripFill::Stub, StripFill::Percent);
        match self.status {
            Some(ReadingStatus::ToRead) => CoverStrip::Track,
            Some(ReadingStatus::NextUp) => CoverStrip::NextDot,
            Some(ReadingStatus::CurrentlyReading) => CoverStrip::Reading(fill),
            Some(ReadingStatus::Read) => CoverStrip::Finished,
            Some(ReadingStatus::DidNotFinish) => CoverStrip::Stopped(fill),
            None if progress.is_some() => CoverStrip::Reading(fill),
            None => CoverStrip::Blank,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CoverStrip {
    Blank,
    Track,
    NextDot,
    Reading(StripFill),
    Finished,
    Stopped(StripFill),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StripFill {
    Percent(f32),
    Stub,
}

fn started(percent: Option<f32>) -> bool {
    percent.is_some_and(|p| p > 0.0 && p < 100.0)
}

fn read_to_end(percent: Option<f32>) -> bool {
    percent.is_some_and(|p| p >= 100.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimaryAction {
    Read,
    ContinueReading,
    ReadAgain,
    ReadPrivately,
    Open,
}

impl PrimaryAction {
    pub fn of(readable: bool, can_save: bool, percent: Option<f32>) -> PrimaryAction {
        if !readable {
            PrimaryAction::Open
        } else if !can_save {
            PrimaryAction::ReadPrivately
        } else if started(percent) {
            PrimaryAction::ContinueReading
        } else if read_to_end(percent) {
            PrimaryAction::ReadAgain
        } else {
            PrimaryAction::Read
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PrimaryAction::Read => ryn_text::text!("book-action-read"),
            PrimaryAction::ContinueReading => ryn_text::text!("book-action-continue"),
            PrimaryAction::ReadAgain => ryn_text::text!("book-action-read-again"),
            PrimaryAction::ReadPrivately => ryn_text::text!("book-action-read-privately"),
            PrimaryAction::Open => ryn_text::text!("book-action-open"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadOutcome {
    InProgress,
    Finished,
    Abandoned,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadRecord {
    pub number: u32,
    pub started: Option<Timestamp>,
    pub finished: Option<Timestamp>,
    pub outcome: ReadOutcome,
    /// In quarter stars, 1 to 20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileInfo {
    pub format: Format,
    pub path: PathBuf,
    pub content_hash: String,
    pub size: u64,
    pub original_name: Option<String>,
    #[serde(default)]
    pub converted_from: Option<String>,
    #[serde(default)]
    pub added: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookDetail {
    pub row: BookRow,
    pub description: Option<String>,
    pub publisher: Option<String>,
    /// `YYYY-MM-DD`, `YYYY-MM`, or `YYYY`.
    pub pubdate: Option<String>,
    pub identifiers: BTreeMap<String, String>,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub page_count: Option<u32>,
    #[serde(default)]
    pub page_count_estimated: bool,
    pub word_count: Option<u64>,
    pub time_spent_seconds: Option<u64>,
    pub rest_of_book_estimate_seconds: Option<u64>,
    pub review: Option<String>,
    pub reads: Vec<ReadRecord>,
    pub annotations: Vec<Annotation>,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    #[serde(deserialize_with = "crate::newer::known_entries")]
    pub files: Vec<FileInfo>,
    pub extra: BTreeMap<String, String>,
    #[serde(default)]
    pub voice: BookVoice,
    #[serde(default)]
    pub review_spoilers: bool,
    #[serde(default)]
    pub service_reviews: Vec<ServiceReview>,
    #[serde(default)]
    pub service_progress: Vec<crate::ServiceProgress>,
    #[serde(default)]
    pub word_count_at: Option<Timestamp>,
    #[serde(default)]
    pub metadata_fetched: Option<MetadataFetch>,
    #[serde(default)]
    pub origin: BookOrigin,
    #[serde(default)]
    pub time_left_seconds: Option<u64>,
    #[serde(default)]
    pub section: BookSection,
    #[serde(default)]
    pub comic: Option<ComicFacts>,
    #[serde(default)]
    pub spine: Option<SpineInfo>,
    #[serde(default)]
    pub file_spine: bool,
    #[serde(default)]
    pub narrated: bool,
}

impl BookDetail {
    pub fn without_reading(mut self) -> BookDetail {
        self.row.status = None;
        self.row.percent_read = None;
        self.row.last_read = None;
        self.row.rating = None;
        self.row.reviewed = false;
        self.review = None;
        self.review_spoilers = false;
        self.service_reviews.clear();
        self.service_progress.clear();
        self.reads.clear();
        self.time_spent_seconds = None;
        self.rest_of_book_estimate_seconds = None;
        self.time_left_seconds = None;
        if let Some(comic) = self.comic.as_mut() {
            comic.page = 1;
        }
        self
    }

    pub fn is_comic(&self) -> bool {
        comic_direction(self).is_some()
    }

    pub fn reading_pages(&self) -> Option<u32> {
        match &self.comic {
            Some(comic) => Some(comic.pages),
            None => self.page_count,
        }
    }

    pub fn seconds_left(&self) -> Option<u64> {
        if self.row.is_finished() {
            return None;
        }
        self.time_left_seconds
            .or(self.rest_of_book_estimate_seconds)
    }

    /// A later format never moves the reader to another file: the reading place and the highlights
    /// belong to the chapters of the file that it reads.
    pub fn reading_epub(&self) -> Option<&FileInfo> {
        self.files
            .iter()
            .filter(|f| f.converted_from.is_none())
            .filter_map(|original| {
                let converted = self
                    .files
                    .iter()
                    .find(|f| f.converted_from.as_deref() == Some(original.content_hash.as_str()));
                match converted {
                    Some(converted) => Some((original.added, converted)),
                    None if original.format == Format::Epub => Some((original.added, original)),
                    None => None,
                }
            })
            .min_by_key(|(added, _)| *added)
            .map(|(_, file)| file)
    }

    pub fn reader_file(&self) -> Option<&FileInfo> {
        self.comic_file().or_else(|| self.reading_epub())
    }

    pub fn reader_original(&self) -> Option<&FileInfo> {
        let file = self.reader_file()?;
        match file.converted_from.as_deref() {
            Some(from) => self
                .files
                .iter()
                .find(|f| f.converted_from.is_none() && f.content_hash == from),
            None => Some(file),
        }
    }

    /// The file that another app opens and that the file manager shows: the EPUB original of
    /// [`Self::reading_epub`], else that file, else the first file in the order of
    /// [`Format::ALL`].
    pub fn shown_file(&self) -> Option<&FileInfo> {
        let reading = self.reading_epub();
        let original = reading.and_then(|f| f.converted_from.as_deref());
        self.files
            .iter()
            .find(|f| f.format == Format::Epub && Some(f.content_hash.as_str()) == original)
            .or(reading)
            .or_else(|| {
                Format::ALL
                    .iter()
                    .find_map(|format| self.files.iter().find(|f| f.format == *format))
            })
    }

    pub fn comic_file(&self) -> Option<&FileInfo> {
        self.files.iter().find(|f| f.format.is_comic())
    }

    pub fn comic_hashes(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|f| f.format.is_comic())
            .map(|f| f.content_hash.clone())
            .collect()
    }

    pub fn publisher_epub(&self) -> Option<&FileInfo> {
        self.files
            .iter()
            .find(|f| f.format == Format::Epub && f.converted_from.is_none())
    }

    pub fn converted_original(&self) -> Option<&FileInfo> {
        let from = self
            .files
            .iter()
            .find_map(|f| f.converted_from.as_deref())?;
        self.files
            .iter()
            .find(|f| f.converted_from.is_none() && f.content_hash == from)
    }

    pub fn file_group_hashes(&self) -> Vec<&str> {
        let mut out = Vec::new();
        if let Some(epub) = self.reading_epub() {
            out.push(epub.content_hash.as_str());
            if let Some(from) = epub.converted_from.as_deref() {
                out.push(from);
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordCountReport {
    pub words: u64,
    pub pages: u32,
}
