use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::{
    ApiError, BookId, HighlightChange, HighlightColor, LibraryId, PartialBackend, PlacedHighlight,
    ReaderBook, ReaderSettings, RenderChapter,
};

use super::*;
use crate::reader::source::Source;

struct Library(AtomicBool);

impl PartialBackend for Library {
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        if self.0.load(Ordering::Relaxed) {
            return Err(ApiError::other("The other computer is offline."));
        }
        Ok(change.changed(None))
    }
}

fn library(fails: bool) -> Library {
    Library(AtomicBool::new(fails))
}

fn highlight() -> PlacedHighlight {
    PlacedHighlight {
        id: "h".into(),
        start: 0,
        end: 5,
        color: HighlightColor::Yellow,
        note: Some("stored".into()),
    }
}

fn reader(unsaved: &UnsavedNotes) -> ReaderModel {
    let book = ReaderBook {
        book: BookId(7),
        title: "Book".into(),
        chapters: vec!["a".into()],
        chapter_lengths: vec![10],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
        opened_from_device: None,
    };
    let source = Source::Library(LibraryId("lib".into()));
    let mut model = ReaderModel::new(source, book, ReaderSettings::default());
    model.marks.unsaved = unsaved.clone();
    let chapter = RenderChapter {
        highlights: vec![highlight()],
        ..RenderChapter::default()
    };
    model.pages.chapters.insert(0, Arc::new(chapter));
    model
}

fn save(model: &mut ReaderModel, text: &str) -> NoteStore {
    model.open_highlight(&highlight());
    model.begin_note_edit().expect("the popover is open");
    model.save_note(text.into()).expect("a book of a library")
}

fn next_editor(model: &mut ReaderModel) -> Option<String> {
    model.open_highlight(&highlight());
    model.begin_note_edit()
}

#[test]
fn a_failed_store_keeps_the_text_also_for_the_next_reader() {
    let unsaved = UnsavedNotes::default();
    let mut model = reader(&unsaved);
    let note = save(&mut model, "typed");
    assert!(note.run(&library(true)).is_err());
    assert_eq!(
        note.failure().as_deref(),
        Some("The note was not saved. The other computer is offline.")
    );
    assert_eq!(model.reopen_note(&note).as_deref(), Some("typed"));
    drop(model);
    let mut next = reader(&unsaved);
    assert_eq!(next_editor(&mut next).as_deref(), Some("typed"));

    let note = save(&mut next, "typed");
    note.run(&library(false)).unwrap();
    assert_eq!(note.failure(), None);
    assert_eq!(next_editor(&mut next).as_deref(), Some("stored"));
}

#[test]
fn a_saved_text_is_on_its_way_until_its_store_fails() {
    let unsaved = UnsavedNotes::default();
    let mut model = reader(&unsaved);
    let note = save(&mut model, "typed");
    let typed = Some("typed".to_owned());
    assert_eq!(unsaved.on_its_way(&note.target, "h"), typed);
    assert_eq!(unsaved.failed_text(&note.target, "h"), None);
    assert!(note.run(&library(true)).is_err());
    assert_eq!(unsaved.on_its_way(&note.target, "h"), None);
    assert_eq!(unsaved.failed_text(&note.target, "h"), typed);
}

#[test]
fn a_change_back_to_the_old_note_is_stored_after_the_store_before_it_ends() {
    for back in ["stored", ""] {
        let mut model = reader(&UnsavedNotes::default());
        let mut old = highlight();
        old.note = Some(back.into()).filter(|note: &String| !note.is_empty());
        model.open_highlight(&old);
        model.begin_note_edit().expect("the popover is open");
        let first = model.save_note("typed".into()).expect("a store");
        model.open_highlight(&old);
        assert_eq!(model.begin_note_edit().as_deref(), Some("typed"));
        first.run(&library(false)).unwrap();
        let mut now = highlight();
        now.note = Some("typed".into());
        let chapter = RenderChapter {
            highlights: vec![now],
            ..RenderChapter::default()
        };
        model.keep_chapter(0, 1, chapter);
        assert!(model.save_note(back.into()).is_some(), "{back:?}");
    }
}

#[test]
fn a_change_back_to_the_old_note_is_stored_also_if_the_card_closes_without_save() {
    type Close = fn(&mut ReaderModel, &str) -> Option<NoteStore>;
    let closes: [Close; 2] = [ReaderModel::take_typed_note, ReaderModel::leave_popover];
    for close in closes {
        for ends_before_the_close in [false, true] {
            let mut model = reader(&UnsavedNotes::default());
            let first = save(&mut model, "typed");
            assert_eq!(next_editor(&mut model).as_deref(), Some("typed"));
            if ends_before_the_close {
                first.run(&library(false)).unwrap();
            }
            let back = close(&mut model, "stored").expect("the user changed the note");
            assert_eq!(back.edit.change.note, Some(Some("stored".into())));
        }
    }
}

#[test]
fn the_old_note_typed_over_a_kept_text_is_stored() {
    let mut model = reader(&UnsavedNotes::default());
    let _older = save(&mut model, "first");
    let second = save(&mut model, "second");
    assert!(second.run(&library(true)).is_err());
    assert_eq!(model.reopen_note(&second).as_deref(), Some("second"));
    let back = model.take_typed_note("stored").expect("the text changed");
    assert_eq!(back.edit.change.note, Some(Some("stored".into())));

    let mut model = reader(&UnsavedNotes::default());
    let _on_its_way = save(&mut model, "typed");
    let shown = editor_over(&mut model, Some("newer"));
    assert_eq!(shown.as_deref(), Some("newer\n\ntyped"));
    let back = model.take_typed_note("newer").expect("the text changed");
    assert_eq!(back.edit.change.note, Some(Some("newer".into())));
}

#[test]
fn a_late_answer_does_not_touch_a_newer_text() {
    for late_fails in [false, true] {
        let mut model = reader(&UnsavedNotes::default());
        let first = save(&mut model, "first");
        let second = save(&mut model, "second");
        assert!(second.run(&library(true)).is_err());
        let _ = first.run(&library(late_fails));
        assert_eq!(first.failure(), None);
        assert_eq!(next_editor(&mut model).as_deref(), Some("second"));
    }
}

#[test]
fn only_the_same_highlight_of_the_same_book_has_the_text() {
    let unsaved = UnsavedNotes::default();
    let mut model = reader(&unsaved);
    let _ = save(&mut model, "typed").run(&library(true));
    let mut other = reader(&unsaved);
    other.doc.book.book = BookId(8);
    assert_eq!(next_editor(&mut other).as_deref(), Some("stored"));
}

#[test]
fn only_a_failed_text_is_forgotten() {
    let mut model = reader(&UnsavedNotes::default());
    let note = save(&mut model, "typed");
    model.forget_unsaved_note("h");
    assert_eq!(next_editor(&mut model).as_deref(), Some("typed"));
    let _ = note.run(&library(true));
    model.forget_unsaved_note("another");
    assert_eq!(next_editor(&mut model).as_deref(), Some("typed"));
    model.forget_unsaved_note("h");
    assert_eq!(next_editor(&mut model).as_deref(), Some("stored"));
}

#[test]
fn a_failed_text_that_the_user_empties_does_not_come_back() {
    type Close = fn(&mut ReaderModel, &str) -> Option<NoteStore>;
    let closes: [Close; 2] = [ReaderModel::take_typed_note, ReaderModel::leave_popover];
    for close in closes {
        let mut model = reader(&UnsavedNotes::default());
        let _ = save(&mut model, "typed").run(&library(true));
        assert_eq!(next_editor(&mut model).as_deref(), Some("typed"));
        assert!(close(&mut model, "").is_none());
        assert_eq!(next_editor(&mut model).as_deref(), Some("stored"));
    }
}

#[test]
fn a_highlight_that_the_library_lost_goes_with_its_failed_text_once_the_user_deletes_it() {
    let mut model = reader(&UnsavedNotes::default());
    model.keep_chapter(0, 1, RenderChapter::clone(&model.pages.chapters[&0]));
    let _ = save(&mut model, "typed").run(&library(true));
    next_editor(&mut model);
    model.keep_chapter(0, 2, RenderChapter::default());
    model.marks.popover = None;
    assert_eq!(model.take_closed_gone(), [], "the page keeps the text");
    assert!(model.drop_gone("h"));
    assert_eq!(model.take_closed_gone(), [0], "the chapter loads again");
}

#[test]
fn a_text_like_one_that_the_editor_showed_before_is_a_change() {
    let mut model = reader(&UnsavedNotes::default());
    let _ = save(&mut model, "typed").run(&library(true));
    let both = editor_over(&mut model, Some("newer")).expect("an editor");
    model.forget_unsaved_note("h");
    let now = editor_over(&mut model, Some("newer"));
    assert_eq!(now.as_deref(), Some("newer"));
    assert!(model.take_typed_note(&both).is_some());
}

#[test]
fn cancel_after_a_failed_store_deletes_only_a_highlight_that_add_note_made() {
    for made in [Some("h".to_owned()), None] {
        let mut model = reader(&UnsavedNotes::default());
        let bare = PlacedHighlight {
            note: None,
            ..highlight()
        };
        let chapter = RenderChapter {
            highlights: vec![bare.clone()],
            ..RenderChapter::default()
        };
        model.keep_chapter(0, 1, chapter);
        model.open_highlight(&bare);
        model.marks.made_for_note.clone_from(&made);
        model.begin_note_edit().expect("the popover is open");
        let note = model.save_note("typed".into()).expect("a store");
        assert!(note.run(&library(true)).is_err());
        assert_eq!(model.reopen_note(&note).as_deref(), Some("typed"));
        assert_eq!(model.marks.cancel_note(), made);
    }
}

#[test]
fn the_editor_does_not_open_again_over_something_else() {
    let mut model = reader(&UnsavedNotes::default());
    let note = save(&mut model, "typed");
    let _ = note.run(&library(true));
    model.marks.selection = Some(1..3);
    assert_eq!(model.reopen_note(&note), None);
    model.marks.selection = None;
    model.open_highlight(&highlight());
    assert_eq!(model.reopen_note(&note), None);
    model.marks.popover = None;
    assert_eq!(model.reopen_note(&note).as_deref(), Some("typed"));
}

#[test]
fn an_empty_note_keeps_no_text() {
    let mut model = reader(&UnsavedNotes::default());
    let _ = save(&mut model, "typed").run(&library(true));
    let empty = save(&mut model, " ");
    let _ = empty.run(&library(true));
    assert_eq!(
        empty.failure().as_deref(),
        Some("The note was not saved. The other computer is offline.")
    );
    assert_eq!(next_editor(&mut model).as_deref(), Some("stored"));
    model.marks.popover = None;
    assert_eq!(model.reopen_note(&empty), None);
    let waiting = model.marks.unsaved.stop_at_end(&library(false));
    assert_eq!(waiting, [], "the quit has nothing to store");
}

fn editor_over(model: &mut ReaderModel, note: Option<&str>) -> Option<String> {
    let changed = PlacedHighlight {
        note: note.map(str::to_owned),
        ..highlight()
    };
    model.open_highlight(&changed);
    model.begin_note_edit()
}

#[test]
fn a_kept_text_never_replaces_a_newer_note_unseen() {
    let cases = [(Some("newer"), "newer\n\ntyped"), (None, "typed")];
    for (newer, shown) in cases {
        let mut model = reader(&UnsavedNotes::default());
        let _ = save(&mut model, "typed").run(&library(true));
        assert_eq!(editor_over(&mut model, newer).as_deref(), Some(shown));
        assert!(model.take_typed_note(shown).is_none(), "{newer:?}");
        assert!(model.leave_popover(shown).is_none(), "{newer:?}");
        assert_eq!(editor_over(&mut model, newer).as_deref(), Some(shown));
        let changed = model.take_typed_note("changed").expect("a typed text");
        assert_eq!(changed.edit.change.note, Some(Some("changed".into())));

        let _ = changed.run(&library(true));
        assert_eq!(editor_over(&mut model, newer).as_deref(), Some("changed"));
        assert!(model.take_typed_note("changed").is_some());
    }
}

#[test]
fn a_text_that_was_stored_in_spite_of_an_error_shows_once() {
    let mut model = reader(&UnsavedNotes::default());
    let _ = save(&mut model, "typed").run(&library(true));
    let shown = editor_over(&mut model, Some("typed"));
    assert_eq!(shown.as_deref(), Some("typed"));
    assert!(model.take_typed_note("typed").is_none());
}

#[test]
fn a_text_typed_over_a_text_on_its_way_starts_from_it() {
    let mut model = reader(&UnsavedNotes::default());
    let first = save(&mut model, "first");
    let second = save(&mut model, "second");
    first.run(&library(false)).unwrap();
    assert!(second.run(&library(true)).is_err());
    let shown = editor_over(&mut model, Some("first"));
    assert_eq!(shown.as_deref(), Some("second"));
}

#[test]
fn during_a_late_check_each_text_that_the_user_puts_back_is_a_change() {
    let mut model = reader(&UnsavedNotes::default());
    assert_eq!(next_editor(&mut model).as_deref(), Some("stored"));
    model.begin_check("typed");
    let mut now = highlight();
    now.note = Some("typed".into());
    let chapter = RenderChapter {
        highlights: vec![now],
        ..RenderChapter::default()
    };
    model.keep_chapter(0, 1, chapter);
    assert!(model.save_note("stored".into()).is_some());

    for ends in [false, true] {
        let mut model = reader(&UnsavedNotes::default());
        let failed = save(&mut model, "typed");
        assert!(failed.run(&library(true)).is_err());
        let both = editor_over(&mut model, Some("newer")).expect("an editor");
        model.begin_check("changed");
        if ends {
            let taken = failed.notes.notes.lock().kept[0].note.clone();
            let taken = WaitingNote {
                text: Some("changed".into()),
                ..taken
            };
            assert!(model.note_in_library(Page::Reader, &taken, &both));
            model.end_check();
        }
        assert!(model.take_typed_note(&both).is_some(), "ends: {ends}");
    }
}

#[test]
fn an_editor_that_opens_after_a_late_check_began_starts_without_a_change() {
    let mut model = reader(&UnsavedNotes::default());
    next_editor(&mut model);
    model.begin_check("typed");
    assert_eq!(next_editor(&mut model).as_deref(), Some("stored"));
    assert!(model.take_typed_note("stored").is_none());
}

fn laptop() -> ryn_api::Connection {
    let address = "laptop:7313".into();
    ryn_api::Connection {
        target: ryn_api::Target::AnotherMac { address },
        ..ryn_api::Connection::this_mac("Laptop")
    }
}

/// It takes each text. The app is connected to it.
struct Takes(ryn_api::Connection);

impl PartialBackend for Takes {
    fn computer_of_calls(&self) -> Option<Computer> {
        Some((&self.0).into())
    }

    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        Ok(change.changed(None))
    }
}

#[test]
fn a_reader_that_stays_open_sends_no_note_to_the_next_computer() {
    let unsaved = UnsavedNotes::default();
    let mut of_study = reader(&unsaved.of_shown_computer());
    let typed = save(&mut of_study, "typed");
    assert!(typed.run(&library(true)).is_err());

    unsaved.show_computer(&laptop());
    let mut of_laptop = reader(&unsaved.of_shown_computer());
    assert_eq!(next_editor(&mut of_laptop).as_deref(), Some("stored"));
    let other = save(&mut of_laptop, "of the laptop");
    let takes_all = Takes(laptop());
    assert!(other.run(&takes_all).unwrap().is_some());

    let typed = save(&mut of_study, "typed more");
    assert!(typed.run(&takes_all).is_err(), "the laptop does not get it");
    assert_eq!(
        typed.failure().as_deref(),
        Some("The note was not saved. Connect to the other device first.")
    );
    let study = Computer::default();
    let waiting = unsaved.stop_at_end(&takes_all);
    let waiting = waiting
        .iter()
        .map(|note| (&note.computer, note.text.as_deref()));
    assert_eq!(waiting.collect::<Vec<_>>(), [(&study, Some("typed more"))]);
}

#[test]
fn a_reader_sends_its_note_after_its_computer_shows_again() {
    let unsaved = UnsavedNotes::default();
    let mut of_study = reader(&unsaved.of_shown_computer());
    unsaved.show_computer(&laptop());
    assert!(save(&mut of_study, "typed").run(&Takes(laptop())).is_err());
    let study = ryn_api::Connection::this_mac("Study");
    unsaved.show_computer(&study);
    assert_eq!(next_editor(&mut of_study).as_deref(), Some("typed"));
    let typed = of_study.save_note("typed".into()).expect("a store");
    assert!(typed.run(&Takes(study)).unwrap().is_some());
    assert!(!of_study.marks.unsaved.has_failed());
}

#[test]
fn an_answer_of_one_computer_changes_no_page_of_another_one() {
    let unsaved = UnsavedNotes::default();
    let mut model = reader(&unsaved);
    let mut note = WaitingNote {
        computer: (&laptop()).into(),
        library: LibraryId("lib".into()),
        book: BookId(7),
        highlight: Some("h".into()),
        text: Some("typed".into()),
        replaces: vec![Some("stored".into())],
        joined: Vec::new(),
    };
    let shown = |model: &ReaderModel| {
        let highlight = model.pages.placed_highlight(0, "h").expect("the highlight");
        highlight.note.clone()
    };
    assert!(!model.note_in_library(Page::Reader, &note, ""));
    assert_eq!(shown(&model).as_deref(), Some("stored"));
    note.computer = Computer::default();
    assert!(model.note_in_library(Page::Reader, &note, ""));
    assert_eq!(shown(&model).as_deref(), Some("typed"));
}
