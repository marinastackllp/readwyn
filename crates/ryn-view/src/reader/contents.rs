//! The contents panel of the reader that every front end shares: the rows of the table of
//! contents, the words of their page column, and the place of an entry; and the tab
//! Highlights (`ReaderHighlights.dc.html`): the highlights of the book from the library,
//! one row each in reading order.

use std::collections::HashSet;

use ryn_api::reading_place::{ancestors, has_children};
use ryn_api::{
    Annotation, ApiResult, Backend, BookDetail, HighlightColor, PageNumber, PlacedHighlight,
    TocEntry,
};

use ryn_text::text;

use super::folio;
use super::model::ReaderModel;
use crate::asks::Asks;
use crate::book::BookTarget;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentsRow {
    pub entry: usize,
    /// The depth that the row shows at: the entry's depth, or 0 in a filtered list.
    pub depth: u32,
    /// For an entry with entries under it: `Some(true)` if it is open. A filtered list
    /// has no branches.
    pub branch: Option<bool>,
    /// The row of the entry that holds the reading place.
    pub current: bool,
}

/// The rows of the panel. Without a query, the tree: an entry shows if each entry above
/// it is in `open`. With a query, every entry whose title holds the query, without
/// regard to case, flat and in order.
pub fn contents_rows(
    toc: &[TocEntry],
    current: Option<usize>,
    open: &HashSet<usize>,
    query: &str,
) -> Vec<ContentsRow> {
    let query = query.trim().to_lowercase();
    if !query.is_empty() {
        return toc
            .iter()
            .enumerate()
            .filter(|(_, e)| e.title.to_lowercase().contains(&query))
            .map(|(entry, _)| ContentsRow {
                entry,
                depth: 0,
                branch: None,
                current: current == Some(entry),
            })
            .collect();
    }
    let mut rows = Vec::new();
    // An entry deeper than this is under a closed branch.
    let mut hidden_below: Option<u32> = None;
    for (entry, e) in toc.iter().enumerate() {
        match hidden_below {
            Some(depth) if e.depth > depth => continue,
            _ => hidden_below = None,
        }
        let branch = has_children(toc, entry).then(|| open.contains(&entry));
        if branch == Some(false) {
            hidden_below = Some(e.depth);
        }
        rows.push(ContentsRow {
            entry,
            depth: e.depth,
            branch,
            current: current == Some(entry),
        });
    }
    rows
}

/// What a screen reader hears when the filter of the contents changes to `query`: the
/// number of the entries that it finds, the title of the first, and the key that reaches
/// them ("1 chapter: The Tide Tables. Down goes to it."), or that it finds none. `None` for
/// an empty filter.
pub fn spoken_filter(toc: &[TocEntry], query: &str) -> Option<String> {
    if query.trim().is_empty() {
        return None;
    }
    let rows = contents_rows(toc, None, &HashSet::new(), query);
    let words = match rows.first().and_then(|row| toc.get(row.entry)) {
        Some(first) => text!(
            "reader-contents-filter-spoken",
            count = rows.len(),
            first = first.title.as_str()
        ),
        None => text!("reader-contents-no-match").to_owned(),
    };
    Some(words)
}

/// The page column of a row: the page of the entry in the book, and on the row of the
/// reading place "· you are here" after it.
pub fn page_text(page: Option<usize>, current: bool) -> Option<String> {
    match (page, current) {
        (Some(page), true) => Some(text!("reader-contents-page-here", page = page)),
        (Some(page), false) => Some(page.to_string()),
        (None, true) => Some(text!("reader-contents-here").to_owned()),
        (None, false) => None,
    }
}

/// What a screen reader says of a row: its title, then "page 12" (a bare number says
/// nothing), and "you are here" on the row of the reading place.
pub fn spoken_row(title: &str, page: Option<usize>, current: bool) -> String {
    match (page, current) {
        (Some(page), true) => text!("reader-contents-row-page-here", title = title, page = page),
        (Some(page), false) => text!("reader-contents-row-page", title = title, page = page),
        (None, true) => text!("reader-contents-row-here", title = title),
        (None, false) => title.to_owned(),
    }
}

impl ReaderModel {
    /// The page in the book of `offset` of `chapter`: exact if the chapter is laid out or
    /// its count keeps the starts of its pages, else estimated from the page counts
    /// `counts` of the chapters.
    pub fn page_of(&self, counts: &[Option<usize>], chapter: u32, offset: u32) -> Option<usize> {
        match self.pages.page_index(chapter, offset) {
            Some(index) => folio::book_page(counts, chapter as usize, index),
            None => folio::estimated_page(
                counts,
                &self.doc.book.chapter_lengths,
                chapter as usize,
                offset,
            ),
        }
    }

    /// The entry that holds the reading place. A target offset comes before
    /// `current_offset`, the offset that shows now.
    pub fn current_entry(&self, current_offset: Option<u32>) -> Option<usize> {
        let offset = self.place.target.or(current_offset).unwrap_or(0);
        ryn_api::reading_place::current_entry(&self.doc.book.toc, self.place.spread.chapter, offset)
    }

    /// The branches that are open when the contents panel opens: the entries above the
    /// entry that holds the reading place, so that its row shows.
    pub fn opening_branches(&self) -> Vec<usize> {
        self.current_entry(self.current_offset())
            .map(|current| ancestors(&self.doc.book.toc, current))
            .unwrap_or_default()
    }

    /// The chapter and the offset of entry `index` of the table of contents.
    pub fn entry_place(&self, index: usize) -> Option<(u32, u32)> {
        let entry = self.doc.book.toc.get(index)?;
        Some((entry.chapter, entry.offset))
    }
}

/// The highlights of the tab Highlights: the book with its highlights from the library,
/// once its last load answered. The tab loads them each time it can show, so that a change
/// in the popover of a highlight shows the next time (`ReaderHighlights.dc.html`).
#[derive(Debug, Clone, Default)]
pub struct HighlightsTab {
    pub detail: Option<BookDetail>,
    /// Why the last load failed.
    failed: Option<String>,
    /// The loads.
    asked: Asks,
}

/// The request of [`load_highlights`]. A reply of an earlier load is stale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightsRequest {
    pub target: BookTarget,
    pub seq: u64,
}

/// What [`HighlightsTab::apply`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HighlightsApplied {
    /// A newer load was asked: nothing changed.
    Stale,
    Shown,
    /// The load failed with this message.
    Failed(String),
}

/// Loads the book with its highlights. The inner result holds the error, so that the apply
/// method ends the wait.
pub fn load_highlights(
    backend: &dyn Backend,
    request: &HighlightsRequest,
) -> ApiResult<ApiResult<BookDetail>> {
    Ok(backend.book(&request.target.library, request.target.book))
}

impl HighlightsTab {
    /// The request of a new load of the highlights of `target`. A book without a library
    /// has none.
    pub fn request(&mut self, target: Option<BookTarget>) -> Option<HighlightsRequest> {
        let target = target?;
        self.failed = None;
        Some(HighlightsRequest {
            target,
            seq: self.asked.ask(),
        })
    }

    /// Takes the reply of `request`.
    pub fn apply(
        &mut self,
        request: &HighlightsRequest,
        reply: ApiResult<BookDetail>,
    ) -> HighlightsApplied {
        if !self.asked.is_latest(request.seq) {
            return HighlightsApplied::Stale;
        }
        match reply {
            Ok(detail) => {
                self.detail = Some(detail);
                HighlightsApplied::Shown
            }
            Err(error) => {
                self.failed = Some(error.message.clone());
                HighlightsApplied::Failed(error.message)
            }
        }
    }

    /// True while the first load has not answered: the tab cannot say its rows yet.
    pub fn waits(&self) -> bool {
        self.detail.is_none() && self.failed.is_none()
    }

    pub fn not_loaded(&self) -> Option<&str> {
        self.failed.as_deref().filter(|_| self.detail.is_none())
    }

    /// The highlights of the last load.
    pub fn annotations(&self) -> &[Annotation] {
        self.detail
            .as_ref()
            .map_or(&[], |d| d.annotations.as_slice())
    }
}

/// A row of the tab Highlights (`.bmk` with the dot of its colour).
#[derive(Debug, Clone, PartialEq)]
pub struct HighlightRow {
    pub id: String,
    pub color: HighlightColor,
    /// The chapter of the highlight: its title in the library, else the entry of the
    /// contents that holds it, else the title of the book.
    pub chapter: String,
    /// The right of the first line: "p. 3", or "~p. 196" for an estimate.
    pub page: Option<String>,
    pub text: String,
    pub note: Option<String>,
    /// The name of the row for a screen reader ([`spoken_highlight_row`]).
    pub spoken: String,
    /// The place of the highlight in the reader: its chapter and its offset.
    pub chapter_index: u32,
    pub offset: u32,
    /// The highlight as the reader places it, for its popover. A highlight without an
    /// anchor has none: its row only shows its place.
    pub placed: Option<PlacedHighlight>,
}

/// The page of a row: a page of the book's page list or of a chapter that is laid out, or
/// an estimate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowPage {
    Exact(String),
    About(usize),
}

impl RowPage {
    /// The drawn page: "p. 3", "~p. 196".
    pub fn label(&self) -> String {
        match self {
            RowPage::Exact(page) => text!("annotation-page", page = page.as_str()),
            RowPage::About(page) => text!("annotation-page-estimated", page = *page),
        }
    }
}

/// What a screen reader says of a row of the tab Highlights: "Yellow highlight, Prelude,
/// page 3: Here and there is born a Saint Theresa. Note: The whole book in one sentence."
/// An estimated page is "page about 196". The drawn "~p." was read as signs.
pub fn spoken_highlight_row(
    colour: HighlightColor,
    chapter: &str,
    page: Option<&RowPage>,
    text: &str,
    note: Option<&str>,
) -> String {
    let colour = colour.label();
    let row = match page {
        Some(RowPage::Exact(page)) => text!(
            "reader-highlight-row-spoken",
            colour = colour,
            chapter = chapter,
            page = page.as_str(),
            text = text
        ),
        Some(RowPage::About(page)) => text!(
            "reader-highlight-row-spoken-about",
            colour = colour,
            chapter = chapter,
            page = *page,
            text = text
        ),
        None => text!(
            "reader-highlight-row-spoken-no-page",
            colour = colour,
            chapter = chapter,
            text = text
        ),
    };
    match note {
        Some(note) if super::find::ends_sentence(text) => {
            text!(
                "reader-highlight-row-spoken-note-ended",
                row = row,
                note = note
            )
        }
        Some(note) => text!("reader-highlight-row-spoken-note", row = row, note = note),
        None => row,
    }
}

impl ReaderModel {
    /// True if the contents panel has the tab Highlights: a book of a library. A book file
    /// outside the libraries has no highlights (`ReaderOpenedFileBookmarks.dc.html`).
    /// Private reading keeps the tab: it reads the highlights only.
    pub fn has_highlights_tab(&self) -> bool {
        self.doc.file.is_none() && self.highlight_target().is_some()
    }

    /// The chapter and the offset of `annotation` in the reader: its start as its chapter
    /// places it, before the chapter loads the start of its anchor, else its share of its
    /// chapter. A highlight that this copy of the book does not have has none.
    fn highlight_place(&self, annotation: &Annotation) -> Option<(u32, u32)> {
        if !annotation.shows_in_book() {
            return None;
        }
        match &annotation.anchor {
            Some(anchor) => {
                let chapter = *self.doc.chapter_numbers.get(&anchor.chapter)?;
                let placed = self.pages.placed_highlight(chapter, &annotation.id);
                Some((chapter, placed.map_or(anchor.start, |h| h.start)))
            }
            None => {
                let chapter = annotation.chapter_index?;
                let length = *self.doc.book.chapter_lengths.get(chapter as usize)? as f32;
                Some((
                    chapter,
                    (annotation.chapter_progress.clamp(0.0, 1.0) * length) as u32,
                ))
            }
        }
    }

    /// The rows of the tab Highlights for `annotations`, in reading order. Only the
    /// highlights that this copy of the book has: the others have no place to show, and the
    /// Notebook lists them.
    pub fn highlight_rows(&self, annotations: &[Annotation]) -> Vec<HighlightRow> {
        let counts = self.page_counts();
        let mut rows: Vec<HighlightRow> = annotations
            .iter()
            .filter_map(|annotation| {
                let (chapter, offset) = self.highlight_place(annotation)?;
                // A printed page stays. Else the page of the reader, and while the pages up
                // to the highlight are not counted, the estimate of the library, as the
                // Highlights tab of the book page gives it.
                let page = match &annotation.page {
                    Some(PageNumber::Print(page)) => Some(RowPage::Exact(page.clone())),
                    kept => self
                        .page_of(&counts, chapter, offset)
                        .map(|page| {
                            if self.pages.page_index(chapter, offset).is_some() {
                                RowPage::Exact(page.to_string())
                            } else {
                                RowPage::About(page)
                            }
                        })
                        .or(match kept {
                            Some(PageNumber::Estimated { page, .. }) => {
                                Some(RowPage::About(*page as usize))
                            }
                            _ => None,
                        }),
                };
                let title = annotation
                    .chapter_title
                    .clone()
                    .or_else(|| {
                        ryn_api::reading_place::current_entry(&self.doc.book.toc, chapter, offset)
                            .and_then(|entry| self.doc.book.toc.get(entry))
                            .map(|entry| entry.title.clone())
                    })
                    .unwrap_or_else(|| self.doc.book.title.clone());
                let spoken = spoken_highlight_row(
                    annotation.color,
                    &title,
                    page.as_ref(),
                    &annotation.text,
                    annotation.note.as_deref(),
                );
                let placed = annotation.anchor.as_ref().map(|anchor| {
                    let end = self
                        .pages
                        .placed_highlight(chapter, &annotation.id)
                        .map_or(anchor.end, |h| h.end);
                    PlacedHighlight {
                        id: annotation.id.clone(),
                        start: offset,
                        end,
                        color: annotation.color,
                        note: annotation.note.clone(),
                    }
                });
                Some(HighlightRow {
                    id: annotation.id.clone(),
                    color: annotation.color,
                    chapter: title,
                    page: page.as_ref().map(RowPage::label),
                    text: annotation.text.clone(),
                    note: annotation.note.clone(),
                    spoken,
                    chapter_index: chapter,
                    offset,
                    placed,
                })
            })
            .collect();
        rows.sort_by_key(|row| (row.chapter_index, row.offset));
        rows
    }

    /// The row of the first highlight at or after the reading place, else the last row:
    /// the row that takes the focus when the tab opens. `None` for no row.
    pub fn highlight_row_here(&self, rows: &[HighlightRow]) -> Option<usize> {
        let last = rows.len().checked_sub(1)?;
        let here = self.reading_place();
        Some(
            rows.iter()
                .position(|row| (row.chapter_index, row.offset) >= here)
                .unwrap_or(last),
        )
    }

    /// The line of the tab Highlights without a highlight.
    pub fn empty_highlights_line(&self) -> &'static str {
        if self.doc.private {
            text!("reader-highlights-empty-private")
        } else {
            text!("reader-highlights-empty-line")
        }
    }
}

#[cfg(test)]
#[path = "contents_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "contents_highlights_tests.rs"]
mod highlights_tests;
