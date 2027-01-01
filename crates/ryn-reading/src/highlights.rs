use ryn_api::notebook::clean_note;
use ryn_api::{
    Annotation, AnnotationKind, ApiError, ApiResult, BookId, ChangedNote, ErrorKind,
    HighlightChange, HighlightColor, LibraryId, NewHighlight, Queued, SOURCE_MAC, Timestamp,
    join_notes,
};
use ryn_host::store::{append, detail_without_notes, live_book, store_error};
use ryn_reader::MovedHighlight;
use ryn_store::{Event, Store, highlight_versions};

use crate::ReadingHost;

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
        let (range, text) = chapter
            .highlighted(new.start as usize..new.end as usize)
            // Not UI text: an error for developers.
            .ok_or_else(|| ApiError::invalid("the selection has no text"))?;
        let anchor = ryn_formats::make_anchor(&path, chapter, range.clone(), &hash);
        let (context, location) = doc
            .capture(index, range.clone())
            // Not UI text: an error for developers: a highlight in a chapter has a context.
            .ok_or_else(|| ApiError::other("the highlight has no context"))?;
        let chapter_title = doc.chapter_title(index, range.start as u32);
        let progress = range.start as f32 / chapter.len().max(1) as f32;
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
                    kind: AnnotationKind::of_note(note.as_deref()),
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
    ) -> ApiResult<ChangedNote> {
        let changed = self.with_store(library, |store| change_stored(store, book, id, change));
        let text = change.note.clone().flatten();
        match changed {
            Err(error)
                if error.kind == ErrorKind::NotFound
                    && change.brings_back
                    && clean_note(text).is_some() =>
            {
                self.change_deleted(library, book, id, change)
            }
            changed => changed,
        }
    }

    fn change_deleted(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<ChangedNote> {
        self.with_versions(library, id, |store, versions| {
            let gone = match change_stored(store, book, id, change) {
                Err(error) if error.kind == ErrorKind::NotFound => error,
                changed => return changed,
            };
            let live = live_book(store, book)?;
            let Some(last) = versions_in(store, live, versions)?.pop() else {
                return Err(gone);
            };
            let mut changed = ChangedNote::default();
            let back = put_in(last, live, store.now(), |note, color| {
                changed.before.clone_from(&note);
                let (note, color) = change.applied(note, color);
                changed.now = clean_note(note);
                (changed.now.clone(), color)
            });
            append(store, vec![back])?;
            Ok(changed)
        })
    }

    /// The library made the `change` earlier.
    pub fn note_of_made_change(&self, change: &Queued) -> ApiResult<ChangedNote> {
        let Queued::Update { id, .. } = change else {
            return Ok(ChangedNote::default());
        };
        let (library, book) = change.book();
        let found = self.with_store(library, |store| find(store, live_book(store, book)?, id));
        let note = match found {
            Err(error) if error.kind == ErrorKind::NotFound => None,
            found => found?.note,
        };
        Ok(ChangedNote {
            before: note.clone(),
            now: note,
        })
    }

    pub fn remove_highlight(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.with_store(library, |store| {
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
    /// The move is not a change of the user, so `modified` stays.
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

    /// A Mac sends a highlight again after a lost answer. The stored one stays: it can have a newer
    /// note or colour.
    pub fn put_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        annotation: &Annotation,
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            put_back(store, book, annotation, |_, _| Ok(None))
        })
    }

    /// The Undo of a delete. The log has what the library deleted: `copy`, which the app showed, can
    /// be older.
    pub fn put_back_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        copy: &Annotation,
    ) -> ApiResult<()> {
        self.with_versions(library, &copy.id, |store, versions| {
            put_back(store, book, copy, |store, book| {
                let versions = versions_in(store, book, versions)?;
                Ok(deleted_version(versions, book, copy, store.now()))
            })
        })
    }

    /// `make` gets each version of the highlight `id` in the log, the oldest first.
    fn with_versions<T>(
        &self,
        library: &LibraryId,
        id: &str,
        make: impl Fn(&mut Store, Vec<Event>) -> ApiResult<T>,
    ) -> ApiResult<T> {
        loop {
            let (data_dir, removed) = self.with_store(library, |store| {
                Ok((
                    store.data_dir().to_owned(),
                    store.highlight_removed_version(),
                ))
            })?;
            // Outside the lock of the library: the read takes about 7 ms for 1 MB of the log.
            let versions = highlight_versions(&data_dir, id).map_err(store_error)?;
            let made = self.with_store(library, |store| {
                if store.highlight_removed_version() != removed {
                    return Ok(None);
                }
                make(store, versions).map(Some)
            })?;
            if let Some(made) = made {
                return Ok(made);
            }
        }
    }
}

/// Without the versions of a book that did not merge into the book `live`.
fn versions_in(store: &Store, live: BookId, versions: Vec<Event>) -> ApiResult<Vec<Event>> {
    let mut of_book = Vec::new();
    for version in versions {
        let of = version.book().unwrap_or(live);
        if store.cache().end_of_merges(of).map_err(store_error)? == live {
            of_book.push(version);
        }
    }
    Ok(of_book)
}

fn change_stored(
    store: &mut Store,
    book: BookId,
    id: &str,
    change: &HighlightChange,
) -> ApiResult<ChangedNote> {
    let book = live_book(store, book)?;
    let current = find(store, book, id)?;
    let (note, color) = change.applied(current.note.clone(), current.color);
    let position = store
        .cache()
        .annotation_position(book, id)
        .map_err(store_error)?
        .unwrap_or_default();
    let note = clean_note(note);
    let changed = ChangedNote {
        before: current.note,
        now: note.clone(),
    };
    append(
        store,
        vec![Event::AnnotationSet {
            book,
            id: id.to_owned(),
            kind: AnnotationKind::of_note(note.as_deref()),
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
    )?;
    Ok(changed)
}

fn put_back(
    store: &mut Store,
    book: BookId,
    annotation: &Annotation,
    deleted: impl FnOnce(&Store, BookId) -> ApiResult<Option<Event>>,
) -> ApiResult<()> {
    let book = live_book(store, book)?;
    detail_without_notes(store, book)?;
    if store
        .cache()
        .annotation(book, &annotation.id)
        .map_err(store_error)?
        .is_some()
    {
        return Ok(());
    }
    if let Some(deleted) = deleted(store, book)? {
        return append(store, vec![deleted]);
    }
    let a = annotation.clone();
    let note = clean_note(a.note);
    append(
        store,
        vec![Event::AnnotationSet {
            book,
            id: a.id,
            kind: AnnotationKind::of_note(note.as_deref()),
            text: a.text,
            note,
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
}

/// A note or a colour of `copy` that no version has is a change that the library refused, because
/// another Mac deleted the highlight first.
fn deleted_version(
    versions: Vec<Event>,
    live: BookId,
    copy: &Annotation,
    now: Timestamp,
) -> Option<Event> {
    let copy_note = clean_note(copy.note.clone());
    let had_note = versions
        .iter()
        .any(|v| matches!(v, Event::AnnotationSet { note, .. } if *note == copy_note));
    let had_color = versions
        .iter()
        .any(|v| matches!(v, Event::AnnotationSet { color, .. } if *color == copy.color));
    let last = versions.into_iter().next_back()?;
    Some(put_in(last, live, now, |note, color| {
        let note = match had_note {
            true => note,
            false => join_notes(note.as_deref(), copy_note.as_deref()),
        };
        (note, if had_color { color } else { copy.color })
    }))
}

/// The `version` of a highlight in the book `live`, with the note and the colour that `change` gives.
fn put_in(
    mut version: Event,
    live: BookId,
    now: Timestamp,
    change: impl FnOnce(Option<String>, HighlightColor) -> (Option<String>, HighlightColor),
) -> Event {
    if let Event::AnnotationSet {
        book,
        kind,
        note,
        color,
        modified,
        ..
    } = &mut version
    {
        *book = live;
        let was = (note.take(), *color);
        (*note, *color) = change(was.0.clone(), was.1);
        *kind = AnnotationKind::of_note(note.as_deref());
        if was != (note.clone(), *color) {
            *modified = Some(now);
        }
    }
    version
}

fn find(store: &Store, book: BookId, id: &str) -> ApiResult<Annotation> {
    let page_count = detail_without_notes(store, book)?.page_count;
    found(store, book, id, page_count)
}

fn found(store: &Store, book: BookId, id: &str, page_count: Option<u32>) -> ApiResult<Annotation> {
    let mut annotation = store
        .cache()
        .annotation(book, id)
        .map_err(store_error)?
        .ok_or_else(|| ApiError::not_found(ryn_text::text!("core-highlight-gone")))?;
    annotation.page = annotation
        .location
        .as_ref()
        .map(|l| ryn_host::reading::page_number(l, page_count));
    Ok(annotation)
}
