//! The book that the reader opens: its position, its bookmarks, its text search, and a
//! book file outside every library.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, ComicBook, LibraryId, Timestamp, TocEntry};

/// A position in a book: a chapter (its path inside the EPUB) and a character offset in
/// the chapter's canonical text, as in [`crate::AnnotationAnchor`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReadingPosition {
    pub chapter: String,
    pub offset: u32,
}

/// A place that the reader marked in a book. The position is a place as the reader stores
/// its reading position, so it survives a new font, size, or window. `title` and `text`
/// are what the list of bookmarks shows, as they were when the reader set the bookmark.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub position: ReadingPosition,
    /// The path of the chapter ("Book II · Chapter XX"). `None` before the first entry of
    /// the table of contents.
    pub title: Option<String>,
    /// The start of the text at the place. Empty for a place without text after it.
    pub text: String,
    pub created: Timestamp,
}

/// The most page starts of one [`PageStarts`], over all its chapters, and the most
/// chapters. A larger value is refused (`docs/security.md`).
pub const MAX_PAGE_STARTS: usize = 200_000;

/// The pages of the last layout of the reader for a book: the length of each chapter (in
/// characters of its canonical text), and for each chapter that the reader counted, the
/// offset where each of its pages starts. The Highlights tab of a book gives the page of a
/// highlight from them while the reader has not shown the book in this session: the
/// estimate from the place in the book can give another page than the reader
/// (`docs/ui/accessibility.md`, "The robots").
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PageStarts {
    pub lengths: Vec<u32>,
    /// One entry for each chapter, in spine order: the offsets where its pages start, or
    /// `None` for a chapter that the reader did not count.
    pub chapters: Vec<Option<Vec<u32>>>,
}

impl PageStarts {
    /// True if the starts fit the limits ([`MAX_PAGE_STARTS`]) and have one entry for each
    /// chapter length.
    pub fn is_valid(&self) -> bool {
        let starts: usize = self.chapters.iter().flatten().map(Vec::len).sum();
        self.chapters.len() == self.lengths.len()
            && self.lengths.len() <= MAX_PAGE_STARTS
            && starts <= MAX_PAGE_STARTS
    }
}

/// One match of a text search in a book. `docs/reading/search.md` gives the rules of a match.
///
/// The answer of a search ([`BookSearch`]) holds the place of each match only: these 12
/// bytes. The count, the position "12 of 37", ⌘G and ⇧⌘G, and the marks on the page use
/// these places. The context of a row ([`MatchContext`]) comes from a second call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookMatch {
    /// The chapter index in spine order.
    pub chapter: u32,
    /// The canonical-text offsets of the match in the chapter.
    pub start: u32,
    pub end: u32,
}

/// The context of a match: one row of the find bar's result list. It comes from a second
/// call, only for the rows that the list shows (`ryn_view::reader::find::CHUNK`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchContext {
    /// About 40 characters of the text before the match, with "…" at a cut.
    pub before: String,
    /// The text of the match as the book has it.
    pub text: String,
    /// About 40 characters of the text after the match, with "…" at a cut.
    pub after: String,
    /// The title of the table-of-contents entry that holds the match, if the book has one.
    pub chapter_title: Option<String>,
    /// The position of the match in the book's text, 0 to 100.
    pub percent: f32,
}

/// The matches of a query in one book, in reading order.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BookSearch {
    pub query: String,
    pub matches: Vec<BookMatch>,
}

/// A book that the reader opens: its chapters in reading order, its table of contents,
/// and the stored reading position.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReaderBook {
    pub book: BookId,
    pub title: String,
    /// The chapter paths in spine order.
    pub chapters: Vec<String>,
    /// The canonical-text length of each chapter, in spine order.
    pub chapter_lengths: Vec<u32>,
    pub toc: Vec<TocEntry>,
    pub position: Option<ReadingPosition>,
    /// The first language of the book, as the book stores it ("eng", "en-GB"). The
    /// reader hyphenates in it.
    #[serde(default)]
    pub language: Option<String>,
    /// The bookmarks of the book, in reading order: only the book knows the order of its
    /// chapters.
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    /// The kind of the device whose sync gave `position`: the progress of a sync of a Kobo
    /// or a Kindle was later than the place of the reader, or the book had no place. The
    /// reader then says "Opened at your place from Kindle." or "Opened at your place from
    /// Kobo." (`ReaderOpenedDevicePlace.dc.html`). `None` if the book opens at the place of
    /// the reader, at its start, or at a progress without a device.
    #[serde(default)]
    pub opened_from_device: Option<crate::DeviceKind>,
}

/// A book file outside every library, open in the reader. The number holds for one open:
/// it is no book of a library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FileId(pub u64);

/// What the reader shows of a file: a book, or a comic in the page reader.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FileContent {
    Book(ReaderBook),
    Comic(ComicBook),
}

/// A book file outside every library, open in the reader. No library holds a record of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpenFile {
    pub id: FileId,
    /// The copy of the file in the cache folder, under the name of the file. "Add" adds this
    /// copy: the reader read its bytes, and it stays also after the disk with the file goes.
    pub copy: PathBuf,
    pub content: FileContent,
}

/// What [`crate::calls::ReaderCalls::open_file`] found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FileOpening {
    /// A library has that exact file: the reader opens this book.
    InLibrary { library: LibraryId, book: BookId },
    /// No library has it: the file is open.
    Outside(Box<OpenFile>),
    /// No library has it, and the reader has the same bytes open already.
    AlreadyOpen(FileId),
}

impl ReaderBook {
    /// The place of `position` in reading order. A chapter that the book does not have
    /// comes after every chapter of the book.
    fn reading_order(&self, position: &ReadingPosition) -> (usize, u32) {
        let chapter = self
            .chapters
            .iter()
            .position(|c| *c == position.chapter)
            .unwrap_or(self.chapters.len());
        (chapter, position.offset)
    }

    /// Keeps `bookmarks` as the bookmarks of the book, in reading order. Of two bookmarks
    /// at one place, the older comes first.
    pub fn set_bookmarks(&mut self, mut bookmarks: Vec<Bookmark>) {
        bookmarks.sort_by_key(|b| (self.reading_order(&b.position), b.created));
        self.bookmarks = bookmarks;
    }

    /// Adds `bookmark` at its place in reading order.
    pub fn add_bookmark(&mut self, bookmark: Bookmark) {
        let mut bookmarks = std::mem::take(&mut self.bookmarks);
        bookmarks.push(bookmark);
        self.set_bookmarks(bookmarks);
    }
}

impl ReaderBook {
    pub fn chapter_index(&self, path: &str) -> Option<usize> {
        self.chapters.iter().position(|c| c == path)
    }
}
