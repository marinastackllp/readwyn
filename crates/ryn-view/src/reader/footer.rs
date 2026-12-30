use ryn_api::reading_place::share_at;

use ryn_text::text;

use super::blocks::Spot;
use super::folio;
use super::layout::Need;
use super::model::ReaderModel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PagesLeft {
    pub pages: usize,
    pub book: bool,
}

pub fn pages_left_text(left: PagesLeft) -> Option<String> {
    let count = left.pages as u64;
    let shown = ryn_text::group_digits(count);
    match (left.book, left.pages) {
        (true, 0) => None,
        (true, _) => Some(text!(
            "reader-pages-left-book",
            count = count,
            shown = shown
        )),
        (false, 0) => Some(text!("reader-pages-left-chapter-last").to_owned()),
        (false, _) => Some(text!(
            "reader-pages-left-chapter",
            count = count,
            shown = shown
        )),
    }
}

pub fn saved_place_text(saved: bool, page: Option<usize>) -> String {
    match (saved, page) {
        (false, _) => text!("reader-private-nothing-saved").to_owned(),
        (true, Some(page)) => text!("reader-private-saved-page", page = page),
        (true, None) => text!("reader-private-saved-place").to_owned(),
    }
}

/// 0.53 is a little less as an `f32` (0.52999997), so the percent gets a small tolerance before the
/// floor.
pub fn footer_percent(share: f32) -> u64 {
    (f64::from(share) * 100.0 + 1e-4).floor() as u64
}

#[derive(Debug, Clone, PartialEq)]
pub struct BackItem {
    pub place: String,
    pub share: f32,
}

impl BackItem {
    pub fn label(&self) -> String {
        text!("reader-back-to-place", place = self.place.as_str())
    }
}

impl ReaderModel {
    pub fn saved_page(&self) -> Option<usize> {
        let position = self.doc.book.position.as_ref()?;
        let chapter = self.doc.book.chapter_index(&position.chapter)?;
        let at = Spot {
            chapter: u32::try_from(chapter).ok()?,
            offset: position.offset,
            block: position.block,
        };
        self.page_of_spot(&self.page_counts(), at)
    }

    pub fn back_item(&self) -> Option<BackItem> {
        let back = self.place.back_to;
        let at = back.filter(|_| self.place.target().is_none())?;
        let (chapter, offset) = at.text_place();
        let counts = self.page_counts();
        // A chapter is laid out from its start, so a layout that is not complete still gives the
        // exact page of an offset before its end.
        // A search moves the page before the counting ends, and the item would otherwise say a
        // percent.
        let laid_out = self
            .pages
            .layouts
            .get(&chapter)
            .filter(|l| l.has(Need::of(at)))
            .and_then(|l| folio::book_page(&counts, chapter as usize, l.page_of(at)));
        let place = match laid_out {
            Some(page) => text!("reader-find-place-page", page = page),
            None => {
                let percent = self.percent_at(chapter, offset);
                self.place_text(&counts, at, percent as f32)
            }
        };
        Some(BackItem {
            place,
            share: share_at(&self.doc.book.chapter_lengths, chapter, offset),
        })
    }

    pub fn at_first_spread(&self) -> bool {
        self.place.spread.chapter == 0 && self.place.spread.page == 0
    }

    /// The chapter ends at the next entry of the table of contents, as for the time left of the
    /// backend.
    pub fn pages_left(&self) -> Option<PagesLeft> {
        let shown = self.pages()?;
        let here = (self.place.spread.chapter, self.current_offset()?);
        let toc = &self.doc.book.toc;
        let end = if toc.is_empty() {
            Some((here.0 + 1, 0))
        } else {
            toc.iter()
                .map(|e| (e.chapter, e.offset))
                .filter(|p| *p > here)
                .min()
        }
        .filter(|(chapter, _)| (*chapter as usize) < self.doc.book.chapters.len());
        let counts = self.page_counts();
        let last = match end {
            None => folio::total_pages(&counts)?,
            Some((chapter, 0)) => folio::book_page(&counts, chapter as usize, 0)? - 1,
            Some((chapter, offset)) => self.page_of(&counts, chapter, offset - 1)?,
        };
        Some(PagesLeft {
            pages: last.saturating_sub(shown.last),
            book: end.is_none(),
        })
    }

    pub fn footer_end_text(&self, has_back: bool) -> Option<String> {
        if let Some(address) = &self.place.link_address {
            Some(address.clone())
        } else if has_back {
            self.page_line()
        } else if let Some(file) = &self.doc.file {
            Some(file.footer().to_owned())
        } else if self.doc.private {
            Some(saved_place_text(
                self.doc.book.position.is_some(),
                self.saved_page(),
            ))
        } else if self.at_last_spread() || self.listen.bar_shows() {
            None
        } else {
            self.pages_left().and_then(pages_left_text)
        }
    }
}

#[cfg(test)]
#[path = "footer_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "footer_listening_tests.rs"]
mod footer_listening_tests;
