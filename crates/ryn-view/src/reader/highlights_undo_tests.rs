use parking_lot::Mutex;
use ryn_api::{
    Annotation, AnnotationKind, ApiError, ApiResult, BookDetail, BookId, HighlightColor, LibraryId,
    PartialBackend, ReaderBook, ReaderSettings, Timestamp,
};

use super::*;
use crate::reader::source::{Notice, Source};

struct OneBook {
    detail: Mutex<BookDetail>,
    lost: bool,
}

impl PartialBackend for OneBook {
    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        if self.lost {
            return Err(ApiError::other("The library cannot be read."));
        }
        Ok(self.detail.lock().clone())
    }

    fn delete_highlight(&self, _: &LibraryId, _: BookId, id: &str) -> ApiResult<()> {
        self.detail.lock().annotations.retain(|a| a.id != id);
        Ok(())
    }

    fn restore_highlight(&self, _: &LibraryId, _: BookId, put: &Annotation) -> ApiResult<()> {
        self.detail.lock().annotations.push(put.clone());
        Ok(())
    }
}

fn annotation(id: &str, note: Option<&str>) -> Annotation {
    Annotation {
        id: id.into(),
        source: "mac".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Pink,
        text: "the growing good of the world".into(),
        note: note.map(str::to_owned),
        chapter_title: None,
        chapter_index: Some(2),
        chapter_progress: 0.4,
        created: Some(Timestamp(1_780_000_000_000)),
        modified: Some(Timestamp(1_790_000_000_000)),
        context: None,
        anchor: None,
        location: None,
        page: None,
    }
}

fn library(annotations: Vec<Annotation>, lost: bool) -> OneBook {
    let mut detail = crate::book::tests::middlemarch();
    detail.annotations = annotations;
    OneBook {
        detail: Mutex::new(detail),
        lost,
    }
}

fn target() -> BookTarget {
    BookTarget {
        library: LibraryId("home".into()),
        book: BookId(1),
    }
}

#[test]
fn a_delete_gives_the_whole_highlight_to_its_undo() {
    let noted = annotation("h", Some("Ask about the tea"));
    let backend = library(vec![annotation("other", None), noted.clone()], false);
    let undo = delete_highlight_id(&backend, &target(), "h").expect("the delete");
    assert_eq!(backend.detail.lock().annotations.len(), 1);

    let notice = Notice::highlight_deleted(undo, 2);
    assert_eq!(notice.text, "Highlight and its note deleted.");
    assert!(!notice.error);
    let undo = notice.undo.expect("the Undo");
    assert_eq!(undo.chapter, 2);
    crate::book::actions::undo_delete(&backend, &undo.delete.target, &undo.delete.annotation)
        .expect("the Undo");
    assert_eq!(backend.detail.lock().annotations.last(), Some(&noted));

    let failed = Notice::undo_failed("Offline.", undo.clone());
    assert!(failed.error);
    assert_eq!(failed.undo, Some(undo), "the user can try again");
}

#[test]
fn a_library_that_cannot_be_read_deletes_nothing() {
    let backend = library(vec![annotation("h", None)], true);
    assert!(delete_highlight_id(&backend, &target(), "h").is_err());
    assert_eq!(backend.detail.lock().annotations.len(), 1);
}

#[derive(Default)]
struct Calls(Mutex<Vec<&'static str>>);

impl PartialBackend for Calls {
    fn book(&self, _: &LibraryId, _: BookId) -> ApiResult<BookDetail> {
        self.0.lock().push("book");
        Ok(crate::book::tests::middlemarch())
    }

    fn highlight_to_delete(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &Annotation,
    ) -> ApiResult<Option<Annotation>> {
        self.0.lock().push("highlight_to_delete");
        Ok(None)
    }

    fn delete_highlight(&self, _: &LibraryId, _: BookId, _: &str) -> ApiResult<()> {
        self.0.lock().push("delete_highlight");
        Ok(())
    }
}

#[test]
fn a_delete_in_the_reader_reads_the_book_before_a_call_that_sends_the_queue() {
    let calls = Calls::default();
    delete_highlight_id(&calls, &target(), "h").expect("the delete");
    assert_eq!(*calls.0.lock(), ["book", "delete_highlight"]);
}

#[test]
fn a_highlight_that_the_library_does_not_list_has_no_undo() {
    let backend = library(vec![], false);
    let undo = delete_highlight_id(&backend, &target(), "h").expect("the delete");
    let notice = Notice::highlight_deleted(undo, 0);
    assert_eq!(notice.text, "Highlight deleted.");
    assert_eq!(notice.undo, None);
}

fn model() -> ReaderModel {
    ReaderModel::new(
        Source::Library(LibraryId("home".into())),
        ReaderBook {
            opened_from_device: None,
            book: BookId(1),
            title: "Book".into(),
            chapters: vec!["a".into()],
            chapter_lengths: vec![10],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
        },
        ReaderSettings::default(),
    )
}

fn marks(note: Option<&str>, editing: bool) -> ReaderMarks {
    let mut marks = model().marks;
    marks.popover = Some(HighlightPopover {
        id: "h".into(),
        color: HighlightColor::Pink,
        note: note.map(str::to_owned),
        editing,
    });
    marks
}

#[test]
fn a_bar_whose_page_goes_keeps_the_typed_note_and_the_highlight() {
    let again = Some(NoteEdit::note("h".into(), "Read this again".into()));
    for (typed, stored) in [("Read this again", again), (" ", None)] {
        let mut first = marks(None, true);
        first.made_for_note = Some("h".into());
        assert_eq!(first.leave_popover(typed), stored);
        assert_eq!(first.popover, None);
        first.popover = marks(None, true).popover;
        assert_eq!(first.close_popover(), None, "the highlight stays");
    }

    for (note, editing, typed) in [
        (None, true, "  "),
        (Some("Old"), true, "Old"),
        (Some("Old"), true, ""),
        (Some("Old"), false, "a text of an earlier editor"),
    ] {
        let mut marks = marks(note, editing);
        assert_eq!(marks.leave_popover(typed), None, "{note:?} {typed:?}");
        assert_eq!(marks.popover, None);
    }
}

#[test]
fn an_end_that_is_not_cancel_takes_only_a_new_text() {
    let mut first = marks(None, true);
    first.made_for_note = Some("h".into());
    assert_eq!(first.take_typed_note(" "), None);
    assert!(first.popover.is_some());
    assert_eq!(
        first.take_typed_note("Read this again"),
        Some(NoteEdit::note("h".into(), "Read this again".into()))
    );
    assert_eq!(first.popover, None);
    first.popover = marks(None, true).popover;
    assert_eq!(first.close_popover(), None, "the highlight stays");

    let mut empty = marks(None, true);
    empty.made_for_note = Some("h".into());
    assert_eq!(empty.take_typed_note(""), None);
    assert_eq!(empty.close_popover(), Some("h".into()));
}

#[test]
fn a_highlight_is_found_in_its_own_chapter() {
    let mut model = model();
    let chapter = |id: &str| {
        Arc::new(RenderChapter {
            highlights: vec![PlacedHighlight {
                id: id.into(),
                start: 1,
                end: 3,
                color: HighlightColor::Pink,
                note: None,
            }],
            ..RenderChapter::default()
        })
    };
    model.pages.chapters.insert(0, chapter("here"));
    model.pages.chapters.insert(1, chapter("next"));
    assert_eq!(model.chapter_of_highlight("here"), Some(0));
    assert_eq!(model.chapter_of_highlight("next"), Some(1));
    assert_eq!(model.chapter_of_highlight("gone"), None);
    assert!(model.pages.placed_highlight(0, "here").is_some());
    assert!(model.pages.placed_highlight(1, "here").is_none());
}

#[test]
fn a_range_is_on_each_page_that_has_a_part_of_it() {
    let page = Page {
        start: 10,
        end: 20,
        ..Page::default()
    };
    assert!(range_on(&(5..11), &page));
    assert!(range_on(&(19..40), &page));
    assert!(range_on(&(5..40), &page));
    assert!(!range_on(&(5..10), &page));
    assert!(!range_on(&(20..40), &page));
}
