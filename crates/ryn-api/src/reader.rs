use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, ComicBook, LibraryId, Timestamp, TocEntry};

/// `chapter` is the path inside the EPUB. `offset` counts the characters of the canonical text of
/// the chapter.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReadingPosition {
    pub chapter: String,
    pub offset: u32,
    /// 0: `offset` alone gives the place. Pictures, rules, and empty lines have no offset of their
    /// own: 1 is the first after a text, and [`Self::TEXT_AFTER_BLOCKS`] is the text after them.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub block: u32,
}

fn is_zero(block: &u32) -> bool {
    *block == 0
}

impl ReadingPosition {
    pub const TEXT_AFTER_BLOCKS: u32 = u32::MAX;

    pub fn new(chapter: String, offset: u32) -> ReadingPosition {
        ReadingPosition {
            chapter,
            offset,
            block: 0,
        }
    }

    pub fn is_start_of_chapter(&self) -> bool {
        self.offset == 0 && self.block <= 1
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub position: ReadingPosition,
    pub title: Option<String>,
    pub text: String,
    pub created: Timestamp,
}

/// The most page starts of one [`PageStarts`] over all its chapters, and the most chapters.
pub const MAX_PAGE_STARTS: usize = 200_000;

/// The lengths and the offsets count characters of the canonical text of a chapter.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PageStarts {
    #[serde(default)]
    pub paths: Vec<String>,
    pub lengths: Vec<u32>,
    pub chapters: Vec<Option<Vec<u32>>>,
}

impl PageStarts {
    pub fn is_valid(&self) -> bool {
        let starts: usize = self.chapters.iter().flatten().map(Vec::len).sum();
        self.chapters.len() == self.lengths.len()
            && (self.paths.is_empty() || self.paths.len() == self.lengths.len())
            && self.lengths.len() <= MAX_PAGE_STARTS
            && starts <= MAX_PAGE_STARTS
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookMatch {
    pub chapter: u32,
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchContext {
    pub before: String,
    pub text: String,
    pub after: String,
    pub chapter_title: Option<String>,
    pub percent: f32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BookSearch {
    pub query: String,
    pub matches: Vec<BookMatch>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReaderBook {
    pub book: BookId,
    pub title: String,
    pub chapters: Vec<String>,
    /// The offset of the end of each chapter, after its text and the pictures behind its text.
    pub chapter_lengths: Vec<u32>,
    pub toc: Vec<TocEntry>,
    pub position: Option<ReadingPosition>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    /// Only for the name of the maker: a Tolino that Kobo made is an `AndroidTolino` here.
    #[serde(default)]
    pub opened_from_device: Option<crate::DeviceKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FileId(pub u64);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FileContent {
    Book(ReaderBook),
    Comic(ComicBook),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpenFile {
    pub id: FileId,
    /// "Add" adds this copy: it stays also after the disk with the file goes.
    pub copy: PathBuf,
    pub content: FileContent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FileOpening {
    InLibrary { library: LibraryId, book: BookId },
    Outside(Box<OpenFile>),
    AlreadyOpen(FileId),
}

impl ReaderBook {
    fn reading_order(&self, position: &ReadingPosition) -> (usize, u32, u32) {
        let chapter = self
            .chapters
            .iter()
            .position(|c| *c == position.chapter)
            .unwrap_or(self.chapters.len());
        (chapter, position.offset, position.block)
    }

    pub fn set_bookmarks(&mut self, mut bookmarks: Vec<Bookmark>) {
        bookmarks.sort_by_key(|b| (self.reading_order(&b.position), b.created));
        self.bookmarks = bookmarks;
    }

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
