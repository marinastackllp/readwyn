use ryn_api::TocEntry;
use ryn_api::toc::short_title;
pub use ryn_api::toc::{chapter_path, current_entry};
use ryn_text::text;

pub fn book_page(counts: &[Option<usize>], chapter: usize, page: usize) -> Option<usize> {
    let before: Option<usize> = counts.get(..chapter)?.iter().copied().sum();
    before?.checked_add(page)?.checked_add(1)
}

pub fn total_pages(counts: &[Option<usize>]) -> Option<usize> {
    counts.iter().copied().sum()
}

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

pub fn page_entry(text: &str, total: usize) -> Option<usize> {
    let text = text.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok().filter(|page| (1..=total).contains(page))
}

pub fn page_range(total: usize) -> String {
    format!("1\u{2013}{total}")
}

pub fn page_line(page: Option<usize>, total: Option<usize>) -> Option<String> {
    match (page?, total) {
        (page, Some(total)) => Some(text!("reader-page-line", page = page, total = total)),
        (page, None) => Some(text!("reader-page-line-counting", page = page)),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pages {
    pub first: usize,
    pub last: usize,
    pub total: Option<usize>,
}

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

type PlaceKey = (usize, usize, String);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct At {
    pub caret_page: Option<usize>,
    pub scrolls: bool,
}

struct Composed {
    words: String,
    news: bool,
    said: Option<(PlaceKey, Option<usize>, String)>,
    named: Option<(PlaceKey, String)>,
    key: Option<PlaceKey>,
}

/// The footer says a place once, and the place where the book opens waits for the total.
/// Otherwise a book that opens says "0%", then "Pages 1 to 2, 0%", then "Pages 1 to 2 of 773, 0%".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpokenPlace {
    said: Option<(PlaceKey, Option<usize>, String)>,
    shown: Option<String>,
    first: Option<PlaceKey>,
    scrolls: Option<bool>,
    named: Option<(PlaceKey, String)>,
    held: Option<String>,
}

impl SpokenPlace {
    pub fn words(&mut self, pages: Option<Pages>, percent: &str) -> (String, bool) {
        self.words_at(pages, percent, At::default())
    }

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
        let (plain, said_total) = match &self.said {
            // Orca drops "Page 12, 33%" as too like the name "Page", so the description gives the
            // total once it is known.
            _ if describe && shown.total.is_some() => (spoken_place(pages, percent), shown.total),
            Some((said, total, words))
                if *said == key && (total.is_none() || *total == shown.total) =>
            {
                (words.clone(), *total)
            }
            _ => (spoken_place(pages, percent), shown.total),
        };
        let named = match &self.named {
            Some((said, words)) if *said == key && self.scrolls == Some(at.scrolls) => {
                Some(words.clone())
            }
            _ if self.scrolls.is_some_and(|s| s != at.scrolls) => {
                let view = if at.scrolls {
                    text!("reader-scroll-document")
                } else {
                    text!("reader-pages-view")
                };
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

    pub fn shown(&self) -> Option<&str> {
        self.shown.as_deref()
    }

    pub fn peek(&self, pages: Option<Pages>, percent: &str) -> String {
        self.peek_at(pages, percent, At::default())
    }

    pub fn peek_at(&self, pages: Option<Pages>, percent: &str, at: At) -> String {
        self.compose(pages, percent, at, true).words
    }

    /// Orca announces each change of the description, so it changes once, when the turn ends.
    pub fn hold(&mut self, words: String) {
        self.held = Some(words);
    }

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

pub fn part_label(toc: &[TocEntry], chapter: u32) -> Option<String> {
    let entry = toc
        .iter()
        .rposition(|e| e.chapter == chapter && e.offset == 0)?;
    let depth = toc[entry].depth;
    let parent = toc[..entry].iter().rev().find(|e| e.depth < depth)?;
    Some(short_title(&parent.title).to_owned()).filter(|t| !t.is_empty())
}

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
