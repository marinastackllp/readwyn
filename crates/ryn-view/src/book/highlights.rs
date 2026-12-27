use std::borrow::Cow;
use std::collections::HashMap;

use ryn_api::{
    Annotation, BookDetail, BookId, ExportFormat, HighlightColor, LibraryId, PageNumber, PageStarts,
};

use super::NoteEdit;
use super::picked_colours::is_new_colour;
use crate::notebook::NotebookState;
use crate::notebook::state::{ExportRequest, HighlightSearch};
use crate::reader::folio;
use crate::reader::model::{CountedChapter, remembered};
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedHighlight {
    /// The index in the list that the front end gave.
    pub index: usize,
    /// Only the first highlight of each group has it.
    pub chapter: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct HighlightSections {
    pub searched: Vec<Annotation>,
    pub color: Option<HighlightColor>,
    pub placed: Vec<PlacedHighlight>,
    pub unplaced: Vec<usize>,
}

impl HighlightSections {
    pub fn total(&self) -> usize {
        self.placed.len() + self.unplaced.len()
    }
}

/// Without this, the row of a list of one says no key.
pub fn row_description(annotation: &Annotation, place: usize, count: usize) -> String {
    if place == 1 && count == 1 {
        return ryn_text::text!(
            "book-highlight-one-keys",
            highlight = crate::notebook::highlight_description(annotation)
        );
    }
    crate::notebook::highlight_row_description(annotation, place, count)
}

/// Return on the tab puts the focus on the first row, and nothing else names the buttons before the
/// list.
pub fn book_row_description(annotation: &Annotation, place: usize, count: usize) -> String {
    let said = row_description(annotation, place, count);
    if place == 1 {
        ryn_text::text!("notebook-book-first-row", highlight = said)
    } else {
        said
    }
}

pub fn colour_label(colour: HighlightColor) -> String {
    ryn_text::text!("notebook-highlight-colour", colour = colour.label())
}

pub fn colour_edit(
    annotation: &Annotation,
    last: Option<HighlightColor>,
    colour: HighlightColor,
) -> Option<NoteEdit> {
    is_new_colour(annotation.color, last, colour)
        .then(|| NoteEdit::color(annotation.id.clone(), colour))
}

pub fn colour_saved(colour: HighlightColor) -> String {
    ryn_text::text!("reader-highlight-colour-saved", colour = colour.label())
}

pub fn export_heading(count: usize) -> String {
    ryn_text::text!("notebook-export-count", count = count)
}

pub fn export_item(format: ExportFormat) -> String {
    ryn_text::text!("notebook-export-format", format = format.label())
}

pub fn export_file_name(detail: &BookDetail, format: ExportFormat) -> String {
    ryn_api::notebook::export_highlights(detail, format).file_name
}

impl ViewState {
    pub fn highlight_pages(&self, book: BookId) -> Option<ReaderLayoutPages> {
        let target = self.page_starts_request(book)?;
        book_layout_pages(&target.library, book, self.book.page_starts_of(&target))
    }

    /// Exports all the highlights, also while a colour chip narrows the list, as "Copy all" does.
    pub fn export_request(&self, book: BookId, format: ExportFormat) -> Option<ExportRequest> {
        Some(ExportRequest {
            library: self.library.current.clone()?,
            book,
            format,
            pages: self.highlight_pages(book),
        })
    }

    pub fn highlights_copy_text(&self) -> Option<String> {
        let dialog = self.shown_highlights()?;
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

/// `search` is `None` outside the Notebook.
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
    let mut no_chapter = Vec::new();
    for (index, annotation) in searched {
        if sections.color.is_some() && !notebook.notebook_shows(annotation) {
            continue;
        }
        if annotation.is_unplaced() {
            sections.unplaced.push(index);
            continue;
        }
        if annotation.has_no_known_chapter() {
            no_chapter.push(index);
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
    let group = no_chapter.into_iter().enumerate();
    sections
        .placed
        .extend(group.map(|(at, index)| PlacedHighlight {
            index,
            chapter: (at == 0).then(|| ryn_text::text!("book-no-chapter").to_owned()),
        }));
    sections
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReaderLayoutPages {
    paths: Vec<String>,
    lengths: Vec<u32>,
    counted: HashMap<u32, CountedChapter>,
    /// `None`: the chapter is not counted yet.
    counts: Vec<Option<usize>>,
}

pub fn reader_layout_pages(library: &LibraryId, book: BookId) -> Option<ReaderLayoutPages> {
    let (key, counted) = remembered::last(&library.0, book.0)?;
    let counts = (0..key.lengths.len() as u32)
        .map(|c| counted.get(&c).map(|k| k.starts.len()))
        .collect();
    Some(ReaderLayoutPages {
        paths: key.paths,
        lengths: key.lengths,
        counted,
        counts,
    })
}

pub fn book_layout_pages(
    library: &LibraryId,
    book: BookId,
    kept: Option<&PageStarts>,
) -> Option<ReaderLayoutPages> {
    reader_layout_pages(library, book).or_else(|| kept.map(ReaderLayoutPages::from_starts))
}

pub fn page_starts(
    paths: &[String],
    lengths: &[u32],
    counted: &HashMap<u32, CountedChapter>,
) -> PageStarts {
    PageStarts {
        paths: paths.to_vec(),
        lengths: lengths.to_vec(),
        chapters: (0..lengths.len() as u32)
            .map(|c| counted.get(&c).map(|k| k.starts.clone()))
            .collect(),
    }
}

pub fn session_page_starts(library: &LibraryId, book: BookId) -> Option<PageStarts> {
    let (key, counted) = remembered::last_normal(&library.0, book.0)?;
    let starts = page_starts(&key.paths, &key.lengths, &counted);
    starts
        .chapters
        .iter()
        .all(Option::is_some)
        .then_some(starts)
}

impl ReaderLayoutPages {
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
            paths: starts.paths.clone(),
            lengths: starts.lengths.clone(),
            counted,
            counts,
        }
    }

    pub fn page(&self, annotation: &Annotation) -> Option<PageNumber> {
        let total = folio::total_pages(&self.counts)?;
        let chapter = match &annotation.anchor {
            Some(_) => ryn_api::notebook::anchor_chapter(&self.paths, annotation)?,
            None => annotation.chapter_index?,
        };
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
