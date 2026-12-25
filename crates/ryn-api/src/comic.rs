use serde::{Deserialize, Serialize};

use crate::{BookDetail, BookId, Bookmark, Format, ReadingPosition, SeriesRef};

pub const DIRECTION_KEY: &str = "comic:direction";
pub const RIGHT_TO_LEFT: &str = "right-to-left";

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookKind {
    Ebook,
    Comic,
}

impl BookKind {
    pub const ALL: [BookKind; 2] = [BookKind::Comic, BookKind::Ebook];

    pub fn value(self) -> &'static str {
        match self {
            BookKind::Comic => "comic",
            BookKind::Ebook => "ebook",
        }
    }

    pub fn from_value(value: &str) -> Option<BookKind> {
        BookKind::ALL.into_iter().find(|kind| kind.value() == value)
    }

    pub fn label(self) -> &'static str {
        match self {
            BookKind::Ebook => ryn_text::text!("book-kind-ebooks"),
            BookKind::Comic => ryn_text::text!("book-kind-comics"),
        }
    }

    pub fn of(formats: &[Format]) -> BookKind {
        if formats.iter().any(|f| f.is_comic()) {
            BookKind::Comic
        } else {
            BookKind::Ebook
        }
    }

    pub fn mix(one: &[Format], other: &[Format]) -> bool {
        let comic = |formats: &[Format]| formats.iter().any(|f| f.is_comic());
        let text = |formats: &[Format]| formats.iter().any(|f| !f.is_comic());
        comic(one) && text(other) || text(one) && comic(other)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadingDirection {
    #[default]
    LeftToRight,
    RightToLeft,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ComicPage {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub spread: bool,
}

impl ComicPage {
    pub fn is_corrupt(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub fn file_name(&self) -> &str {
        self.name.rsplit('/').next().unwrap_or(&self.name)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComicBook {
    pub book: BookId,
    pub title: String,
    pub pages: Vec<ComicPage>,
    pub direction: ReadingDirection,
    pub position: Option<ReadingPosition>,
    #[serde(default)]
    pub series: Option<SeriesRef>,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
}

impl ComicBook {
    pub fn position_to_save(
        &self,
        page: usize,
        saved: Option<&ReadingPosition>,
    ) -> Option<ReadingPosition> {
        let position = self.position_of(page);
        (saved != Some(&position) && !(saved.is_none() && page == 0)).then_some(position)
    }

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

    pub fn marked_page(&self, position: &ReadingPosition) -> Option<usize> {
        self.pages
            .iter()
            .position(|p| p.name == position.chapter)
            .or_else(|| {
                let index = position.offset as usize;
                (index < self.pages.len()).then_some(index)
            })
    }

    pub fn set_bookmarks(&mut self, mut bookmarks: Vec<Bookmark>) {
        bookmarks.sort_by_key(|b| {
            let page = self.marked_page(&b.position).unwrap_or(self.pages.len());
            (page, b.created)
        });
        self.bookmarks = bookmarks;
    }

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComicFacts {
    pub pages: u32,
    /// From 1.
    pub page: u32,
    pub direction: ReadingDirection,
}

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

/// If the progress is not the one of the stored page, a device sync or "Set" in the Details tab
/// moved it: the progress wins.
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
