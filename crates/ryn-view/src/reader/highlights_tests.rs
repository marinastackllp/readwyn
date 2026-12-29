use std::sync::Arc;

use super::*;
use crate::reader::layout::{ChapterLayout, Page};
use crate::reader::source::Source;
use ryn_api::{AnnotationKind, BookId, LibraryId, ReaderBook, ReaderSettings, ReadingPosition};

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
        marks.pick_color(HighlightColor::Blue, None),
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
    assert_eq!(
        marks.pick_color(HighlightColor::Yellow, None),
        ColorPicked::Same
    );
    assert_eq!(marks.new_color, HighlightColor::Yellow);
}

#[test]
fn the_old_colour_of_a_card_that_opens_again_is_a_change_after_another_pick() {
    let mut marks = marks();
    marks.popover = Some(popover(None));
    assert_eq!(
        marks.pick_color(HighlightColor::Yellow, Some(HighlightColor::Pink)),
        ColorPicked::Store(NoteEdit::color("h".into(), HighlightColor::Yellow))
    );
    assert_eq!(
        marks.pick_color(HighlightColor::Yellow, Some(HighlightColor::Yellow)),
        ColorPicked::Same
    );
}

#[test]
fn a_colour_without_a_popover_is_the_colour_of_the_next_highlight() {
    let mut marks = marks();
    assert_eq!(
        marks.pick_color(HighlightColor::Green, None),
        ColorPicked::NoPopover
    );
    assert_eq!(marks.new_color, HighlightColor::Green);
    assert_eq!(marks.popover, None);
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

#[test]
fn cancel_of_a_new_note_removes_the_highlight_that_add_note_made() {
    let mut marks = marks();
    marks.selection = Some(2..6);
    marks.show_new_highlight(annotation(), true);
    let id = marks.popover.as_ref().map(|p| p.id.clone());
    assert_eq!(marks.cancel_note(), id);
    assert_eq!(marks.popover, None);
    assert_eq!(marks.cancel_note(), None);
}

#[test]
fn closing_the_editor_of_a_new_note_removes_the_highlight_that_add_note_made() {
    let mut marks = marks();
    marks.selection = Some(2..6);
    marks.show_new_highlight(annotation(), true);
    let id = marks.popover.as_ref().map(|p| p.id.clone());
    assert_eq!(marks.close_popover(), id);
    assert_eq!(marks.popover, None);
    assert_eq!(marks.made_for_note, None);
    assert_eq!(marks.close_popover(), None);
}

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
    saved.popover = Some(HighlightPopover {
        id: annotation().id,
        ..popover(Some("A note"))
    });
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
fn the_menu_comes_before_the_selection_and_the_selection_before_the_popover() {
    let mut model = model();
    model
        .pages
        .chapters
        .insert(1, chapter(vec![placed("h", 1, 3)]));
    model.marks.popover = Some(popover(None));
    assert_eq!(model.acted_range(None, false), Some((1, 1..3)));

    model.marks.selection = Some(4..8);
    model.place.spread.chapter = 1;
    assert_eq!(model.acted_range(None, false), Some((1, 4..8)));
    assert_eq!(model.acted_range(Some(5..6), false), Some((1, 5..6)));
}

#[test]
fn a_press_hides_the_selection_from_copy_and_find() {
    let mut model = model();
    model.marks.selection = Some(4..8);
    assert_eq!(model.acted_range(None, true), None);

    model
        .pages
        .chapters
        .insert(1, chapter(vec![placed("h", 1, 3)]));
    model.marks.popover = Some(popover(None));
    assert_eq!(model.acted_range(None, true), Some((1, 1..3)));
}

#[test]
fn no_range_without_the_chapter_or_the_highlight_of_the_popover() {
    let mut model = model();
    assert_eq!(model.acted_range(None, false), None);

    model.marks.popover = Some(popover(None));
    assert_eq!(model.acted_range(None, false), None);

    model
        .pages
        .chapters
        .insert(1, chapter(vec![placed("other", 1, 3)]));
    assert_eq!(model.acted_range(None, false), None);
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

fn card_colour(model: &ReaderModel) -> Option<HighlightColor> {
    model.marks.popover.as_ref().map(|card| card.color)
}

#[test]
fn an_open_card_follows_the_colour_of_another_computer_but_not_over_a_pick_of_the_user() {
    let of = |color| {
        let other = placed("other", 5, 7);
        let changed = PlacedHighlight {
            color,
            ..placed("h", 1, 3)
        };
        RenderChapter::clone(&chapter(vec![other, changed]))
    };
    for (pick, wanted) in [
        (None, HighlightColor::Pink),
        (Some(HighlightColor::Blue), HighlightColor::Blue),
    ] {
        let mut model = model();
        model.keep_chapter(1, 1, of(HighlightColor::Green));
        assert!(model.open_highlight(&placed("h", 1, 3)));
        if let Some(pick) = pick {
            model.marks.pick_color(pick, None);
        }
        model.keep_chapter(1, 2, of(HighlightColor::Pink));
        assert_eq!(card_colour(&model), Some(wanted), "the pick: {pick:?}");
    }
}

#[test]
fn a_highlight_that_another_computer_deleted_stays_until_its_card_closes() {
    let mut model = model();
    let of = |highlights| RenderChapter::clone(&chapter(highlights));
    model.keep_chapter(1, 1, of(vec![placed("h", 1, 3)]));
    assert!(model.open_highlight(&placed("h", 1, 3)));
    assert!(!model.drop_gone("h"), "the library has it");
    for read in [2, 3] {
        model.keep_chapter(1, read, of(vec![]));
        assert!(model.pages.placed_highlight(1, "h").is_some());
        assert_eq!(model.take_closed_gone(), Vec::<u32>::new());
    }
    assert!(model.drop_gone("h"), "a delete asks no library");

    model.marks.close_popover();
    assert_eq!(model.take_closed_gone(), [1], "this chapter loads again");
    assert_eq!(model.take_closed_gone(), Vec::<u32>::new());
    model.keep_chapter(1, 4, of(vec![]));
    assert!(model.pages.placed_highlight(1, "h").is_none());
}

#[test]
fn a_jump_to_a_highlight_goes_to_its_place_in_the_chapter_that_loads() {
    let of = |id: &str| RenderChapter::clone(&chapter(vec![placed(id, 7, 9)]));
    let mut found = model();
    found.go_to(1, 2);
    found.await_highlight(1, "h".into());
    found.keep_chapter(1, 1, of("h"));
    assert_eq!(found.place.target(), Some(7));

    let mut left = model();
    left.go_to(1, 2);
    left.await_highlight(1, "h".into());
    left.go_to(1, 4);
    left.keep_chapter(1, 1, of("h"));
    assert_eq!(left.place.target(), Some(4), "the user went elsewhere");

    let mut heard = model();
    heard.go_to(1, 2);
    heard.await_highlight(1, "h".into());
    heard.move_before_layout(4);
    heard.keep_chapter(1, 1, of("h"));
    assert_eq!(heard.place.target(), Some(4), "the voice read on");
}

#[test]
fn a_jump_from_the_old_place_of_a_highlight_stores_its_place_in_the_chapter_that_loads() {
    let jumped = |offset| {
        let position = ReadingPosition {
            chapter: "b".into(),
            offset,
        };
        let book = ReaderBook {
            position: Some(position),
            ..book()
        };
        let settings = ReaderSettings::default();
        let mut model = ReaderModel::new(Source::Library(library()), book, settings);
        model.go_to(1, 2);
        model.await_highlight(1, "h".into());
        let loaded = chapter(vec![placed("h", 7, 9)]);
        model.keep_chapter(1, 1, RenderChapter::clone(&loaded));
        model
    };
    let stored =
        |mut model: ReaderModel| model.place_at_end().map(|last| last.place.position.offset);
    assert_eq!(stored(jumped(2)), Some(7), "a quit before the layout");

    let page = |(start, end)| {
        Arc::new(Page {
            start,
            end,
            ..Page::default()
        })
    };
    let layout = Arc::new(ChapterLayout {
        pages: [(0, 5), (5, 8), (8, 10)].map(page).to_vec(),
        complete: true,
    });
    let laid_out = |offset| {
        let mut model = jumped(offset);
        model.pages.layouts.insert(1, layout.clone());
        model
    };
    assert_eq!(stored(laid_out(2)), Some(5), "the page of the highlight");
    assert_eq!(
        stored(laid_out(7)),
        None,
        "the highlight is the stored place"
    );
}
