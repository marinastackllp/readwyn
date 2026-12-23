//! A book of a library: its ID, its status, its formats, its row in a list, and its
//! details.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{
    Annotation, ApiError, BookOrigin, BookSection, BookVoice, Bookmark, ComicFacts, MetadataFetch,
    SeriesGroup, SeriesRef, ServiceReview, SpineInfo, Timestamp, comic_direction,
};

/// The identifier of a book inside one library. The calibre importer keeps calibre's
/// book IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BookId(pub u64);

impl fmt::Display for BookId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// The exclusive reading status of a book. A book has at most one status.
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

    /// The shelf name that Goodreads and the calibre plugins use for this status.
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

/// The formats of the book files that the app accepts: EPUB, MOBI (also AZW3, combo files, and
/// PalmDOC: [`Format::from_extension`]), PDF, OEB 1.x packages (a ZIP file with a package file),
/// and the comic archives CBZ, CB7, and CBT. A book in an older format gets a converted EPUB 3 at
/// import ([`Format::converts_on_add`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Format {
    Epub,
    Mobi,
    Pdf,
    /// An OEB 1.x package in a ZIP file.
    Oeb,
    Cbz,
    Cb7,
    Cbt,
}

impl Format {
    /// True if "Add books" converts each file of this format to EPUB 3 on the way in. An EPUB
    /// converts only if it is an EPUB 2, which only the converter tells.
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

    /// True for a comic archive: CBZ, CB7, or CBT.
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

    /// Returns the format for a file extension, ignoring case. `azw`, `azw3`, `prc`, and
    /// `pdb` (PalmDOC) are MOBI containers; `zip` and `oeb` are OEB packages.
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
    /// A status of a newer server reads as `None`: the row shows no status
    /// (`crate::newer`).
    #[serde(default, deserialize_with = "crate::newer::known_or_none")]
    pub status: Option<ReadingStatus>,
    pub shelves: Vec<String>,
    /// The rating in quarter stars, 1 to 20 ([`crate::rating`]).
    pub rating: Option<u8>,
    /// The reading progress, 0 to 100.
    pub percent_read: Option<f32>,
    pub last_read: Option<Timestamp>,
    pub date_added: Timestamp,
    pub languages: Vec<String>,
    /// A format of a newer server is left out: the row shows the formats that this version
    /// knows (`crate::newer`).
    #[serde(deserialize_with = "crate::newer::known_entries")]
    pub formats: Vec<Format>,
    /// The book has a file that the reader opens, so the book screen shows "Read": an EPUB 3
    /// original, a comic (CBZ, CB7, CBT) for the page reader, or the converted EPUB 3 of its
    /// file group.
    #[serde(default)]
    pub readable: bool,
    /// The cover image file. The UI only draws it.
    pub cover_path: Option<PathBuf>,
    /// A small copy of the cover, sized for the screen that shows it. `list_books` sets
    /// one for the library grid and the lists: it covers a 320 x 480 pixel box. `book`
    /// sets one for the book screen: it covers a 580 x 870 pixel box. A cover less than
    /// 1.5 times the box is its own thumbnail.
    #[serde(default)]
    pub thumb_path: Option<PathBuf>,
    /// The number of highlights. A highlight with a note counts too.
    #[serde(default)]
    pub highlights: u32,
    /// The number of highlights that have a note.
    #[serde(default)]
    pub notes: u32,
    /// The book has a review of the user with words in it.
    #[serde(default)]
    pub reviewed: bool,
    /// The series that this row stands for, in a list with [`crate::BookQuery::group_series`]. The
    /// other fields are those of the book that gives the series its place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series_group: Option<Box<SeriesGroup>>,
}

impl BookRow {
    /// The books that this row stands for: the books of its series, or its own book.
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

/// The rows of the books of a list, in its order: each row, and for a row of a series the
/// rows of its books.
pub fn book_rows(rows: &[BookRow]) -> impl Iterator<Item = &BookRow> {
    rows.iter().flat_map(|row| match &row.series_group {
        Some(group) => group.rows.as_slice(),
        None => std::slice::from_ref(row),
    })
}

/// [`book_rows`] that can change the rows. It allocates nothing: a list of 10,000 rows
/// is read after each change of the library.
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
    /// True for a book that is started and not finished.
    pub fn in_progress(&self) -> bool {
        started(self.percent_read)
    }

    /// True for a book with the status Read, or read to its end.
    pub fn is_finished(&self) -> bool {
        self.status == Some(ReadingStatus::Read) || self.percent_read.is_some_and(|p| p >= 100.0)
    }

    /// True for a progress of 100 %: the book is read to its end. Its main button is "Read
    /// again", and the reader opens it at its start.
    pub fn read_to_end(&self) -> bool {
        read_to_end(self.percent_read)
    }

    /// The strip of the book under its cover in the grid. A book without a status shows the
    /// Reading fill if it has progress, else nothing ([`CoverStrip::Blank`]). Reading and
    /// Did not finish without progress show [`StripFill::Stub`].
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

/// The strip under a cover of the library grid (`Library.dc.html`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CoverStrip {
    /// Nothing shows. The strip keeps its slot, so that the titles of a row align.
    Blank,
    /// The empty track of a book To read.
    Track,
    /// The dot at the start of the track of a book Next up.
    NextDot,
    /// The fill of a book that the user reads.
    Reading(StripFill),
    /// The full track of a book Read.
    Finished,
    /// The fill of a book Did not finish.
    Stopped(StripFill),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StripFill {
    Percent(f32),
    /// The book has no progress. A short fill keeps it apart from an empty track.
    Stub,
}

fn started(percent: Option<f32>) -> bool {
    percent.is_some_and(|p| p > 0.0 && p < 100.0)
}

fn read_to_end(percent: Option<f32>) -> bool {
    percent.is_some_and(|p| p >= 100.0)
}

/// The main button of a book: on the book screen and in the panel of a book of the 3D
/// library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimaryAction {
    /// The reader, from the start.
    Read,
    /// The reader, for a book that is started and not finished.
    ContinueReading,
    /// The reader, from the start, for a book read to its end (100 %): "Read again".
    ReadAgain,
    /// The reader, reading privately: a Guest device saves nothing.
    ReadPrivately,
    /// The book file in another app: the book has no EPUB.
    Open,
}

impl PrimaryAction {
    /// The main button of a book that is `readable` (it has an EPUB), at `percent` read,
    /// on a device that can save reading data (`can_save`) or not (a Guest device).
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

/// One read of a book. A book has a history of reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadRecord {
    pub number: u32,
    pub started: Option<Timestamp>,
    pub finished: Option<Timestamp>,
    pub outcome: ReadOutcome,
    /// The rating of a finished read in quarter stars, 1 to 20: the rating of the book when
    /// the read finished, or a later rating while the book stays finished. `None` for a
    /// read that is not finished, or that finished without a rating.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileInfo {
    pub format: Format,
    pub path: PathBuf,
    /// The SHA-256 hash of the file content, in hex.
    pub content_hash: String,
    pub size: u64,
    pub original_name: Option<String>,
    /// For the converted EPUB 3 of a file group: the content hash of the original file
    /// that it was made from. `None` for an original file.
    #[serde(default)]
    pub converted_from: Option<String>,
    /// When the file joined the book: the time of the record that added the original
    /// file, or of the conversion that made the converted EPUB 3. An original always joins
    /// after the originals that the book has: if the clock of the computer went back, its
    /// time is 1 ms after the latest of them, and a merge can put the original whose place
    /// the kept book reads 1 ms before the others.
    #[serde(default)]
    pub added: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BookDetail {
    pub row: BookRow,
    pub description: Option<String>,
    pub publisher: Option<String>,
    /// The publication date as `YYYY-MM-DD`, `YYYY-MM`, or `YYYY`, or `None` if it is
    /// unknown.
    pub pubdate: Option<String>,
    pub identifiers: BTreeMap<String, String>,
    pub genres: Vec<String>,
    pub tags: Vec<String>,
    pub page_count: Option<u32>,
    /// True if the page count is the estimate from the word count.
    #[serde(default)]
    pub page_count_estimated: bool,
    pub word_count: Option<u64>,
    pub time_spent_seconds: Option<u64>,
    pub rest_of_book_estimate_seconds: Option<u64>,
    pub review: Option<String>,
    pub reads: Vec<ReadRecord>,
    /// Highlights and notes, in reading order.
    pub annotations: Vec<Annotation>,
    /// The bookmarks, oldest first. The kept details of a book that is available offline hold
    /// them too.
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    /// A file of a format of a newer server is left out: the book screen shows the files
    /// that this version knows (`crate::newer`).
    #[serde(deserialize_with = "crate::newer::known_entries")]
    pub files: Vec<FileInfo>,
    /// Other fields, for example calibre custom columns that have no native field.
    pub extra: BTreeMap<String, String>,
    /// The voice of the speech of a looked-up term in this book.
    #[serde(default)]
    pub voice: BookVoice,
    /// The review contains spoilers. A reading-service sync sends the flag with the
    /// review.
    #[serde(default)]
    pub review_spoilers: bool,
    /// The review of the book on each reading service that has one, with the date of its
    /// last change there.
    #[serde(default)]
    pub service_reviews: Vec<ServiceReview>,
    /// The progress of the book on each reading service that has a sync of it: whether the
    /// app can send it, and the last progress sent.
    #[serde(default)]
    pub service_progress: Vec<crate::ServiceProgress>,
    #[serde(default)]
    pub word_count_at: Option<Timestamp>,
    /// The last metadata fetch that changed the book.
    #[serde(default)]
    pub metadata_fetched: Option<MetadataFetch>,
    #[serde(default)]
    pub origin: BookOrigin,
    /// The time to read the rest of the book. An ebook counts its words
    /// ([`crate::reading_time::book_time_left`]). A comic counts its pages
    /// ([`crate::reading_time::comic_time_left`]). `None` for a finished book.
    #[serde(default)]
    pub time_left_seconds: Option<u64>,
    /// The section of the book in the 3D library: the genre of the rules, and the genre
    /// that the owner chose.
    #[serde(default)]
    pub section: BookSection,
    /// The facts of a comic for the book screen: its pages, its reading direction, and the
    /// page where the page reader opens (the page of the reading place). `None` for an ebook.
    #[serde(default)]
    pub comic: Option<ComicFacts>,
    /// The spine image that the 3D library shows for the book: a chosen spine, else the
    /// spine of the book file. `None`: the spine comes from the cover (the module doc of
    /// `spines` of `ryn-spines`).
    #[serde(default)]
    pub spine: Option<SpineInfo>,
    /// The book file has a spine image: Edit details offers "Use the spine in the book
    /// file".
    #[serde(default)]
    pub file_spine: bool,
    /// The reading file of the book ([`BookDetail::reading_epub`]) has a recorded narration that
    /// plays (EPUB 3 media overlays). Listen plays it, unless the user chose a voice for the book
    /// that is ready, and "Listen" of the menu of the book says "Narration · From the book"
    /// (`BookMenu.dc.html`).
    #[serde(default)]
    pub narrated: bool,
}

impl BookDetail {
    /// The book as a Guest Mac gets it: without the reading values of the owner (the
    /// status, the progress, the last-read time, the rating, the review, the reads, the
    /// time read, and the place in a comic). The rule for each such type:
    /// `docs/information/server.md`, "What a level can see and do".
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

    /// True if the book is a comic: it has a comic archive. A comic has no text: no
    /// highlights, no word count, and no copy for offline reading.
    pub fn is_comic(&self) -> bool {
        comic_direction(self).is_some()
    }

    /// The pages that the reading place counts in: for a comic, the pages of its archive; for
    /// an ebook, the page count of the book.
    pub fn reading_pages(&self) -> Option<u32> {
        match &self.comic {
            Some(comic) => Some(comic.pages),
            None => self.page_count,
        }
    }

    /// The time left in the book: the reading time left, or the estimate of the rest of
    /// the book. A finished book has no time left.
    pub fn seconds_left(&self) -> Option<u64> {
        if self.row.is_finished() {
            return None;
        }
        self.time_left_seconds
            .or(self.rest_of_book_estimate_seconds)
    }

    /// The EPUB that the reader opens and that "Send to device" sends: the reading file of
    /// the original that joined the book first. The reading file of an original is its
    /// converted EPUB 3, else the original itself if it is an EPUB. A later format never
    /// moves the reader to another file, because the reading place and the highlights belong
    /// to the chapters of the file that it reads. Of two originals of one time, the first in
    /// the order of `files` wins.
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

    /// The file that the reader opens: the archive of a comic, else [`Self::reading_epub`].
    pub fn reader_file(&self) -> Option<&FileInfo> {
        self.comic_file().or_else(|| self.reading_epub())
    }

    /// The original of [`Self::reader_file`]: that file, or the file that it was made from.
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

    /// The file that another app opens and that the file manager shows: the first file in the
    /// order of [`Format::ALL`].
    pub fn shown_file(&self) -> Option<&FileInfo> {
        Format::ALL
            .iter()
            .find_map(|format| self.files.iter().find(|f| f.format == *format))
    }

    /// The comic archive of the book: its first file in a comic format.
    pub fn comic_file(&self) -> Option<&FileInfo> {
        self.files.iter().find(|f| f.format.is_comic())
    }

    /// The content hashes of the comic archives of the book.
    pub fn comic_hashes(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|f| f.format.is_comic())
            .map(|f| f.content_hash.clone())
            .collect()
    }

    /// The first EPUB file of the publisher: an EPUB that Readwyn did not make. A
    /// converted EPUB 3 does not count, because Readwyn made it and its metadata is not the
    /// publisher's. The tab Accessibility reads its metadata.
    pub fn publisher_epub(&self) -> Option<&FileInfo> {
        self.files
            .iter()
            .find(|f| f.format == Format::Epub && f.converted_from.is_none())
    }

    /// The original file that the converted EPUB 3 was made from, if the book has one.
    pub fn converted_original(&self) -> Option<&FileInfo> {
        let from = self
            .files
            .iter()
            .find_map(|f| f.converted_from.as_deref())?;
        self.files
            .iter()
            .find(|f| f.converted_from.is_none() && f.content_hash == from)
    }

    /// The content hashes of the reading EPUB and of the original that it was made from.
    /// A highlight anchor made in one of these files is valid in the other.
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
