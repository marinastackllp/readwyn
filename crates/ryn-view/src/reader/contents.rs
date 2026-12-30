use std::collections::HashSet;

use ryn_api::reading_place::{ancestors, has_children};
use ryn_api::{
    Annotation, ApiResult, Backend, BookDetail, HighlightColor, PageNumber, PlacedHighlight,
    TocEntry,
};

use ryn_text::text;

use super::blocks::Spot;
use super::folio;
use super::model::ReaderModel;
use crate::asks::Asks;
use crate::book::BookTarget;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentsRow {
    pub entry: usize,
    pub depth: u32,
    /// `None` for an entry without entries under it, and in a filtered list.
    pub branch: Option<bool>,
    pub current: bool,
}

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

pub fn page_text(page: Option<usize>, current: bool) -> Option<String> {
    match (page, current) {
        (Some(page), true) => Some(text!("reader-contents-page-here", page = page)),
        (Some(page), false) => Some(page.to_string()),
        (None, true) => Some(text!("reader-contents-here").to_owned()),
        (None, false) => None,
    }
}

pub fn spoken_row(title: &str, page: Option<usize>, current: bool) -> String {
    match (page, current) {
        (Some(page), true) => text!("reader-contents-row-page-here", title = title, page = page),
        (Some(page), false) => text!("reader-contents-row-page", title = title, page = page),
        (None, true) => text!("reader-contents-row-here", title = title),
        (None, false) => title.to_owned(),
    }
}

impl ReaderModel {
    pub fn page_of(&self, counts: &[Option<usize>], chapter: u32, offset: u32) -> Option<usize> {
        self.page_of_spot(counts, Spot::text(chapter, offset))
    }

    pub(super) fn page_of_spot(&self, counts: &[Option<usize>], at: Spot) -> Option<usize> {
        let (chapter, offset) = at.text_place();
        match self.pages.page_index(at) {
            Some(index) => folio::book_page(counts, chapter as usize, index),
            None => folio::estimated_page(
                counts,
                &self.doc.book.chapter_lengths,
                chapter as usize,
                offset,
            ),
        }
    }

    pub fn current_entry(&self, current_offset: Option<u32>) -> Option<usize> {
        let offset = self.place.target().or(current_offset).unwrap_or(0);
        ryn_api::reading_place::current_entry(&self.doc.book.toc, self.place.spread.chapter, offset)
    }

    pub fn opening_branches(&self) -> Vec<usize> {
        self.current_entry(self.current_offset())
            .map(|current| ancestors(&self.doc.book.toc, current))
            .unwrap_or_default()
    }

    pub fn entry_place(&self, index: usize) -> Option<(u32, u32)> {
        let entry = self.doc.book.toc.get(index)?;
        Some((entry.chapter, entry.offset))
    }
}

#[derive(Debug, Clone, Default)]
pub struct HighlightsTab {
    pub detail: Option<BookDetail>,
    failed: Option<String>,
    asked: Asks,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightsRequest {
    pub target: BookTarget,
    pub seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HighlightsApplied {
    Stale,
    Shown,
    Failed(String),
}

/// The inner result holds the error, so that the apply method ends the wait.
pub fn load_highlights(
    backend: &dyn Backend,
    request: &HighlightsRequest,
) -> ApiResult<ApiResult<BookDetail>> {
    Ok(backend.book(&request.target.library, request.target.book))
}

impl HighlightsTab {
    pub fn request(&mut self, target: Option<BookTarget>) -> Option<HighlightsRequest> {
        let target = target?;
        self.failed = None;
        Some(HighlightsRequest {
            target,
            seq: self.asked.ask(),
        })
    }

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

    pub fn waits(&self) -> bool {
        self.detail.is_none() && self.failed.is_none()
    }

    pub fn not_loaded(&self) -> Option<&str> {
        self.failed.as_deref().filter(|_| self.detail.is_none())
    }

    pub fn annotations(&self) -> &[Annotation] {
        self.detail
            .as_ref()
            .map_or(&[], |d| d.annotations.as_slice())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HighlightRow {
    pub id: String,
    pub color: HighlightColor,
    pub chapter: String,
    pub page: Option<String>,
    pub text: String,
    pub note: Option<String>,
    pub spoken: String,
    pub chapter_index: u32,
    pub offset: u32,
    pub placed: Option<PlacedHighlight>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowPage {
    Exact(String),
    About(usize),
}

impl RowPage {
    pub fn label(&self) -> String {
        match self {
            RowPage::Exact(page) => text!("annotation-page", page = page.as_str()),
            RowPage::About(page) => text!("annotation-page-estimated", page = *page),
        }
    }
}

/// A screen reader reads the drawn "~p." as signs.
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
    pub fn has_highlights_tab(&self) -> bool {
        self.doc.file.is_none() && self.highlight_target().is_some()
    }

    pub(super) fn highlight_place(&self, annotation: &Annotation) -> Option<(u32, u32)> {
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

    pub fn highlight_rows(&self, annotations: &[Annotation]) -> Vec<HighlightRow> {
        let counts = self.page_counts();
        let mut rows: Vec<HighlightRow> = annotations
            .iter()
            .filter_map(|annotation| {
                let (chapter, offset) = self.highlight_place(annotation)?;
                let page = match &annotation.page {
                    Some(PageNumber::Print(page)) => Some(RowPage::Exact(page.clone())),
                    kept => self
                        .page_of(&counts, chapter, offset)
                        .map(|page| {
                            if self.pages.page_index(Spot::text(chapter, offset)).is_some() {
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

    pub fn highlight_row_here(&self, rows: &[HighlightRow]) -> Option<usize> {
        let last = rows.len().checked_sub(1)?;
        let here = self.reading_place();
        Some(
            rows.iter()
                .position(|row| (row.chapter_index, row.offset) >= here)
                .unwrap_or(last),
        )
    }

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
