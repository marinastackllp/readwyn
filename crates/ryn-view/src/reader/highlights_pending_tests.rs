use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{
    Annotation, AnnotationKind, ApiError, ApiResult, BookId, ErrorKind, FileId, HighlightColor,
    LibraryId, NewHighlight, PartialBackend, PlacedHighlight, ReaderBook, ReaderSettings,
    RenderChapter,
};

use super::*;
use crate::reader::selection::MenuTarget;
use crate::reader::source::Source;

const REFUSED: &str = "This Mac can only read the library.";

struct Server {
    refuse: Option<ErrorKind>,
    stored: Mutex<Vec<PlacedHighlight>>,
}

impl Server {
    fn storing() -> Server {
        Server {
            refuse: None,
            stored: Mutex::new(Vec::new()),
        }
    }

    fn refusing(kind: ErrorKind) -> Server {
        Server {
            refuse: Some(kind),
            stored: Mutex::new(Vec::new()),
        }
    }
}

impl PartialBackend for Server {
    fn create_highlight(
        &self,
        _library: &LibraryId,
        _book: BookId,
        highlight: &NewHighlight,
    ) -> ApiResult<Annotation> {
        if let Some(kind) = self.refuse {
            return Err(ApiError::new(kind, REFUSED));
        }
        let mut stored = self.stored.lock();
        let id = format!("made-{}", stored.len() + 1);
        stored.push(PlacedHighlight {
            id: id.clone(),
            start: highlight.start,
            end: highlight.end,
            color: highlight.color,
            note: None,
        });
        Ok(annotation(&id, highlight.color))
    }

    fn reader_chapter(
        &self,
        _library: &LibraryId,
        _book: BookId,
        index: u32,
    ) -> ApiResult<RenderChapter> {
        Ok(chapter(index, self.stored.lock().clone()))
    }
}

fn annotation(id: &str, color: HighlightColor) -> Annotation {
    Annotation {
        id: id.into(),
        source: "mac".into(),
        kind: AnnotationKind::Highlight,
        color,
        text: String::new(),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: None,
    }
}

fn chapter(index: u32, highlights: Vec<PlacedHighlight>) -> RenderChapter {
    RenderChapter {
        index,
        path: "a".into(),
        blocks: vec![],
        highlights,
        length: 10,
        ..Default::default()
    }
}

fn reader() -> ReaderModel {
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        ReaderBook {
            opened_from_device: None,
            book: BookId(7),
            title: "Book".into(),
            chapters: vec!["a".into(), "b".into()],
            chapter_lengths: vec![10, 10],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
        },
        ReaderSettings::default(),
    );
    model.pages.chapters.insert(0, Arc::new(chapter(0, vec![])));
    model.marks.selection = Some(2..6);
    model.marks.new_color = HighlightColor::Pink;
    model
}

fn shown(model: &ReaderModel) -> Vec<(String, std::ops::Range<u32>, HighlightColor)> {
    model.pages.chapters[&0]
        .highlights
        .iter()
        .map(|h| (h.id.clone(), h.start..h.end, h.color))
        .collect()
}

fn refusal(server: &Server, request: &HighlightRequest) -> ApiError {
    match highlight_selection(server, request) {
        Ok(_) => panic!("the server refuses the highlight"),
        Err(error) => error,
    }
}

#[test]
fn a_new_highlight_shows_at_once_before_its_store_answers() {
    let mut model = reader();
    let request = model.begin_highlight(0, false).expect("a request");
    assert_eq!(request.number, 1);
    assert_eq!(
        request.target,
        BookTarget {
            library: LibraryId("a".into()),
            book: BookId(7),
        }
    );
    assert_eq!(
        request.highlight,
        NewHighlight {
            chapter: 0,
            start: 2,
            end: 6,
            color: HighlightColor::Pink,
            note: None,
        }
    );
    assert_eq!(request.range(), 2..6);
    assert_eq!(
        shown(&model),
        [(pending_id(1), 2..6, HighlightColor::Pink)],
        "the highlight waits for the reply of the server before it shows"
    );
    assert!(is_pending(&pending_id(1)));
    assert_eq!(model.marks.selection, None, "the selection gives way to it");
    assert_eq!(model.marks.popover, None);
}

#[test]
fn a_server_id_is_never_the_id_of_a_waiting_highlight() {
    assert!(!is_pending("8c1e5a0e-3f4b-4c1d-9a51-6f0d2b7e9c10"));
    assert!(!is_pending("made-1"));
}

#[test]
fn the_stored_highlight_takes_the_place_of_the_waiting_one_and_its_popover_opens() {
    let mut model = reader();
    let server = Server::storing();
    let request = model.begin_highlight(0, false).expect("a request");
    let made = highlight_selection(&server, &request).unwrap();
    assert_eq!(
        model.apply_highlight_selection(made, false),
        NewHighlightApplied::Shown { edit: false }
    );
    assert_eq!(
        shown(&model),
        [("made-1".to_owned(), 2..6, HighlightColor::Pink)]
    );
    assert_eq!(model.marks.selection, None);
    assert!(model.marks.pending.is_empty());
    assert_eq!(
        model.marks.popover,
        Some(HighlightPopover {
            id: "made-1".into(),
            color: HighlightColor::Pink,
            note: None,
            editing: false,
        })
    );
    assert_eq!(model.marks.made_for_note, None);
}

#[test]
fn add_note_opens_the_editor_of_the_stored_highlight() {
    let mut model = reader();
    let server = Server::storing();
    let request = model.begin_highlight(0, true).expect("a request");
    let made = highlight_selection(&server, &request).unwrap();
    assert_eq!(
        model.apply_highlight_selection(made, false),
        NewHighlightApplied::Shown { edit: true }
    );
    assert_eq!(model.marks.popover.as_ref().map(|p| p.editing), Some(true));
    assert_eq!(model.marks.made_for_note.as_deref(), Some("made-1"));

    model.marks.popover = None;
    model.marks.both_texts = Some("the text of the card before".into());
    model.marks.selection = Some(7..9);
    let request = model.begin_highlight(0, true).expect("a request");
    let made = highlight_selection(&server, &request).unwrap();
    model.apply_highlight_selection(made, false);
    let typed = model.take_typed_note("the text of the card before");
    assert!(typed.is_some(), "the same words are new on this highlight");
}

#[test]
fn a_refused_highlight_goes_and_its_selection_comes_back() {
    for kind in [ErrorKind::Forbidden, ErrorKind::NotFound] {
        let mut model = reader();
        let server = Server::refusing(kind);
        let request = model.begin_highlight(0, false).expect("a request");
        let error = refusal(&server, &request);
        let rolled = model.roll_back_highlight(request.number, &error, false);
        assert!(
            shown(&model).is_empty(),
            "the refused highlight stays on the page"
        );
        assert_eq!(model.marks.selection, Some(2..6));
        assert!(rolled.selection_back);
        assert_eq!(
            rolled.message,
            "The highlight was not saved. This Mac can only read the library."
        );
        assert!(model.marks.pending.is_empty());
        assert_eq!(model.marks.popover, None);
    }
}

#[test]
fn a_refused_highlight_keeps_a_new_selection() {
    let mut model = reader();
    let server = Server::refusing(ErrorKind::Forbidden);
    let request = model.begin_highlight(0, false).expect("a request");
    model.marks.selection = Some(7..9);
    let error = refusal(&server, &request);
    let rolled = model.roll_back_highlight(request.number, &error, false);
    assert!(shown(&model).is_empty());
    assert_eq!(model.marks.selection, Some(7..9));
    assert!(!rolled.selection_back);
}

#[test]
fn a_press_keeps_the_selection_of_a_refused_highlight_away() {
    let mut model = reader();
    let server = Server::refusing(ErrorKind::Forbidden);
    let request = model.begin_highlight(0, false).expect("a request");
    let error = refusal(&server, &request);
    let rolled = model.roll_back_highlight(request.number, &error, true);
    assert!(shown(&model).is_empty());
    assert_eq!(model.marks.selection, None);
    assert!(!rolled.selection_back);
}

#[test]
fn a_stale_reply_does_not_open_the_popover_of_the_first_highlight() {
    let mut model = reader();
    let server = Server::storing();
    let first = model.begin_highlight(0, false).expect("a first request");
    model.marks.selection = Some(7..9);
    model.marks.new_color = HighlightColor::Blue;
    let second = model.begin_highlight(0, false).expect("a second request");
    assert_eq!(second.number, 2);

    let made = highlight_selection(&server, &first).unwrap();
    assert_eq!(
        model.apply_highlight_selection(made, false),
        NewHighlightApplied::Stale
    );
    assert_eq!(model.marks.popover, None);
    assert_eq!(
        shown(&model),
        [
            ("made-1".to_owned(), 2..6, HighlightColor::Pink),
            (pending_id(2), 7..9, HighlightColor::Blue),
        ]
    );

    let made = highlight_selection(&server, &second).unwrap();
    assert_eq!(
        model.apply_highlight_selection(made, false),
        NewHighlightApplied::Shown { edit: false }
    );
    assert_eq!(
        shown(&model),
        [
            ("made-1".to_owned(), 2..6, HighlightColor::Pink),
            ("made-2".to_owned(), 7..9, HighlightColor::Blue),
        ]
    );
    assert_eq!(
        model.marks.popover.as_ref().map(|p| p.id.as_str()),
        Some("made-2")
    );
}

#[test]
fn a_refused_older_highlight_leaves_the_newer_one_and_the_selection_away() {
    let mut model = reader();
    let server = Server::refusing(ErrorKind::Forbidden);
    let first = model.begin_highlight(0, false).expect("a first request");
    model.marks.selection = Some(7..9);
    let second = model.begin_highlight(0, false).expect("a second request");
    let error = refusal(&server, &first);
    let rolled = model.roll_back_highlight(first.number, &error, false);
    assert_eq!(shown(&model), [(pending_id(2), 7..9, HighlightColor::Pink)]);
    assert_eq!(model.marks.selection, None);
    assert!(!rolled.selection_back);
    assert_eq!(model.marks.pending.len(), 1);
    assert_eq!(model.marks.pending[0].number, second.number);
}

#[test]
fn a_new_popover_keeps_the_popover_of_the_stored_highlight_closed() {
    let mut model = reader();
    let server = Server::storing();
    let request = model.begin_highlight(0, false).expect("a request");
    assert!(model.open_highlight(&PlacedHighlight {
        id: "other".into(),
        start: 0,
        end: 1,
        color: HighlightColor::Green,
        note: None,
    }));
    let made = highlight_selection(&server, &request).unwrap();
    assert_eq!(
        model.apply_highlight_selection(made, false),
        NewHighlightApplied::Stale
    );
    assert_eq!(
        model.marks.popover.as_ref().map(|p| p.id.as_str()),
        Some("other")
    );
    assert_eq!(
        shown(&model),
        [("made-1".to_owned(), 2..6, HighlightColor::Pink)]
    );
}

#[test]
fn a_read_of_the_chapter_before_the_store_keeps_the_waiting_highlight() {
    let mut model = reader();
    model.begin_highlight(0, false).expect("a request");
    model.keep_chapter(0, 1, chapter(0, vec![]));
    assert_eq!(shown(&model), [(pending_id(1), 2..6, HighlightColor::Pink)]);
}

#[test]
fn a_read_that_ends_out_of_order_shows_a_stored_highlight_once() {
    let server = Server::storing();
    let read = |model: &ReaderModel| {
        read_chapter(&model.pages.reads, || {
            server.reader_chapter(&LibraryId("a".into()), BookId(7), 0)
        })
        .unwrap()
    };
    let once = [("made-1".to_owned(), 2..6, HighlightColor::Pink)];

    let mut early = reader();
    let (before, number) = read(&early);
    let request = early.begin_highlight(0, false).expect("a request");
    let made = highlight_selection(&server, &request).unwrap();
    early.apply_highlight_selection(made, false);
    early.keep_chapter(0, number, before);
    assert_eq!(shown(&early), once, "a read from before the store");

    server.stored.lock().clear();
    let mut late = reader();
    let request = late.begin_highlight(0, false).expect("a request");
    let made = highlight_selection(&server, &request).unwrap();
    let (after, number) = read(&late);
    late.keep_chapter(0, number, after);
    late.apply_highlight_selection(made, false);
    assert_eq!(shown(&late), once, "a read before the reply of the store");
}

#[test]
fn a_waiting_highlight_has_no_popover_and_no_menu() {
    let mut model = reader();
    model.begin_highlight(0, false).expect("a request");
    let waiting = model.pages.chapters[&0].highlights[0].clone();
    assert!(!model.open_highlight(&waiting));
    assert_eq!(model.marks.popover, None);
    assert_eq!(
        model.menu_target(0, 3, None, |_| 2..6),
        MenuTarget::Selection(2..6),
        "the menu of a waiting highlight edits a highlight that the server does not know"
    );
}

#[test]
fn private_reading_a_file_and_no_selection_make_no_highlight() {
    let mut private = reader();
    private.doc.private = true;
    let mut file = reader();
    file.doc.source = Source::File(FileId(1));
    for mut model in [private, file] {
        assert!(model.begin_highlight(0, false).is_none());
        assert!(shown(&model).is_empty());
        assert_eq!(model.marks.selection, Some(2..6));
    }

    let mut none = reader();
    none.marks.selection = None;
    assert!(none.begin_highlight(0, false).is_none());
    assert!(shown(&none).is_empty());
    assert_eq!(none.marks.highlight_serial, 0);
}

#[test]
fn a_new_selection_keeps_the_popover_of_the_stored_highlight_closed() {
    let mut model = reader();
    let server = Server::storing();
    let request = model.begin_highlight(0, true).expect("a request");
    model.marks.selection = Some(7..9);
    let made = highlight_selection(&server, &request).unwrap();
    assert_eq!(
        model.apply_highlight_selection(made, false),
        NewHighlightApplied::Stale
    );
    assert_eq!(model.marks.selection, Some(7..9));
    assert_eq!(model.marks.popover, None);
    assert_eq!(model.marks.made_for_note, None);
    assert_eq!(
        shown(&model),
        [("made-1".to_owned(), 2..6, HighlightColor::Pink)]
    );
}

#[test]
fn a_new_press_keeps_the_popover_of_the_stored_highlight_closed() {
    let mut model = reader();
    let server = Server::storing();
    let request = model.begin_highlight(0, false).expect("a request");
    let made = highlight_selection(&server, &request).unwrap();
    assert_eq!(
        model.apply_highlight_selection(made, true),
        NewHighlightApplied::Stale
    );
    assert_eq!(model.marks.selection, None);
    assert_eq!(model.marks.popover, None);
    assert!(model.marks.pending.is_empty());
}

#[test]
fn the_menu_of_another_highlight_keeps_the_popover_and_the_selection_of_a_new_one_away() {
    let menu = MenuTarget::Highlight {
        id: "other".into(),
        range: 0..1,
        has_note: false,
    };
    let mut stored = reader();
    let server = Server::storing();
    let request = stored.begin_highlight(0, true).expect("a request");
    stored.marks.select_menu_target(&menu);
    let made = highlight_selection(&server, &request).unwrap();
    assert_eq!(
        stored.apply_highlight_selection(made, false),
        NewHighlightApplied::Stale
    );
    assert_eq!(stored.marks.popover, None);
    assert_eq!(
        shown(&stored),
        [("made-1".to_owned(), 2..6, HighlightColor::Pink)]
    );

    let mut refused = reader();
    let server = Server::refusing(ErrorKind::Forbidden);
    let request = refused.begin_highlight(0, false).expect("a request");
    refused.marks.select_menu_target(&menu);
    let error = refusal(&server, &request);
    let rolled = refused.roll_back_highlight(request.number, &error, false);
    assert!(!rolled.selection_back);
    assert_eq!(refused.marks.selection, None);
}
