//! The text of the footer of the reader: the pages left in the chapter, the saved place of
//! private reading, and the text at the right end of the line. The page reader of a comic
//! shows the same saved place.

use ryn_api::reading_place::share_at;

use ryn_text::text;

use super::folio;
use super::model::ReaderModel;

/// The pages left in the chapter, from the pages on screen to the next entry of the table
/// of contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PagesLeft {
    /// The pages after the pages on screen that hold text of the chapter.
    pub pages: usize,
    /// The chapter runs to the end of the book: after the last entry of the table of
    /// contents, or in a book whose table of contents has one entry.
    pub book: bool,
}

/// The pages left for the right of the footer: "12 pages left in chapter", "Last page in
/// chapter", or "340 pages left in book" for a chapter that runs to the end of the book.
/// `None` on the last pages of the book.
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

/// The saved place of private reading: "Your saved place stays at p. 196". Until the page
/// of the stored position is known: "Your saved place stays where it was". A book with no
/// stored position: "Nothing is saved".
pub fn saved_place_text(saved: bool, page: Option<usize>) -> String {
    match (saved, page) {
        (false, _) => text!("reader-private-nothing-saved").to_owned(),
        (true, Some(page)) => text!("reader-private-saved-page", page = page),
        (true, None) => text!("reader-private-saved-place").to_owned(),
    }
}

/// The progress in whole percent of `share` of the book, as the footer shows it: the
/// whole percent of the place, as `ryn_api::reading_place::percent_at` gives it. The share
/// is an `f32`, and a whole percent such as 0.53 is a little less as an `f32`
/// (0.52999997), so the percent gets a small tolerance before it is floored.
pub fn footer_percent(share: f32) -> u64 {
    (f64::from(share) * 100.0 + 1e-4).floor() as u64
}

/// The item "Back to …" of the footer, while the place before a search or a jump is kept.
#[derive(Debug, Clone, PartialEq)]
pub struct BackItem {
    /// The kept place: its page in the book, or its percent.
    pub place: String,
    /// The share of the book before the kept place: the mark on the track (`.was`).
    pub share: f32,
}

impl BackItem {
    /// The label of the button: "Back to p. 196".
    pub fn label(&self) -> String {
        text!("reader-back-to-place", place = self.place.as_str())
    }
}

impl ReaderModel {
    /// The page in the book of the stored position, for private reading: exact if its
    /// chapter is laid out or the counting kept its page starts, else estimated from the
    /// page counts (`ReaderModel::page_of`).
    pub fn saved_page(&self) -> Option<usize> {
        let position = self.doc.book.position.as_ref()?;
        let chapter = self.doc.book.chapter_index(&position.chapter)?;
        self.page_of(
            &self.page_counts(),
            u32::try_from(chapter).ok()?,
            position.offset,
        )
    }

    /// The item "Back to …": while a place is kept (`ReaderPlace::back_to`), once none waits to
    /// be found. The place is its page in the book, exact if its chapter is laid out and
    /// else estimated, or its percent until the pages before it are counted: the item does
    /// not say a page and then a percent for the same place when the layout of its chapter
    /// goes.
    pub fn back_item(&self) -> Option<BackItem> {
        let (chapter, offset) = self.place.back_to.filter(|_| self.place.target.is_none())?;
        let counts = self.page_counts();
        // The pages of a chapter are laid out from its start: a layout that is not complete
        // yet still gives the exact page of an offset before its end. A search moves the
        // page before the counting ends, and the item would otherwise say a percent.
        let laid_out = self
            .pages
            .layouts
            .get(&chapter)
            .filter(|l| l.pages.last().is_some_and(|p| p.end > offset))
            .and_then(|l| folio::book_page(&counts, chapter as usize, l.page_for_offset(offset)));
        // A search jump drops the pages of the chapter of the kept place: its page then
        // comes from the page starts of the counting, else from the page counts, as a row
        // of Contents does. The percent is only for a place that no page count reaches yet.
        let place = match laid_out {
            Some(page) => text!("reader-find-place-page", page = page),
            None => {
                let percent = self.percent_at(chapter, offset);
                self.place_text(&counts, chapter, offset, percent as f32)
            }
        };
        Some(BackItem {
            place,
            share: share_at(&self.doc.book.chapter_lengths, chapter, offset),
        })
    }

    /// True on the first spread of the book: the turn buttons have no Previous.
    pub fn at_first_spread(&self) -> bool {
        self.place.spread.chapter == 0 && self.place.spread.page == 0
    }

    /// The pages left in the chapter of the place ([`PagesLeft`]). The chapter ends at the
    /// next entry of the table of contents after the place, as the time left of the backend
    /// ends (`docs/reading/time.md`, "Time left"). A book without a table of contents ends
    /// the chapter at the end of the chapter file. `None` until the pages up to the end of
    /// the chapter are known: exact, or estimated from the page counts
    /// ([`ReaderModel::page_of`]).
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
        // The last page that holds text of the chapter: the page before the next entry
        // if the entry starts a chapter file, else the page that holds the text just before
        // the entry.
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

    /// The text at the right end of the footer line. While a link that leaves the book is
    /// under the pointer or has the focus, it is the address of the link. While a search
    /// keeps the user's place (`has_back`), it is the page. A file names what is not saved,
    /// private reading names the saved place, and otherwise it is the pages left in the
    /// chapter. While the player bar shows, the footer has no pages left: the player bar
    /// gives the time of the voice (`ReaderListening.dc.html`). The last spread of the book
    /// has none either.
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
            // The player bar has its own time left, at the speed of the voice
            // (`ReaderListening.dc.html`).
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
