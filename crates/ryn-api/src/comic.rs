//! Comics: the page list of a comic archive, its reading direction, and the comic that
//! the page reader opens (`docs/reading/comics.md`).

use serde::{Deserialize, Serialize};

use crate::{BookDetail, BookId, Bookmark, Format, ReadingPosition, SeriesRef};

/// The extra field that records a comic that reads from right to left, with the value
/// [`RIGHT_TO_LEFT`]. The import writes it from `ComicInfo.xml`. A comic without it reads
/// from left to right.
pub const DIRECTION_KEY: &str = "comic:direction";
/// The value of [`DIRECTION_KEY`] for a comic that reads from right to left.
pub const RIGHT_TO_LEFT: &str = "right-to-left";

/// The reading direction of a book if it is a comic: right to left if the import found
/// it in `ComicInfo.xml`, else left to right. `None` for an ebook.
pub fn comic_direction(detail: &BookDetail) -> Option<ReadingDirection> {
    if let Some(facts) = &detail.comic {
        return Some(facts.direction);
    }
    if BookKind::of(&detail.row.formats) != BookKind::Comic {
        return None;
    }
    Some(
        if detail.extra.get(DIRECTION_KEY).map(String::as_str) == Some(RIGHT_TO_LEFT) {
            ReadingDirection::RightToLeft
        } else {
            ReadingDirection::LeftToRight
        },
    )
}

/// The kind of a book for the library filter: an ebook or a comic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookKind {
    /// A book in a text format: EPUB, MOBI, PDF, or OEB.
    Ebook,
    /// A comic archive: CBZ, CB7, or CBT.
    Comic,
}

impl BookKind {
    pub const ALL: [BookKind; 2] = [BookKind::Comic, BookKind::Ebook];

    /// The value of the kind in a facet: "comic" or "ebook".
    pub fn value(self) -> &'static str {
        match self {
            BookKind::Comic => "comic",
            BookKind::Ebook => "ebook",
        }
    }

    pub fn from_value(value: &str) -> Option<BookKind> {
        BookKind::ALL.into_iter().find(|kind| kind.value() == value)
    }

    /// The label of the filter: "Comics" or "Ebooks".
    pub fn label(self) -> &'static str {
        match self {
            BookKind::Ebook => ryn_text::text!("book-kind-ebooks"),
            BookKind::Comic => ryn_text::text!("book-kind-comics"),
        }
    }

    /// The kind of a book with these formats: a comic if one of them is a comic archive.
    pub fn of(formats: &[Format]) -> BookKind {
        if formats.iter().any(|f| f.is_comic()) {
            BookKind::Comic
        } else {
            BookKind::Ebook
        }
    }
}

/// The direction in which the pages of a comic turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadingDirection {
    /// The next page is at the right: the usual direction.
    #[default]
    LeftToRight,
    /// The next page is at the left: a manga (`ComicInfo.xml` `Manga` is
    /// `YesAndRightToLeft`).
    RightToLeft,
}

/// One page of a comic, in reading order.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ComicPage {
    /// The path of the image in the archive, for example `Issue 1/page10.jpg`.
    pub name: String,
    /// The size of the image in pixels. 0 if the image does not give its size: the page
    /// is corrupt.
    pub width: u32,
    pub height: u32,
    /// The page is a double-page spread: the image is wider than it is high, or
    /// `ComicInfo.xml` marks it as a double page. A spread always shows alone.
    pub spread: bool,
}

impl ComicPage {
    /// True if the image gave no size: the reader shows a placeholder.
    pub fn is_corrupt(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    /// The file name of the page without its folders, for the placeholder.
    pub fn file_name(&self) -> &str {
        self.name.rsplit('/').next().unwrap_or(&self.name)
    }
}

/// A comic that the page reader opens: its pages in reading order, the reading direction,
/// the stored reading position, and the bookmarks.
///
/// The reading position of a comic names the page: `chapter` is the page's name in the
/// archive and `offset` its index in reading order. The reader finds the page by its
/// name, else by its index.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComicBook {
    pub book: BookId,
    pub title: String,
    pub pages: Vec<ComicPage>,
    pub direction: ReadingDirection,
    pub position: Option<ReadingPosition>,
    /// The series and the number, for the middle of the top bar.
    #[serde(default)]
    pub series: Option<SeriesRef>,
    /// The bookmarks of the comic, in page order.
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
}

impl ComicBook {
    /// The position of `page`, if the backend does not have it yet (`saved`). The first page
    /// is no reading.
    pub fn position_to_save(
        &self,
        page: usize,
        saved: Option<&ReadingPosition>,
    ) -> Option<ReadingPosition> {
        let position = self.position_of(page);
        (saved != Some(&position) && !(saved.is_none() && page == 0)).then_some(position)
    }

    /// The index of the page of `position`: by its name, else by its index, else 0.
    pub fn page_of(&self, position: Option<&ReadingPosition>) -> usize {
        let Some(position) = position else {
            return 0;
        };
        self.pages
            .iter()
            .position(|p| p.name == position.chapter)
            .unwrap_or(position.offset as usize)
            .min(self.pages.len().saturating_sub(1))
    }

    pub fn position_of(&self, index: usize) -> ReadingPosition {
        ReadingPosition {
            chapter: self
                .pages
                .get(index)
                .map(|p| p.name.clone())
                .unwrap_or_default(),
            offset: index as u32,
        }
    }

    /// The index of the page of a bookmark: by its name, else by its index. `None` for a
    /// page that the comic does not have: a merge of duplicates or a new file of the book
    /// can leave one.
    pub fn marked_page(&self, position: &ReadingPosition) -> Option<usize> {
        self.pages
            .iter()
            .position(|p| p.name == position.chapter)
            .or_else(|| {
                let index = position.offset as usize;
                (index < self.pages.len()).then_some(index)
            })
    }

    /// Keeps `bookmarks` as the bookmarks of the comic, in page order. Of two bookmarks of
    /// one page, the older comes first. A bookmark without a page comes last.
    pub fn set_bookmarks(&mut self, mut bookmarks: Vec<Bookmark>) {
        bookmarks.sort_by_key(|b| {
            let page = self.marked_page(&b.position).unwrap_or(self.pages.len());
            (page, b.created)
        });
        self.bookmarks = bookmarks;
    }

    /// Adds `bookmark` at its place in page order.
    pub fn add_bookmark(&mut self, bookmark: Bookmark) {
        let mut bookmarks = std::mem::take(&mut self.bookmarks);
        bookmarks.push(bookmark);
        self.set_bookmarks(bookmarks);
    }

    pub fn bookmarks_on(&self, spread: Spread) -> impl Iterator<Item = &Bookmark> {
        self.bookmarks.iter().filter(move |b| {
            self.marked_page(&b.position)
                .is_some_and(|page| spread.contains(page))
        })
    }
}

/// The facts of a comic for the book screen (`BookDetail::comic`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComicFacts {
    pub pages: u32,
    /// The page of the reading place, from 1: the page where the reader opens.
    pub page: u32,
    pub direction: ReadingDirection,
}

/// The progress of a comic at page `index` of `pages`, in whole percent: the share of the
/// pages before it. The first page is 0 percent and the last page is 100 percent. `None`
/// for a comic without pages.
pub fn comic_percent(index: usize, pages: usize) -> Option<f32> {
    if pages == 0 {
        return None;
    }
    if index == 0 {
        return Some(0.0);
    }
    if index + 1 >= pages {
        return Some(100.0);
    }
    Some(((index * 100) / pages) as f32)
}

/// The index of the page where the reader opens a comic: the page of the stored position,
/// unless the progress of the book differs from the progress of that page (a device sync,
/// or "Set" in the Details tab): then the page of the progress.
pub fn place_page(
    pages: &[ComicPage],
    position: Option<&ReadingPosition>,
    percent: Option<f32>,
) -> usize {
    let last = pages.len().saturating_sub(1);
    let stored = position.map(|p| {
        pages
            .iter()
            .position(|page| page.name == p.chapter)
            .unwrap_or(p.offset as usize)
            .min(last)
    });
    match (stored, percent) {
        (Some(page), Some(percent)) if comic_percent(page, pages.len()) == Some(percent) => page,
        (_, Some(percent)) => {
            ((percent as f64 / 100.0 * pages.len() as f64).floor() as usize).min(last)
        }
        (Some(page), None) => page,
        (None, None) => 0,
    }
}

/// The pages that show together in the page reader, in reading order: one page, or two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Spread {
    pub first: usize,
    pub last: usize,
}

impl Spread {
    pub fn pages(self) -> std::ops::RangeInclusive<usize> {
        self.first..=self.last
    }

    pub fn contains(self, page: usize) -> bool {
        self.pages().contains(&page)
    }
}

/// The spreads of a comic. With one page, each page is a spread. With two pages, the
/// first page (the cover) shows alone, a double-page spread shows alone, and the other
/// pages show in pairs. A page that has no partner before a double-page spread or at
/// the end shows alone. The reader stores the last page of its spread as the place.
pub fn spreads(pages: &[ComicPage], two: bool) -> Vec<Spread> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < pages.len() {
        let pair =
            two && i > 0 && !pages[i].spread && pages.get(i + 1).is_some_and(|next| !next.spread);
        let last = if pair { i + 1 } else { i };
        out.push(Spread { first: i, last });
        i = last + 1;
    }
    out
}

pub fn spread_of(spreads: &[Spread], page: usize) -> usize {
    spreads
        .iter()
        .position(|s| s.contains(page))
        .unwrap_or(spreads.len().saturating_sub(1))
}

/// The page at a share `x` (0 to 1 from the left) of the progress track: from the left,
/// or from the right in a comic that reads from right to left.
pub fn page_at_share(x: f32, pages: usize, direction: ReadingDirection) -> usize {
    let share = match direction {
        ReadingDirection::LeftToRight => x,
        ReadingDirection::RightToLeft => 1.0 - x,
    }
    .clamp(0.0, 1.0);
    ((share * pages as f32) as usize).min(pages.saturating_sub(1))
}

#[cfg(test)]
#[path = "comic_tests.rs"]
mod tests;
