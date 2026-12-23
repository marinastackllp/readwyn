use std::sync::Arc;

use super::*;
use crate::reader::source::Source;
use ryn_api::{AnnotationKind, BookId, FileId, LibraryId, ReaderBook, ReaderSettings};

fn book() -> ReaderBook {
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
    }
}

fn library() -> LibraryId {
    LibraryId("a".into())
}

fn model() -> ReaderModel {
    ReaderModel::new(
        Source::Library(library()),
        book(),
        ReaderSettings::default(),
    )
}

fn marks() -> ReaderMarks {
    model().marks
}

fn popover(note: Option<&str>) -> HighlightPopover {
    HighlightPopover {
        id: "h".into(),
        color: HighlightColor::Yellow,
        note: note.map(str::to_owned),
        editing: false,
    }
}

fn placed(id: &str, start: u32, end: u32) -> PlacedHighlight {
    PlacedHighlight {
        id: id.into(),
        start,
        end,
        color: HighlightColor::Green,
        note: Some("note".into()),
    }
}

fn chapter(highlights: Vec<PlacedHighlight>) -> Arc<RenderChapter> {
    Arc::new(RenderChapter {
        index: 1,
        path: "b".into(),
        blocks: vec![],
        highlights,
        length: 10,
        ..Default::default()
    })
}

fn annotation() -> Annotation {
    Annotation {
        id: "new".into(),
        source: "mac".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Blue,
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

#[test]
fn a_highlight_needs_a_library() {
    let mut file = model();
    file.doc.source = Source::File(FileId(1));
    assert_eq!(file.highlight_target(), None);
    assert_eq!(
        model().highlight_target(),
        Some(BookTarget {
            library: library(),
            book: BookId(7),
        })
    );
}

#[test]
fn the_request_stores_the_selection_in_the_current_colour() {
    let mut model = model();
    model.marks.selection = Some(2..6);
    model.marks.new_color = HighlightColor::Pink;
    let request = model.begin_highlight(1, false).expect("a request");
    assert_eq!(request.target.book, BookId(7));
    assert_eq!(
        request.highlight,
        NewHighlight {
            chapter: 1,
            start: 2,
            end: 6,
            color: HighlightColor::Pink,
            note: None,
        }
    );
    assert_eq!(request.range(), 2..6);
    assert!(Arc::ptr_eq(&request.reads, &model.pages.reads));
}

#[test]
fn no_request_without_a_selection_a_library_or_in_private_reading() {
    assert!(model().begin_highlight(0, false).is_none());

    let mut private = model();
    private.marks.selection = Some(2..6);
    private.doc.private = true;
    assert!(private.begin_highlight(0, false).is_none());

    let mut file = model();
    file.marks.selection = Some(2..6);
    file.doc.source = Source::File(FileId(1));
    assert!(file.begin_highlight(0, false).is_none());
}

#[test]
fn the_popover_of_a_highlight_opens_unless_the_reading_is_private() {
    let mut model = model();
    assert!(model.open_highlight(&placed("h", 1, 3)));
    assert_eq!(
        model.marks.popover,
        Some(HighlightPopover {
            id: "h".into(),
            color: HighlightColor::Green,
            note: Some("note".into()),
            editing: false,
        })
    );

    model.marks.popover = None;
    model.doc.private = true;
    assert!(!model.open_highlight(&placed("h", 1, 3)));
    assert_eq!(model.marks.popover, None);
}

#[test]
fn an_empty_range_selects_nothing() {
    let mut marks = marks();
    assert!(marks.select(2..6));
    assert_eq!(marks.selection, Some(2..6));
    assert!(!marks.select(3..3));
    assert_eq!(marks.selection, None);
}

#[test]
fn a_new_colour_recolours_the_open_highlight_and_sends_only_the_colour() {
    let mut marks = marks();
    marks.popover = Some(popover(Some("kept")));
    assert_eq!(
        marks.pick_color(HighlightColor::Blue),
        ColorPicked::Store(NoteEdit::color("h".into(), HighlightColor::Blue))
    );
    assert_eq!(marks.new_color, HighlightColor::Blue);
    assert_eq!(
        marks.popover.as_ref().map(|p| p.color),
        Some(HighlightColor::Blue)
    );
}

#[test]
fn the_same_colour_stores_nothing() {
    let mut marks = marks();
    marks.new_color = HighlightColor::Pink;
    marks.popover = Some(popover(None));
    assert_eq!(marks.pick_color(HighlightColor::Yellow), ColorPicked::Same);
    assert_eq!(marks.new_color, HighlightColor::Yellow);
}

#[test]
fn a_colour_without_a_popover_is_the_colour_of_the_next_highlight() {
    let mut marks = marks();
    assert_eq!(
        marks.pick_color(HighlightColor::Green),
        ColorPicked::NoPopover
    );
    assert_eq!(marks.new_color, HighlightColor::Green);
    assert_eq!(marks.popover, None);
}

#[test]
fn a_new_highlight_takes_the_place_of_its_selection() {
    let mut marks = marks();
    marks.selection = Some(2..6);
    assert_eq!(
        marks.show_new_highlight(annotation(), false),
        NewHighlightApplied::Shown { edit: false }
    );
    assert_eq!(marks.selection, None);
    assert_eq!(
        marks.popover,
        Some(HighlightPopover {
            id: "new".into(),
            color: HighlightColor::Blue,
            note: None,
            editing: false,
        })
    );
}

#[test]
fn add_note_opens_the_editor_of_the_new_highlight() {
    let mut marks = marks();
    marks.selection = Some(2..6);
    assert_eq!(
        marks.show_new_highlight(annotation(), true),
        NewHighlightApplied::Shown { edit: true }
    );
    assert_eq!(marks.popover.map(|p| p.editing), Some(true));
}

#[test]
fn the_note_editor_starts_with_the_note() {
    let mut marks = marks();
    assert_eq!(marks.begin_note_edit(), None);

    marks.popover = Some(popover(Some("old")));
    assert_eq!(marks.begin_note_edit(), Some("old".to_owned()));
    assert_eq!(marks.popover.as_ref().map(|p| p.editing), Some(true));

    marks.popover = Some(popover(None));
    assert_eq!(marks.begin_note_edit(), Some(String::new()));
}

#[test]
fn cancel_closes_the_note_editor_and_keeps_the_note() {
    let mut marks = marks();
    assert_eq!(marks.cancel_note(), None);
    assert_eq!(marks.popover, None);

    marks.popover = Some(HighlightPopover {
        editing: true,
        ..popover(Some("old"))
    });
    assert_eq!(marks.cancel_note(), None);
    assert_eq!(marks.popover, Some(popover(Some("old"))));
}

/// "Add note" of a selection makes a highlight for the note. Cancel of that first note
/// removes the highlight again: the user asked for a note, not for a highlight.
#[test]
fn cancel_of_a_new_note_removes_the_highlight_that_add_note_made() {
    let mut marks = marks();
    marks.selection = Some(2..6);
    marks.show_new_highlight(annotation(), true);
    let id = marks.popover.as_ref().map(|p| p.id.clone());
    assert_eq!(marks.cancel_note(), id);
    assert_eq!(marks.popover, None);
    // Nothing is left to remove.
    assert_eq!(marks.cancel_note(), None);
}

/// Escape, and a press outside an editor without a text, close the note editor of a new note
/// as Cancel does: the highlight that "Add note" made for it goes too.
#[test]
fn closing_the_editor_of_a_new_note_removes_the_highlight_that_add_note_made() {
    let mut marks = marks();
    marks.selection = Some(2..6);
    marks.show_new_highlight(annotation(), true);
    let id = marks.popover.as_ref().map(|p| p.id.clone());
    assert_eq!(marks.close_popover(), id);
    assert_eq!(marks.popover, None);
    assert_eq!(marks.made_for_note, None);
    // Nothing is left to close or to remove.
    assert_eq!(marks.close_popover(), None);
}

/// A popover that closes keeps a highlight that was not made for its note: a new
/// highlight without the note editor, the editor of a saved note, and a highlight that
/// the user opened again.
#[test]
fn closing_a_popover_keeps_a_highlight_that_was_not_made_for_the_note() {
    let mut plain = marks();
    plain.selection = Some(2..6);
    plain.show_new_highlight(annotation(), false);
    plain.begin_note_edit();
    assert_eq!(plain.close_popover(), None);
    assert_eq!(plain.popover, None);

    let mut saved = marks();
    saved.popover = Some(popover(Some("A note")));
    saved.begin_note_edit();
    assert_eq!(saved.close_popover(), None);
    assert_eq!(saved.popover, None);

    let mut model = model();
    model.marks.selection = Some(2..6);
    model.marks.show_new_highlight(annotation(), true);
    assert!(model.open_highlight(&placed(&annotation().id, 2, 6)));
    model.marks.begin_note_edit();
    assert_eq!(model.marks.close_popover(), None);
    assert_eq!(model.marks.popover, None);
}

/// A highlight that stays: a new highlight without the note editor, a note that was
/// saved once, and a highlight that the user opened again.
#[test]
fn cancel_keeps_a_highlight_that_was_not_made_for_the_note() {
    let mut plain = marks();
    plain.selection = Some(2..6);
    plain.show_new_highlight(annotation(), false);
    plain.begin_note_edit();
    assert_eq!(plain.cancel_note(), None);
    assert!(plain.popover.is_some());

    let mut saved = marks();
    saved.selection = Some(2..6);
    saved.show_new_highlight(annotation(), true);
    assert!(saved.save_note("A note".into()).is_some());
    saved.popover = Some(popover(Some("A note")));
    saved.begin_note_edit();
    assert_eq!(saved.cancel_note(), None);
    assert!(saved.popover.is_some());

    let mut model = model();
    model.marks.selection = Some(2..6);
    model.marks.show_new_highlight(annotation(), true);
    model.marks.popover = None;
    assert!(model.open_highlight(&placed(&annotation().id, 2, 6)));
    model.marks.begin_note_edit();
    assert_eq!(model.marks.cancel_note(), None);
    assert!(model.marks.popover.is_some());
}

#[test]
fn a_placed_highlight_is_found_by_chapter_and_id() {
    let mut model = model();
    model
        .pages
        .chapters
        .insert(1, chapter(vec![placed("h", 1, 3)]));
    assert_eq!(
        model.pages.placed_highlight(1, "h").map(|h| h.start),
        Some(1)
    );
    assert!(model.pages.placed_highlight(1, "other").is_none());
    assert!(model.pages.placed_highlight(0, "h").is_none());
}

#[test]
fn the_menu_comes_before_the_selection_and_the_selection_before_the_popover() {
    let mut model = model();
    model
        .pages
        .chapters
        .insert(1, chapter(vec![placed("h", 1, 3)]));
    model.marks.popover = Some(popover(None));
    assert_eq!(model.acted_range(None, false, 1), Some(1..3));

    model.marks.selection = Some(4..8);
    assert_eq!(model.acted_range(None, false, 1), Some(4..8));
    assert_eq!(model.acted_range(Some(5..6), false, 1), Some(5..6));
}

#[test]
fn a_press_hides_the_selection_from_copy_and_find() {
    let mut model = model();
    model.marks.selection = Some(4..8);
    assert_eq!(model.acted_range(None, true, 1), None);

    model
        .pages
        .chapters
        .insert(1, chapter(vec![placed("h", 1, 3)]));
    model.marks.popover = Some(popover(None));
    assert_eq!(model.acted_range(None, true, 1), Some(1..3));
}

#[test]
fn no_range_without_the_chapter_or_the_highlight_of_the_popover() {
    let mut model = model();
    assert_eq!(model.acted_range(None, false, 1), None);

    model.marks.popover = Some(popover(None));
    assert_eq!(model.acted_range(None, false, 1), None);

    model
        .pages
        .chapters
        .insert(1, chapter(vec![placed("other", 1, 3)]));
    assert_eq!(model.acted_range(None, false, 1), None);
}

#[test]
fn no_text_without_the_chapter_or_with_an_empty_text() {
    let mut model = model();
    assert_eq!(model.acted_text(0..4, 1), None);

    model.pages.chapters.insert(1, chapter(vec![]));
    assert_eq!(model.acted_text(0..4, 1), None);
}

#[test]
fn the_highlight_at_an_offset_holds_its_character() {
    let mut model = model();
    model
        .pages
        .chapters
        .insert(1, chapter(vec![placed("h", 2, 5)]));
    assert!(model.pages.highlight_at(1, 1).is_none());
    assert_eq!(
        model.pages.highlight_at(1, 2).map(|h| h.id.as_str()),
        Some("h")
    );
    assert_eq!(
        model.pages.highlight_at(1, 4).map(|h| h.id.as_str()),
        Some("h")
    );
    // The end of a highlight is outside it.
    assert!(model.pages.highlight_at(1, 5).is_none());
    assert!(model.pages.highlight_at(0, 3).is_none());
}

#[test]
fn save_closes_the_popover_and_stores_only_the_note() {
    let mut marks = marks();
    assert_eq!(marks.save_note("A note".into()), None);
    marks.popover = Some(HighlightPopover {
        color: HighlightColor::Green,
        editing: true,
        ..popover(Some("Old"))
    });
    assert_eq!(
        marks.save_note("A note".into()),
        Some(NoteEdit::note("h".into(), "A note".into()))
    );
    assert_eq!(marks.popover, None);
}

#[test]
fn the_trash_button_closes_the_popover_and_deletes_its_highlight() {
    let mut marks = marks();
    assert_eq!(marks.delete_highlight(), None);
    marks.popover = Some(popover(None));
    assert_eq!(marks.delete_highlight().as_deref(), Some("h"));
    assert_eq!(marks.popover, None);
}

#[test]
fn only_the_highlights_with_a_note_have_a_note_mark() {
    let mut model = model();
    let mut plain = placed("plain", 1, 3);
    plain.note = None;
    model.pages.chapters.insert(
        1,
        chapter(vec![placed("a", 0, 2), plain, placed("b", 4, 6)]),
    );
    let ids: Vec<&str> = model
        .pages
        .noted_highlights(1)
        .map(|h| h.id.as_str())
        .collect();
    assert_eq!(ids, ["a", "b"]);
    assert_eq!(model.pages.noted_highlights(0).count(), 0);
}

#[test]
fn a_note_mark_is_on_the_page_where_its_highlight_ends() {
    let page = Page {
        lines: vec![],
        images: vec![],
        rules: vec![],
        start: 10,
        end: 20,
        height: 0.0,
    };
    assert!(!note_mark_on(&placed("h", 0, 10), &page));
    assert!(note_mark_on(&placed("h", 0, 11), &page));
    assert!(note_mark_on(&placed("h", 12, 20), &page));
    assert!(!note_mark_on(&placed("h", 12, 21), &page));
    let mut plain = placed("h", 12, 15);
    plain.note = None;
    assert!(!note_mark_on(&plain, &page));
}

/// A new highlight is said with its colour and the text that it covers, not only its
/// colour.
#[test]
fn a_new_highlight_is_said_with_its_colour_and_its_words() {
    assert_eq!(
        spoken_new_highlight(HighlightColor::Green, "It is a truth"),
        "Green highlight made: “It is a truth”"
    );
    let long = spoken_new_highlight(
        HighlightColor::Yellow,
        "It is a truth universally acknowledged, that a single man in possession of a good fortune",
    );
    assert!(long.ends_with("…”"), "{long}");
    assert_eq!(
        spoken_new_highlight(HighlightColor::Pink, ""),
        "Pink highlight made"
    );
}
