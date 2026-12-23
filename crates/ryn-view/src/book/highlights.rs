//! The sections of the highlights list of one book (`BookHighlights.dc.html`, and the
//! Notebook): the highlights that the search and the colour filter leave, by chapter,
//! then the highlights that this copy of the book does not have.

use std::borrow::Cow;
use std::collections::HashMap;

use ryn_api::{
    Annotation, BookDetail, BookId, ExportFormat, HighlightColor, LibraryId, PageNumber, PageStarts,
};

use super::NoteEdit;
use crate::notebook::NotebookState;
use crate::notebook::state::{ExportRequest, HighlightSearch};
use crate::reader::folio;
use crate::reader::model::{CountedChapter, remembered};
use crate::state::ViewState;

/// One highlight of the list, in this copy of the book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedHighlight {
    /// The position of the highlight in the list that the front end gave.
    pub index: usize,
    /// The chapter title that shows before the highlight: the first highlight of each
    /// chapter has it.
    pub chapter: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HighlightSections {
    /// The highlights that the search leaves. The colour chips count them.
    pub searched: Vec<Annotation>,
    /// The colour that narrows the list: the chosen one, if `searched` has it. Its chip is
    /// marked.
    pub color: Option<HighlightColor>,
    /// The highlights that show, in this copy of the book, in their order.
    pub placed: Vec<PlacedHighlight>,
    /// The positions of the highlights that show and that this copy of the book does not
    /// have. They come last, under "Not found in this copy".
    pub unplaced: Vec<usize>,
}

impl HighlightSections {
    pub fn total(&self) -> usize {
        self.placed.len() + self.unplaced.len()
    }
}

/// What a screen reader says of the row of the highlight in `place` (from 1) of a list of
/// `count`: [`crate::notebook::highlight_row_description`], and on the row of a list of
/// one, that Return goes to its actions. Otherwise a list of one says no key, and the Menu
/// key moves the focus to Copy without a word.
pub fn row_description(annotation: &Annotation, place: usize, count: usize) -> String {
    if place == 1 && count == 1 {
        return ryn_text::text!(
            "book-highlight-one-keys",
            highlight = crate::notebook::highlight_description(annotation)
        );
    }
    crate::notebook::highlight_row_description(annotation, place, count)
}

/// What a screen reader says of the row of the highlight in `place` on the Highlights tab
/// of a book page: [`row_description`], and on the first row, that Open in Notebook,
/// Export, and Copy all are before the list. Return on the tab puts the focus on the first
/// row, and nothing else names these buttons.
pub fn book_row_description(annotation: &Annotation, place: usize, count: usize) -> String {
    let said = row_description(annotation, place, count);
    if place == 1 {
        ryn_text::text!("notebook-book-first-row", highlight = said)
    } else {
        said
    }
}

/// The label of the colour button of a highlight (`BookHighlights.dc.html`): "Colour:
/// Yellow". It changes the colour of a highlight outside the reader.
pub fn colour_label(colour: HighlightColor) -> String {
    ryn_text::text!("notebook-highlight-colour", colour = colour.label())
}

/// The edit that gives `annotation` the colour `colour` (`BookHighlightsColour.dc.html`).
/// `None` if it has that colour already: the menu closes, and nothing is stored. The note
/// stays.
pub fn colour_edit(annotation: &Annotation, colour: HighlightColor) -> Option<NoteEdit> {
    (annotation.color != colour).then(|| NoteEdit::color(annotation.id.clone(), colour))
}

/// What a screen reader hears once the new colour is stored: "The highlight is now Pink".
pub fn colour_saved(colour: HighlightColor) -> String {
    ryn_text::text!("reader-highlight-colour-saved", colour = colour.label())
}

/// The heading and the name of the Export menu (`BookHighlightsExport.dc.html`): "Export 14
/// highlights".
pub fn export_heading(count: usize) -> String {
    ryn_text::text!("notebook-export-count", count = count)
}

/// An item of the Export menu: "Markdown…".
pub fn export_item(format: ExportFormat) -> String {
    ryn_text::text!("notebook-export-format", format = format.label())
}

/// The name of the file of an export of the highlights of `detail` in `format`, for the
/// second line of its item: "Middlemarch - Highlights.md".
pub fn export_file_name(detail: &BookDetail, format: ExportFormat) -> String {
    ryn_api::notebook::export_highlights(detail, format).file_name
}

impl ViewState {
    /// The pages that the reader gives the highlights of `book` of the current library: the
    /// list, "Copy all", and the export show the same page for a highlight.
    pub fn highlight_pages(&self, book: BookId) -> Option<ReaderLayoutPages> {
        let target = self.page_starts_request(book)?;
        book_layout_pages(&target.library, book, self.book.page_starts_of(&target))
    }

    /// The request of the export of the highlights of `book` in `format`: all of them, also
    /// while a colour chip narrows the list, as "Copy all" does. `None` without a library.
    pub fn export_request(&self, book: BookId, format: ExportFormat) -> Option<ExportRequest> {
        Some(ExportRequest {
            library: self.library.current.clone()?,
            book,
            format,
            pages: self.highlight_pages(book),
        })
    }

    pub fn highlights_copy_text(&self) -> Option<String> {
        let dialog = self.book.highlights.as_ref()?;
        Some(ryn_api::notebook::annotations_copy_text(
            &dialog.title,
            &dialog.authors,
            &with_reader_pages(
                &dialog.annotations,
                self.highlight_pages(dialog.book).as_ref(),
            ),
        ))
    }
}

/// The sections of the highlights `annotations` of one book. `search` is the search of
/// the Notebook and the book of the list: `None` outside the Notebook, where every
/// highlight shows. The colour filter of `notebook` then narrows the list, if a highlight that
/// is left has its colour.
pub fn highlight_sections<'a>(
    annotations: impl IntoIterator<Item = &'a Annotation>,
    search: Option<(&HighlightSearch, BookId)>,
    notebook: &NotebookState,
) -> HighlightSections {
    let searched: Vec<(usize, &Annotation)> = annotations
        .into_iter()
        .enumerate()
        .filter(|(_, a)| search.is_none_or(|(search, book)| search.shows(book, &a.id)))
        .collect();
    let mut sections = HighlightSections {
        searched: searched.iter().map(|(_, a)| (*a).clone()).collect(),
        color: notebook
            .color
            .filter(|color| searched.iter().any(|(_, a)| a.color == *color)),
        ..HighlightSections::default()
    };
    let mut last_chapter: Option<String> = None;
    for (index, annotation) in searched {
        if sections.color.is_some() && !notebook.notebook_shows(annotation) {
            continue;
        }
        if annotation.is_unplaced() {
            sections.unplaced.push(index);
            continue;
        }
        let chapter =
            if annotation.chapter_title.is_some() && annotation.chapter_title != last_chapter {
                last_chapter = annotation.chapter_title.clone();
                last_chapter.clone()
            } else {
                None
            };
        sections.placed.push(PlacedHighlight { index, chapter });
    }
    sections
}

/// The pages of the last layout of the reader for one book in this session
/// (`reader::model::remembered::last`). The page of a highlight that the core gives is an
/// estimate from its place in the book, and the reader can show the highlight on another
/// page: the list gives the page of the reader's layout while the reader knows it.
#[derive(Debug, Clone, PartialEq)]
pub struct ReaderLayoutPages {
    lengths: Vec<u32>,
    counted: HashMap<u32, CountedChapter>,
    /// The page count of each chapter of the layout, `None` while it is not counted.
    counts: Vec<Option<usize>>,
}

/// The pages of the last layout of the reader for `book` of `library`. `None` if the
/// reader did not show the book in this session.
pub fn reader_layout_pages(library: &LibraryId, book: BookId) -> Option<ReaderLayoutPages> {
    let (lengths, counted) = remembered::last(&library.0, book.0)?;
    let counts = (0..lengths.len() as u32)
        .map(|c| counted.get(&c).map(|k| k.starts.len()))
        .collect();
    Some(ReaderLayoutPages {
        lengths,
        counted,
        counts,
    })
}

/// The pages of the reader for `book` of `library`: the last layout of this session
/// ([`reader_layout_pages`]), else `kept`, the pages that the reader kept in an earlier
/// session (`ReaderCalls::reader_page_starts`). The estimate of the core comes only when
/// the reader kept no pages.
pub fn book_layout_pages(
    library: &LibraryId,
    book: BookId,
    kept: Option<&PageStarts>,
) -> Option<ReaderLayoutPages> {
    reader_layout_pages(library, book).or_else(|| kept.map(ReaderLayoutPages::from_starts))
}

/// The pages of a layout of the reader as [`PageStarts`], for
/// `ReaderCalls::set_reader_page_starts`: `lengths` are the chapter lengths of the layout,
/// and `counted` the counts of its chapters (`reader::model::remembered`).
pub fn page_starts(lengths: &[u32], counted: &HashMap<u32, CountedChapter>) -> PageStarts {
    PageStarts {
        lengths: lengths.to_vec(),
        chapters: (0..lengths.len() as u32)
            .map(|c| counted.get(&c).map(|k| k.starts.clone()))
            .collect(),
    }
}

/// The pages of the last layout of a normal reading of `book` of `library` in this session,
/// to keep for a later session (`ReaderCalls::set_reader_page_starts`). `None` while a
/// chapter of the layout is not counted, and if the session has no normal reading of the
/// book.
pub fn session_page_starts(library: &LibraryId, book: BookId) -> Option<PageStarts> {
    let (lengths, counted) = remembered::last_normal(&library.0, book.0)?;
    let starts = page_starts(&lengths, &counted);
    starts
        .chapters
        .iter()
        .all(Option::is_some)
        .then_some(starts)
}

impl ReaderLayoutPages {
    /// The pages of `starts`, kept by the reader in an earlier session.
    pub fn from_starts(starts: &PageStarts) -> ReaderLayoutPages {
        let counted: HashMap<u32, CountedChapter> = starts
            .chapters
            .iter()
            .enumerate()
            .filter_map(|(chapter, starts)| {
                let starts = starts.clone()?;
                let chapter = u32::try_from(chapter).ok()?;
                Some((
                    chapter,
                    CountedChapter {
                        starts,
                        notes: Vec::new(),
                    },
                ))
            })
            .collect();
        let counts = (0..starts.lengths.len() as u32)
            .map(|c| counted.get(&c).map(|k| k.starts.len()))
            .collect();
        ReaderLayoutPages {
            lengths: starts.lengths.clone(),
            counted,
            counts,
        }
    }

    /// The page of `annotation` in the layout, with the page count of the whole layout.
    /// `None` until every chapter of the layout is counted, and for a highlight without a
    /// chapter. The place in the chapter is the start of its anchor, else its share of the
    /// chapter.
    pub fn page(&self, annotation: &Annotation) -> Option<PageNumber> {
        let total = folio::total_pages(&self.counts)?;
        let chapter = annotation.chapter_index?;
        let counted = self.counted.get(&chapter)?;
        let offset = match &annotation.anchor {
            Some(anchor) => anchor.start,
            None => {
                let length = *self.lengths.get(chapter as usize)? as f32;
                (annotation.chapter_progress.clamp(0.0, 1.0) * length) as u32
            }
        };
        let page = folio::book_page(
            &self.counts,
            chapter as usize,
            counted.page_for_offset(offset),
        )?;
        Some(PageNumber::Estimated {
            page: u32::try_from(page).ok()?,
            of: u32::try_from(total).ok()?,
        })
    }
}

/// `annotation` with the page that the reader shows it on, if `pages` knows it. A printed
/// page from the book's page list stays, and a highlight that this copy of the book does
/// not have gets no page.
pub fn with_reader_page<'a>(
    annotation: &'a Annotation,
    pages: Option<&ReaderLayoutPages>,
) -> Cow<'a, Annotation> {
    if matches!(annotation.page, Some(PageNumber::Print(_))) || annotation.is_unplaced() {
        return Cow::Borrowed(annotation);
    }
    match pages.and_then(|pages| pages.page(annotation)) {
        Some(page) if annotation.page.as_ref() != Some(&page) => {
            let mut shown = annotation.clone();
            shown.page = Some(page);
            Cow::Owned(shown)
        }
        _ => Cow::Borrowed(annotation),
    }
}

pub fn with_reader_pages(
    annotations: &[Annotation],
    pages: Option<&ReaderLayoutPages>,
) -> Vec<Annotation> {
    annotations
        .iter()
        .map(|annotation| with_reader_page(annotation, pages).into_owned())
        .collect()
}

/// The label of a highlight that this copy of the book does not have: "From Kobo".
pub fn unplaced_label(source: &str) -> String {
    ryn_text::text!(
        "book-unplaced-from",
        source = crate::notebook::source_name(source)
    )
}

#[cfg(test)]
#[path = "highlights_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "highlights_colour_export_tests.rs"]
mod colour_export_tests;
