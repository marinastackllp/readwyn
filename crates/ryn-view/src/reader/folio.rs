//! The running head and the page number of each page.
//!
//! A page shows a running head at the top and its page number in the book at the
//! bottom, as a printed book does: the book title on the left page of two, and the path
//! of the chapter ("Book II · Chapter XX") on the right page and on a single page.

use ryn_api::TocEntry;
use ryn_api::toc::short_title;
pub use ryn_api::toc::{chapter_path, current_entry};
use ryn_text::text;

/// The number of a page in the book, from 1. `counts` holds the page count of each
/// chapter, or `None` for a chapter that is not laid out yet. The number is known only
/// if every chapter before the page is laid out.
pub fn book_page(counts: &[Option<usize>], chapter: usize, page: usize) -> Option<usize> {
    let before: Option<usize> = counts.get(..chapter)?.iter().copied().sum();
    Some(before? + page + 1)
}

pub fn total_pages(counts: &[Option<usize>]) -> Option<usize> {
    counts.iter().copied().sum()
}

/// The chapter and the page in the chapter (both from 0) of the page `page` of the book
/// (from 1). `None` for a page outside the book, and until every chapter up to the page
/// is counted.
pub fn locate_page(counts: &[Option<usize>], page: usize) -> Option<(usize, usize)> {
    let mut left = page.checked_sub(1)?;
    for (chapter, count) in counts.iter().enumerate() {
        let count = (*count)?;
        if left < count {
            return Some((chapter, left));
        }
        left -= count;
    }
    None
}

/// The page that the field "Page" of "Go to page…" names: a whole number from 1 to
/// `total`.
pub fn page_entry(text: &str, total: usize) -> Option<usize> {
    let text = text.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok().filter(|page| (1..=total).contains(page))
}

/// The pages of the book beside the field "Page": "1–880".
pub fn page_range(total: usize) -> String {
    format!("1\u{2013}{total}")
}

/// The page under the pages: "p. 196 of 880", or "p. 196 of …" while the app counts the
/// pages of the book (`ReaderCounting.dc.html`).
pub fn page_line(page: Option<usize>, total: Option<usize>) -> Option<String> {
    match (page?, total) {
        (page, Some(total)) => Some(text!("reader-page-line", page = page, total = total)),
        (page, None) => Some(text!("reader-page-line-counting", page = page)),
    }
}

/// The pages on screen, from 1, and the pages of the book if they are known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pages {
    pub first: usize,
    pub last: usize,
    pub total: Option<usize>,
}

/// The place that a screen reader says after a page turn: the pages in words ("Page 12
/// of 300", "Pages 12 to 13 of 24"), then `percent`. The code gives the numbers
/// ([`Pages`]), and a message chooses the words (`reader-spoken-page-of`,
/// `reader-spoken-pages-of`): code that reads the words of its own UI text breaks in a
/// translation.
pub fn spoken_place(pages: Option<Pages>, percent: &str) -> String {
    let Some(Pages { first, last, total }) = pages else {
        return percent.to_owned();
    };
    let words = match (first == last, total) {
        (true, Some(total)) => text!("reader-spoken-page-of", page = first, total = total),
        (true, None) => text!("reader-spoken-page-counting", page = first),
        (false, Some(total)) => text!(
            "reader-spoken-pages-of",
            first = first,
            last = last,
            total = total
        ),
        (false, None) => text!("reader-spoken-pages-counting", first = first, last = last),
    };
    text!("reader-spoken-place", pages = words, percent = percent)
}

/// The pages and the percent of a place that the footer said.
type PlaceKey = (usize, usize, String);

/// What the words of a place say besides the pages and the percent: the page of the caret
/// of the screen reader, and the view.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct At {
    /// The page of the book that holds the caret of the screen reader, if it is a page of
    /// the spread after its first page (`ReaderModel::caret_page`).
    pub caret_page: Option<usize>,
    /// The view Scroll.
    pub scrolls: bool,
}

/// The words of a place, and what they change in [`SpokenPlace`].
struct Composed {
    words: String,
    news: bool,
    /// The pages, the percent, the total of the pages, and the plain words to keep as the
    /// place that was said.
    said: Option<(PlaceKey, Option<usize>, String)>,
    /// The words that name the view, for a place said after a change of the view.
    named: Option<(PlaceKey, String)>,
    key: Option<PlaceKey>,
}

/// What the footer says of the place to a screen reader, and whether a screen reader hears
/// it as news (a live announcement). The footer says a place once: a total of the pages
/// that the counting finds later does not say the same pages again, and a place whose page
/// is not known yet says nothing. Otherwise a book that opens says "0%", then "Pages 1 to
/// 2, 0%", then "Pages 1 to 2 of 773, 0%".
///
/// The place where the book opens waits for the total of the pages: the description of the
/// page says it once, with the total, when the counting has it. Otherwise Where Am I gives
/// no total until a turn, and Orca drops "Page 1, 0%" as too like the name "Page". The
/// first place after a change of the view names the view ("Scroll view: Page 226, 28%"):
/// the pages of the view Scroll are counted again. Before the total of the pages of the new
/// view is known, it says so ("Scroll view: Page 226, 28%. The pages of this view are
/// counted again.").
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpokenPlace {
    /// The pages and the percent of the last place that the footer said, with the total of
    /// the pages in its words and the words.
    said: Option<(PlaceKey, Option<usize>, String)>,
    /// The words that [`SpokenPlace::words`] gave last.
    shown: Option<String>,
    /// The place where the book opened.
    first: Option<PlaceKey>,
    /// The view of the last place that the footer said: true for the view Scroll.
    scrolls: Option<bool>,
    /// The words of the place said after a change of the view, which name the view.
    named: Option<(PlaceKey, String)>,
    /// The description of the page that stays while a page turns (`ReaderModel::begin_turn`).
    held: Option<String>,
}

impl SpokenPlace {
    /// The words of the footer for the pages `pages` at `percent`, and true if the screen
    /// reader hears them as news. The words of a place that the footer said already stay
    /// the same until the pages or the percent change.
    pub fn words(&mut self, pages: Option<Pages>, percent: &str) -> (String, bool) {
        self.words_at(pages, percent, At::default())
    }

    /// [`SpokenPlace::words`] in the view of `at`: the first place after a change of the view
    /// names the view.
    pub fn words_at(&mut self, pages: Option<Pages>, percent: &str, at: At) -> (String, bool) {
        let composed = self.compose(pages, percent, at, false);
        if self.first.is_none() {
            self.first = composed.key.clone();
        }
        if let Some(said) = composed.said {
            self.said = Some(said);
            self.named = composed.named;
            self.scrolls = Some(at.scrolls);
        }
        self.shown = Some(composed.words.clone());
        (composed.words, composed.news)
    }

    /// The words of a place: of the footer, or of the description of the page
    /// (`describe`). The description of the place where the book opens is empty until the
    /// total of the pages is known, and the footer then says the place as no news. The
    /// description names the page of the caret on a spread; the footer names the view
    /// after a change of the view.
    fn compose(&self, pages: Option<Pages>, percent: &str, at: At, describe: bool) -> Composed {
        let Some(shown) = pages else {
            return Composed {
                words: spoken_place(None, percent),
                news: false,
                said: None,
                named: None,
                key: None,
            };
        };
        let key = (shown.first, shown.last, percent.to_owned());
        let opening = self.first.as_ref().is_none_or(|first| *first == key);
        if opening && shown.total.is_none() {
            let words = if describe {
                String::new()
            } else {
                spoken_place(pages, percent)
            };
            return Composed {
                words,
                news: false,
                said: None,
                named: None,
                key: Some(key),
            };
        }
        // The plain words, and the total of the pages that they say.
        let (plain, said_total) = match &self.said {
            // The description gives the total of the pages once it is known, also for a
            // place that the footer said without it, for example after the Contents panel
            // narrowed the reader to one page. Orca drops "Page 12, 33%" as too like the
            // name "Page".
            _ if describe && shown.total.is_some() => (spoken_place(pages, percent), shown.total),
            // Words with a total of another layout (a new text size on the same page) do
            // not stay: one place on the screen has one page count.
            Some((said, total, words))
                if *said == key && (total.is_none() || *total == shown.total) =>
            {
                (words.clone(), *total)
            }
            _ => (spoken_place(pages, percent), shown.total),
        };
        let named = match &self.named {
            Some((said, words)) if *said == key => Some(words.clone()),
            _ if self.scrolls.is_some_and(|s| s != at.scrolls) => {
                let view = if at.scrolls {
                    text!("reader-scroll-document")
                } else {
                    text!("reader-pages-view")
                };
                // Until the pages of the new view have their total, the place says that
                // they are counted again: the same place has another page number and no
                // total ("Pages 267 to 268 of 914" becomes "Page 226").
                Some(match shown.total {
                    Some(_) => text!(
                        "reader-spoken-place-in-view",
                        view = view,
                        place = plain.as_str()
                    ),
                    None => text!(
                        "reader-spoken-place-in-view-counting",
                        view = view,
                        place = plain.as_str()
                    ),
                })
            }
            _ => None,
        };
        let caret = at
            .caret_page
            .filter(|page| shown.first < *page && *page <= shown.last);
        let words = match (describe, caret) {
            (true, Some(page)) => text!(
                "reader-spoken-place-caret",
                place = plain.as_str(),
                page = page
            ),
            (true, None) => plain.clone(),
            (false, _) => named.clone().unwrap_or_else(|| plain.clone()),
        };
        Composed {
            words,
            news: true,
            said: Some((key.clone(), said_total, plain)),
            named: named.map(|words| (key.clone(), words)),
            key: Some(key),
        }
    }

    /// The words that the footer shows now: the words that [`SpokenPlace::words`] gave last.
    pub fn shown(&self) -> Option<&str> {
        self.shown.as_deref()
    }

    /// The words that [`SpokenPlace::words`] gives for the pages `pages` at `percent`, with
    /// no change of what the footer said: the description of the document of the page,
    /// which Where Am I says. The description gives the total of the pages once it is known,
    /// also where the footer said the place without it; at the place where the book opened
    /// it waits for the total.
    pub fn peek(&self, pages: Option<Pages>, percent: &str) -> String {
        self.peek_at(pages, percent, At::default())
    }

    /// [`SpokenPlace::peek`] with the page of the caret of `at`: on a spread whose caret is
    /// on a page after the first, the description names that page ("Pages 12 to 13 of 32,
    /// 33%. This line is on page 13."), so that a screen reader says on which page of a
    /// spread a line is.
    pub fn peek_at(&self, pages: Option<Pages>, percent: &str, at: At) -> String {
        self.compose(pages, percent, at, true).words
    }

    /// Keeps `words` as the description of the page while a page turns: the description
    /// changes once, when the turn ends. A change of it is a new announcement of Orca.
    pub fn hold(&mut self, words: String) {
        self.held = Some(words);
    }

    /// The description that [`SpokenPlace::hold`] kept.
    pub fn held(&self) -> Option<&str> {
        self.held.as_deref()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageSide {
    Left,
    Right,
    Single,
}

/// The name of the part over a chapter in the view Scroll: "Book II" over "Chapter XX".
/// The entry at the start of the chapter has a parent, and the name is the part of the
/// title of the parent before its separator. `None` for a chapter that starts no entry,
/// and for a top-level entry.
pub fn part_label(toc: &[TocEntry], chapter: u32) -> Option<String> {
    let entry = toc
        .iter()
        .rposition(|e| e.chapter == chapter && e.offset == 0)?;
    let depth = toc[entry].depth;
    let parent = toc[..entry].iter().rev().find(|e| e.depth < depth)?;
    Some(short_title(&parent.title).to_owned()).filter(|t| !t.is_empty())
}

/// The running head of the page from `start` to `end` in `chapter`: the book title on
/// the left page of two, and the chapter path ([`chapter_path`]) on the right page and on
/// a single page. A page where an entry starts has no running head, because the entry's
/// heading shows in the text.
pub fn running_head(
    toc: &[TocEntry],
    book_title: &str,
    side: PageSide,
    chapter: u32,
    start: u32,
    end: u32,
) -> Option<String> {
    if toc
        .iter()
        .any(|e| e.chapter == chapter && e.offset >= start && e.offset < end)
    {
        return None;
    }
    match side {
        PageSide::Left => Some(book_title.trim().to_owned()).filter(|t| !t.is_empty()),
        PageSide::Right | PageSide::Single => {
            ryn_api::reading_place::chapter_path(toc, chapter, start)
        }
    }
}

/// The number of the page in the book that holds `offset` of `chapter`, estimated from
/// the page counts when the chapter's pages are not kept: the share of the chapter's
/// text before the offset, in pages. `None` until every chapter up to this one is laid
/// out. The counting keeps the starts of the pages of each chapter, so only the page
/// counts of an earlier open of the book in the same session (`remembered`) need this
/// estimate.
pub fn estimated_page(
    counts: &[Option<usize>],
    lengths: &[u32],
    chapter: usize,
    offset: u32,
) -> Option<usize> {
    let count = (*counts.get(chapter)?)?.max(1);
    let length = lengths.get(chapter).copied().unwrap_or(0).max(1);
    let share = offset.min(length) as f64 / length as f64;
    let page = ((share * count as f64) as usize).min(count - 1);
    book_page(counts, chapter, page)
}

#[cfg(test)]
#[path = "folio_tests.rs"]
mod tests;
