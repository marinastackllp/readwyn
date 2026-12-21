//! Highlights made in the reader. They are stored like Kobo highlights, with the source
//! `mac`, a durable anchor in the library EPUB, the context, the footnotes, and the page.

use ryn_api::notebook::clean_note;
use ryn_api::{
    Annotation, AnnotationKind, ApiError, ApiResult, BookId, HighlightChange, LibraryId,
    NewHighlight, SOURCE_MAC,
};
use ryn_host::store::{append, detail_without_notes, live_book, store_error};
use ryn_reader::MovedHighlight;
use ryn_store::{Event, Store};

use crate::ReadingHost;

fn kind(note: &Option<String>) -> AnnotationKind {
    if note.is_some() {
        AnnotationKind::Note
    } else {
        AnnotationKind::Highlight
    }
}

impl dyn ReadingHost + '_ {
    pub fn make_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        new: &NewHighlight,
    ) -> ApiResult<Annotation> {
        let (doc, hash) = self.open_doc_recent(library, book)?;
        let doc = doc.lock();
        let index = new.chapter as usize;
        let path = doc
            .chapters()
            .get(index)
            .cloned()
            // Not UI text: an error for developers: the reader asks only for a chapter of the book.
            .ok_or_else(|| ApiError::invalid(format!("the book has no chapter {index}")))?;
        let chapter = doc
            .chapter_text(index)
            // Not UI text: an error for developers: each chapter has text.
            .ok_or_else(|| ApiError::invalid(format!("chapter {index} has no text")))?;
        let (mut start, mut end) = (new.start as usize, new.end as usize);
        if start >= end || end > chapter.len() {
            // Not UI text: an error for developers: the reader makes no empty highlight.
            return Err(ApiError::invalid("the selection has no text"));
        }
        // Spaces at the ends of the selection are not part of the highlight.
        let selected: Vec<char> = chapter.slice(start..end).chars().collect();
        let leading = selected.iter().take_while(|c| **c == ' ').count();
        let trailing = selected.iter().rev().take_while(|c| **c == ' ').count();
        if leading == selected.len() {
            // Not UI text: the same error.
            return Err(ApiError::invalid("the selection has no text"));
        }
        start += leading;
        end -= trailing;
        // The text that the reader shows: not the text that the markup hides, such as a
        // footnote or the readings of ruby (`docs/storage.md`, "Highlight anchors").
        let text = chapter.shown_slice(start..end);
        if text.is_empty() {
            // Not UI text: the same error.
            return Err(ApiError::invalid("the selection has no text"));
        }
        let anchor = ryn_formats::make_anchor(&path, chapter, start..end, &hash);
        let (context, location) = doc
            .capture(index, start..end)
            // Not UI text: an error for developers: a highlight in a chapter has a context.
            .ok_or_else(|| ApiError::other("the highlight has no context"))?;
        let chapter_title = doc.chapter_title(index, start as u32);
        let progress = start as f32 / chapter.len().max(1) as f32;
        drop(doc);
        let id = uuid::Uuid::new_v4().hyphenated().to_string();
        let note = clean_note(new.note.clone());
        self.with_store(library, |store| {
            let page_count = detail_without_notes(store, book)?.page_count;
            let now = store.now();
            append(
                store,
                vec![Event::AnnotationSet {
                    book,
                    id: id.clone(),
                    kind: kind(&note),
                    text,
                    note,
                    chapter_title,
                    chapter_index: Some(index as u32),
                    chapter_progress: progress,
                    position: String::new(),
                    created: Some(now),
                    modified: Some(now),
                    source: SOURCE_MAC.to_owned(),
                    color: new.color,
                    context: Some(context),
                    anchor: Some(anchor),
                    location: Some(location),
                }],
            )?;
            found(store, book, &id, page_count)
        })
    }

    pub fn change_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            // A highlight that a merge moved is on the kept book.
            let book = live_book(store, book)?;
            let current = find(store, book, id)?;
            // A field that the change does not name keeps its stored value.
            let (note, color) = change.applied(current.note.clone(), current.color);
            let position = store
                .cache()
                .annotation_position(book, id)
                .map_err(store_error)?
                .unwrap_or_default();
            let note = clean_note(note);
            append(
                store,
                vec![Event::AnnotationSet {
                    book,
                    id: id.to_owned(),
                    kind: kind(&note),
                    text: current.text,
                    note,
                    chapter_title: current.chapter_title,
                    chapter_index: current.chapter_index,
                    chapter_progress: current.chapter_progress,
                    position,
                    created: current.created,
                    modified: Some(store.now()),
                    source: current.source,
                    color,
                    context: current.context,
                    anchor: current.anchor,
                    location: current.location,
                }],
            )
        })
    }

    /// Deletes the highlight `id` of `book`. A highlight that is gone already is deleted:
    /// the call works and writes no record. Two copies of the app (or a window and the other
    /// Mac) can delete one highlight at the same time, and the second delete finds the
    /// change done. A delete for a book that is not there gives an error.
    pub fn remove_highlight(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.with_store(library, |store| {
            // A highlight of a book that a merge removed is on the kept book.
            let book = live_book(store, book)?;
            if store
                .cache()
                .annotation(book, id)
                .map_err(store_error)?
                .is_none()
            {
                return Ok(());
            }
            append(
                store,
                vec![Event::AnnotationRemoved {
                    book,
                    id: id.to_owned(),
                }],
            )
        })
    }
}

impl dyn ReadingHost + '_ {
    /// Stores each highlight of `moved` at the place where the reader found it: a record
    /// with its new anchor and its new location, and the other fields as they are. The
    /// move is not a change of the user, so `modified` stays. A highlight whose stored
    /// anchor is no longer the anchor that the reader placed (a change since the read, or
    /// a removal) is left as it is (`docs/storage.md`, "Highlight anchors").
    pub(crate) fn store_moved_highlights(
        &self,
        library: &LibraryId,
        book: BookId,
        moved: &[MovedHighlight],
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            let mut events = Vec::new();
            for highlight in moved {
                let Some(current) = store
                    .cache()
                    .annotation(book, &highlight.id)
                    .map_err(store_error)?
                else {
                    continue;
                };
                if current.anchor.as_ref() != Some(&highlight.from) {
                    continue;
                }
                let position = store
                    .cache()
                    .annotation_position(book, &highlight.id)
                    .map_err(store_error)?
                    .unwrap_or_default();
                events.push(Event::AnnotationSet {
                    book,
                    id: current.id,
                    kind: current.kind,
                    text: current.text,
                    note: current.note,
                    chapter_title: current.chapter_title,
                    chapter_index: current.chapter_index,
                    chapter_progress: current.chapter_progress,
                    position,
                    created: current.created,
                    modified: current.modified,
                    source: current.source,
                    color: current.color,
                    context: current.context,
                    anchor: Some(highlight.to.clone()),
                    location: highlight.location.clone().or(current.location),
                });
            }
            if events.is_empty() {
                return Ok(());
            }
            append(store, events)
        })
    }

    /// Stores a deleted annotation again with its ID and its fields: the Undo of a
    /// delete, and a highlight that another Mac made while it could not reach this one.
    /// The device's own position is not part of an [`Annotation`]; it stays empty.
    ///
    /// If the book has a highlight with that ID, nothing changes: a highlight that a Mac
    /// sends again after a lost answer keeps the note and the colour that it got since.
    /// A highlight of a book that a merge removed goes to the kept book.
    pub fn put_back_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        annotation: &Annotation,
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            let book = live_book(store, book)?;
            detail_without_notes(store, book)?;
            // The one row of the highlight: the cost of a call does not grow with the
            // highlights of the book (`docs/security.md`).
            if store
                .cache()
                .annotation(book, &annotation.id)
                .map_err(store_error)?
                .is_some()
            {
                return Ok(());
            }
            let a = annotation.clone();
            append(
                store,
                vec![Event::AnnotationSet {
                    book,
                    id: a.id,
                    kind: a.kind,
                    text: a.text,
                    note: a.note,
                    chapter_title: a.chapter_title,
                    chapter_index: a.chapter_index,
                    chapter_progress: a.chapter_progress,
                    position: String::new(),
                    created: a.created,
                    modified: a.modified,
                    source: a.source,
                    color: a.color,
                    context: a.context,
                    anchor: a.anchor,
                    location: a.location,
                }],
            )
        })
    }
}

/// The annotation `id` of a book, with its page.
fn find(store: &Store, book: BookId, id: &str) -> ApiResult<Annotation> {
    let page_count = detail_without_notes(store, book)?.page_count;
    found(store, book, id, page_count)
}

/// The annotation `id` of a book whose page count is `page_count`, with its page. It reads
/// the one row of the annotation, so a call on one highlight costs the same however many
/// highlights the book has (`docs/security.md`).
fn found(store: &Store, book: BookId, id: &str, page_count: Option<u32>) -> ApiResult<Annotation> {
    let mut annotation = store
        .cache()
        .annotation(book, id)
        .map_err(store_error)?
        // Not UI text: an error for developers: the app names only a highlight of the list.
        .ok_or_else(|| ApiError::not_found(format!("no highlight {id}")))?;
    annotation.page = annotation
        .location
        .as_ref()
        .map(|l| ryn_host::reading::page_number(l, page_count));
    Ok(annotation)
}
