use super::super::tests::middlemarch;
use super::*;
use crate::reader::unsaved::UnsavedNotes;
use ryn_api::{
    AnnotationKind, ApiError, ApiResult, HighlightChange, HighlightColor, LibraryId, PartialBackend,
};

fn highlight(id: &str, color: HighlightColor) -> Annotation {
    Annotation {
        id: id.into(),
        source: "kobo".into(),
        kind: AnnotationKind::Highlight,
        color,
        text: format!("text of {id}"),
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

fn detail_of(book: BookId, annotations: Vec<Annotation>) -> BookDetail {
    let mut detail = middlemarch();
    detail.row.id = book;
    detail.annotations = annotations;
    detail
}

#[test]
fn the_dialog_takes_the_book_title_authors_and_annotations() {
    let detail = detail_of(BookId(1), vec![highlight("h1", HighlightColor::Pink)]);
    assert_eq!(
        HighlightsDialog::of(&detail),
        HighlightsDialog {
            book: BookId(1),
            title: "Middlemarch".into(),
            authors: vec!["George Eliot".into()],
            annotations: vec![highlight("h1", HighlightColor::Pink)],
        }
    );
}

#[test]
fn building_the_highlights_of_another_book_clears_the_colour_filter() {
    let mut state = ViewState::default();
    state.notebook.color = Some(HighlightColor::Blue);
    state.build_highlights(&detail_of(BookId(1), vec![]));
    assert_eq!(state.notebook.color, None);
    assert_eq!(state.book.highlights_book(), Some(BookId(1)));

    state.notebook.color = Some(HighlightColor::Blue);
    state.build_highlights(&detail_of(BookId(1), vec![]));
    assert_eq!(state.notebook.color, Some(HighlightColor::Blue));

    state.build_highlights(&detail_of(BookId(2), vec![]));
    assert_eq!(state.notebook.color, None);
    assert_eq!(state.book.highlights_book(), Some(BookId(2)));
}

#[test]
fn the_target_of_the_dialog_needs_a_library_and_an_open_dialog() {
    let mut state = ViewState::default();
    state.build_highlights(&detail_of(BookId(3), vec![]));
    assert_eq!(state.highlight_target(), None);

    state.library.current = Some(LibraryId("a".into()));
    assert_eq!(
        state.highlight_target(),
        Some(BookTarget {
            library: LibraryId("a".into()),
            book: BookId(3),
        })
    );

    state.book.drop_highlights();
    assert_eq!(state.highlight_target(), None);
}

#[test]
fn a_reload_rebuilds_the_dialog_only_if_it_shows_the_book() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    state.build_highlights(&detail_of(
        BookId(1),
        vec![highlight("h1", HighlightColor::Yellow)],
    ));
    let mut reloaded = detail_of(BookId(1), vec![highlight("h2", HighlightColor::Pink)]);
    reloaded.row.title = "Renamed".into();

    let asked = state.annotations_request().expect("the dialog is open");
    assert_eq!(
        state.apply_reloaded_annotations(reloaded, &asked),
        AnnotationsReloaded {
            rebuild: true,
            notebook_books: false,
            kept: vec![None],
        }
    );
    let dialog = state.book.highlights.as_ref().expect("the dialog is open");
    assert_eq!(
        dialog.annotations,
        vec![highlight("h2", HighlightColor::Pink)]
    );
    assert_eq!(dialog.title, "Renamed");

    let other = detail_of(BookId(2), vec![highlight("h3", HighlightColor::Blue)]);
    let mut asked = state.annotations_request().expect("the dialog is open");
    asked.target.book = BookId(2);
    assert_eq!(
        state.apply_reloaded_annotations(other, &asked),
        AnnotationsReloaded::default()
    );
    assert_eq!(
        state.book.loaded_annotations(BookId(1)),
        Some(&[highlight("h2", HighlightColor::Pink)][..])
    );
}

#[test]
fn a_reload_of_the_book_of_the_notebook_reloads_the_notebook_books() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    state.notebook.book = Some(BookId(4));
    state.build_highlights(&detail_of(BookId(4), vec![]));
    let asked = state.annotations_request().expect("the dialog is open");
    state.book.drop_highlights();
    let detail = detail_of(BookId(4), vec![highlight("h1", HighlightColor::Yellow)]);
    assert_eq!(
        state.apply_reloaded_annotations(detail, &asked),
        AnnotationsReloaded {
            rebuild: false,
            notebook_books: true,
            kept: Vec::new(),
        }
    );
    assert_eq!(
        state.notebook.detail.as_ref().map(|d| d.annotations.len()),
        Some(1)
    );
}

#[test]
fn selecting_another_book_closes_the_dialog() {
    let mut book = BookState::default();
    assert!(!book.drop_highlights_of_other(BookId(1)));

    book.highlights = Some(HighlightsDialog::of(&detail_of(BookId(1), vec![])));
    assert!(!book.drop_highlights_of_other(BookId(1)));
    assert_eq!(book.highlights_book(), Some(BookId(1)));

    assert!(book.drop_highlights_of_other(BookId(2)));
    assert_eq!(book.highlights_book(), None);
}

#[test]
fn the_counts_use_the_annotations_of_the_dialog_only_for_its_book() {
    let mut book = BookState::default();
    assert_eq!(book.loaded_annotations(BookId(1)), None);
    book.highlights = Some(HighlightsDialog::of(&detail_of(
        BookId(1),
        vec![highlight("h1", HighlightColor::Yellow)],
    )));
    assert_eq!(
        book.loaded_annotations(BookId(1)).map(<[Annotation]>::len),
        Some(1)
    );
    assert_eq!(book.loaded_annotations(BookId(2)), None);
}

#[test]
fn a_note_edit_takes_the_id_and_only_the_note_and_an_empty_text_removes_the_note() {
    let mut book = BookState::default();
    assert_eq!(book.note_edit(0, "x".into()), None);
    book.highlights = Some(HighlightsDialog::of(&detail_of(
        BookId(1),
        vec![highlight("h1", HighlightColor::Pink)],
    )));
    assert_eq!(
        book.note_edit(0, "A note".into()),
        Some(NoteEdit::note("h1".into(), "A note".into()))
    );
    assert_eq!(
        book.note_edit(0, String::new()).map(|edit| edit.change),
        Some(HighlightChange::note(None))
    );
    assert_eq!(book.note_edit(1, "A note".into()), None);
}

#[test]
fn copy_all_takes_the_title_the_authors_and_each_annotation() {
    let mut state = ViewState::default();
    assert_eq!(state.highlights_copy_text(), None);
    let annotations = vec![
        highlight("h1", HighlightColor::Yellow),
        highlight("h2", HighlightColor::Pink),
    ];
    state.book.highlights = Some(HighlightsDialog::of(&detail_of(
        BookId(1),
        annotations.clone(),
    )));
    assert_eq!(
        state.highlights_copy_text(),
        Some(ryn_api::notebook::annotations_copy_text(
            "Middlemarch",
            &["George Eliot".to_owned()],
            &annotations,
        ))
    );
}

#[test]
fn while_another_book_of_the_notebook_loads_no_highlights_show() {
    let library = LibraryId("home".into());
    let mut state = ViewState {
        screen: Screen::Notebook,
        ..ViewState::default()
    };
    let first = detail_of(BookId(1), vec![highlight("h1", HighlightColor::Yellow)]);
    state.notebook.books = vec![first.row.clone()];
    state.notebook.book = Some(BookId(1));
    state.build_highlights(&first);
    state.notebook.apply_detail(first);
    assert!(state.highlights_copy_text().is_some());

    let asked = state.notebook.begin_select_book(BookId(2), Some(library));
    assert_eq!(state.shown_highlights(), None);
    assert_eq!(state.highlights_copy_text(), None);

    let asked = asked.expect("a library is open");
    let back = state.notebook.apply_select_failed(&asked);
    assert_eq!(back.map(|detail| detail.row.id), Some(BookId(1)));
    assert!(state.highlights_copy_text().is_some());
}

#[test]
fn choosing_a_library_closes_the_dialog_also_if_it_is_the_same_library() {
    let mut state = ViewState::default();
    state.build_highlights(&detail_of(BookId(1), vec![]));
    state.choose_library(LibraryId("work".into()));
    assert_eq!(state.book.highlights_book(), None);
    state.build_highlights(&detail_of(BookId(1), vec![]));
    state.choose_library(LibraryId("work".into()));
    assert_eq!(state.book.highlights_book(), None);
}

#[test]
fn an_older_reload_of_the_same_book_changes_nothing() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    state.notebook.book = Some(BookId(1));
    state.build_highlights(&detail_of(BookId(1), vec![]));
    let older = state.annotations_request().expect("the dialog is open");
    let newer = state.annotations_request().expect("the dialog is open");
    assert_eq!(newer.target.book, BookId(1));

    let two = vec![
        highlight("h1", HighlightColor::Yellow),
        highlight("h2", HighlightColor::Pink),
    ];
    assert!(
        state
            .apply_reloaded_annotations(detail_of(BookId(1), two.clone()), &newer)
            .rebuild
    );
    assert_eq!(
        state.apply_reloaded_annotations(
            detail_of(BookId(1), vec![highlight("h1", HighlightColor::Yellow)]),
            &older,
        ),
        AnnotationsReloaded::default()
    );
    assert_eq!(state.book.loaded_annotations(BookId(1)), Some(&two[..]));
    assert_eq!(
        state.notebook.detail.as_ref().map(|d| d.annotations.len()),
        Some(2)
    );
}

#[test]
fn a_reload_tells_where_each_kept_annotation_was() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    state.build_highlights(&detail_of(
        BookId(1),
        vec![
            highlight("h1", HighlightColor::Yellow),
            highlight("h2", HighlightColor::Pink),
            highlight("h3", HighlightColor::Blue),
        ],
    ));
    let asked = state.annotations_request().expect("the dialog is open");
    let reloaded = detail_of(
        BookId(1),
        vec![
            highlight("h0", HighlightColor::Yellow),
            highlight("h1", HighlightColor::Yellow),
            highlight("h3", HighlightColor::Blue),
        ],
    );
    assert_eq!(
        state.apply_reloaded_annotations(reloaded, &asked).kept,
        vec![None, Some(0), Some(2)]
    );
}

#[test]
fn building_the_highlights_again_tells_where_each_kept_annotation_was() {
    let mut state = ViewState::default();
    let first = detail_of(
        BookId(1),
        vec![
            highlight("h1", HighlightColor::Yellow),
            highlight("h2", HighlightColor::Pink),
        ],
    );
    assert_eq!(state.build_highlights(&first), vec![None, None]);
    let again = detail_of(
        BookId(1),
        vec![
            highlight("h2", HighlightColor::Pink),
            highlight("h3", HighlightColor::Blue),
        ],
    );
    assert_eq!(state.build_highlights(&again), vec![Some(1), None]);
    let other = detail_of(BookId(2), vec![highlight("h2", HighlightColor::Pink)]);
    assert_eq!(state.build_highlights(&other), vec![None]);
}

#[test]
fn the_new_place_of_a_kept_annotation() {
    let kept = vec![None, Some(0), Some(2)];
    assert_eq!(moved_index(&kept, Some(2)), Some(2));
    assert_eq!(moved_index(&kept, Some(0)), Some(1));
    assert_eq!(moved_index(&kept, Some(1)), None);
    assert_eq!(moved_index(&kept, None), None);
}

#[test]
fn the_index_of_an_annotation_of_the_dialog_by_its_id() {
    let mut book = BookState::default();
    assert_eq!(book.dialog_index_of("h2"), None);
    book.highlights = Some(HighlightsDialog::of(&detail_of(
        BookId(1),
        vec![
            highlight("h1", HighlightColor::Yellow),
            highlight("h2", HighlightColor::Pink),
        ],
    )));
    assert_eq!(book.dialog_index_of("h2"), Some(1));
    assert_eq!(book.dialog_index_of("h9"), None);
}

#[test]
fn a_note_that_was_not_stored_stays_for_its_highlight_of_its_library() {
    struct Full;
    impl PartialBackend for Full {
        fn update_highlight(
            &self,
            _: &LibraryId,
            _: BookId,
            _: &str,
            _: &HighlightChange,
        ) -> ApiResult<ryn_api::ChangedNote> {
            Err(ApiError::other("The disk is full."))
        }
    }
    let target = |library: &str| BookTarget {
        library: LibraryId(library.into()),
        book: BookId(1),
    };
    let notes = UnsavedNotes::default().of_book_page();
    let keep = |library: &str, id: &str, text: &str| {
        let edit = NoteEdit::note(id.into(), text.into());
        let store = notes.book_page_note(target(library), edit, Some(None));
        store.run(&Full).unwrap_err();
    };
    assert!(!notes.has_failed());
    keep("a", "h1", "old");
    keep("a", "h1", "new");
    keep("b", "h1", "other library");
    let of_a = target("a");
    assert_eq!(notes.failed_text(&of_a, "h2"), None);
    assert_eq!(notes.failed_text(&of_a, "h1").as_deref(), Some("new"));
    notes.forget(&of_a, "h1");
    assert_eq!(notes.failed_text(&of_a, "h1"), None);
    assert!(notes.has_failed(), "the note of the other library stays");
}

#[test]
fn a_stored_note_shows_in_each_place_of_its_book_and_its_library() {
    let library = |id: &str| Some(LibraryId(id.into()));
    let detail = || {
        let ids = ["h1", "h2"];
        detail_of(
            BookId(1),
            ids.map(|id| highlight(id, HighlightColor::Pink)).into(),
        )
    };
    let notes = |current: &str, book: u64, replaces: Option<&str>| {
        let mut state = ViewState::default();
        state.library.current = library(current);
        state.build_highlights(&detail());
        state.book.detail = Some(detail());
        state.notebook.detail = Some(detail());
        state.show_stored_note(&WaitingNote {
            library: LibraryId("a".into()),
            book: BookId(book),
            highlight: Some("h2".into()),
            text: Some("new".into()),
            replaces: vec![replaces.map(str::to_owned)],
            joined: Vec::new(),
        });
        let shown = state.book.highlights.expect("the dialog").annotations;
        let of_book = state.book.detail.expect("the book").annotations;
        let of_notebook = state.notebook.detail.expect("the book").annotations;
        [shown, of_book, of_notebook].map(|all| all.into_iter().map(|a| a.note).collect::<Vec<_>>())
    };
    let new = vec![None, Some("new".to_owned())];
    assert_eq!(notes("a", 1, None), [new.clone(), new.clone(), new]);
    let others = [("b", 1, None), ("a", 2, None), ("a", 1, Some("older"))];
    for (current, book, replaces) in others {
        let shown = notes(current, book, replaces);
        assert_eq!(shown, [[None, None], [None, None], [None, None]]);
    }
}
