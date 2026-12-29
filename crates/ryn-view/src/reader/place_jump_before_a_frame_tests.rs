use std::sync::Arc;

use super::jump_to_the_end_tests::{NoMeasure, frame, layout, model, scroll_geometry, turn};
use super::*;
use crate::reader::bookmarks::BookmarkToggle;
use crate::reader::continuous::Reach;
use crate::reader::geometry;
use crate::reader::geometry::Geometry;
use crate::reader::layout::ChapterLayout;
use ryn_api::{Bookmark, ReaderBook, Timestamp};

pub(super) type Stored = Option<(String, u32)>;

pub(super) const VIEWS: [ReadingView; 2] = [ReadingView::Pages, ReadingView::Scroll];

fn settings(view: ReadingView) -> ReaderSettings {
    ReaderSettings {
        view,
        ..ReaderSettings::default()
    }
}

pub(super) fn geometry_of(view: ReadingView) -> Geometry {
    match view {
        ReadingView::Scroll => scroll_geometry(),
        _ => geometry::geometry(1280.0, 700.0, &settings(view), false),
    }
}

pub(super) fn reading(view: ReadingView) -> ReaderModel {
    let mut model = model(settings(view), 300.0);
    model.go_to(0, 20);
    let stored = frame(&mut model, geometry_of(view)).expect("the first place");
    assert_eq!((stored.chapter.as_str(), stored.offset), ("c0.xhtml", 20));
    model.position_stored(&stored);
    model
}

pub(super) fn place(position: Option<ReadingPosition>) -> Stored {
    position.map(|position| (position.chapter, position.offset))
}

pub(super) fn at(chapter: &str, offset: u32) -> Stored {
    Some((chapter.into(), offset))
}

pub(super) fn at_quit(model: &mut ReaderModel) -> Stored {
    place(model.place_at_end().map(|last| last.place.position))
}

fn at_close(model: &mut ReaderModel) -> Stored {
    let close = model.begin_close("");
    place(
        close
            .close
            .position
            .or(close.save.map(|save| save.position)),
    )
}

pub(super) const ENDS: [fn(&mut ReaderModel) -> Stored; 2] = [at_quit, at_close];

fn assert_stores(view: ReadingView, to: (u32, u32), expected: Stored) {
    for end in ENDS {
        let mut model = reading(view);
        model.go_to(to.0, to.1);
        assert_eq!(end(&mut model), expected, "{view:?}: a jump to {to:?}");
    }
    let mut shown = reading(view);
    shown.go_to(to.0, to.1);
    let next = frame(&mut shown, geometry_of(view));
    assert_eq!(place(next), expected, "{view:?}: the frame after {to:?}");
}

#[test]
fn a_jump_stores_its_place_also_before_a_frame() {
    for to in [(0, 45), (1, 5)] {
        let chapter = ["c0.xhtml", "c1.xhtml"][to.0 as usize];
        assert_stores(ReadingView::Pages, to, at(chapter, to.1 / 20 * 20));
    }
    assert_stores(ReadingView::Scroll, (0, 45), at("c0.xhtml", 45));
}

#[test]
fn a_jump_to_the_end_of_the_book_before_a_frame_does_not_read_the_book() {
    assert_stores(ReadingView::Pages, (1, 40), at("c1.xhtml", 20));
    for end in ENDS {
        let mut model = reading(ReadingView::Scroll);
        let (chapter, offset) = model.end_of_book(true);
        model.go_to(chapter, offset);
        let (chapter, offset) = end(&mut model).expect("a new place");
        assert_eq!(chapter, "c1.xhtml");
        assert!(offset < 40, "offset {offset} is the end of the book");
    }
}

#[test]
fn a_jump_to_a_chapter_without_a_layout_stores_only_a_place_inside_the_chapter() {
    for view in VIEWS {
        for (offset, expected) in [
            (0, at("c1.xhtml", 0)),
            (25, at("c1.xhtml", 25)),
            (40, None),
            (900, None),
        ] {
            for end in ENDS {
                let mut model = reading(view);
                model.pages.layouts.remove(&1);
                model.go_to(1, offset);
                assert_eq!(end(&mut model), expected, "{view:?}: offset {offset}");
            }
        }
        let mut model = reading(view);
        model.go_to(1, 25);
        model.await_highlight(1, "h".into());
        model.pages.layouts.remove(&1);
        assert_eq!(at_quit(&mut model), None, "the place is of another file");
    }
}

#[test]
fn a_jump_in_a_part_of_a_layout_stores_the_place_of_the_jump() {
    let mut model = reading(ReadingView::Pages);
    let mut part = ChapterLayout::clone(&layout(30, 300.0));
    part.complete = false;
    model.pages.layouts.insert(0, Arc::new(part));
    model.go_to(0, 45);
    assert_eq!(at_quit(&mut model), at("c0.xhtml", 45));
}

#[test]
fn a_jump_while_a_page_turns_stores_the_place_of_the_jump() {
    for end in ENDS {
        let mut model = reading(ReadingView::Pages);
        let to = model
            .turn_destination(Direction::Forward, None)
            .expect("a next spread");
        model.doc.settings.page_turn = PageTurn::Slide;
        assert!(!model.begin_turn(to, Direction::Forward, Instant::now()));
        model.go_to(0, 65);
        assert_eq!(end(&mut model), at("c0.xhtml", 60));
    }
}

#[test]
fn a_page_turn_before_the_frame_of_a_jump_starts_at_the_place_of_the_jump() {
    for (direction, offset) in [(Direction::Forward, 60), (Direction::Backward, 20)] {
        let mut model = reading(ReadingView::Pages);
        model.go_to(0, 45);
        turn(&mut model, direction);
        let stored = model.save_position_request().map(|r| r.position.offset);
        assert_eq!(model.current_offset(), Some(offset), "{direction:?}");
        assert_eq!(stored, (offset != 20).then_some(offset), "{direction:?}");
    }
}

#[test]
fn the_way_back_of_a_jump_stores_the_kept_place() {
    for view in VIEWS {
        let mut model = reading(view);
        assert!(model.keep_place(KeptFor::Jump, 0, 65).back.is_some());
        model.go_to(0, 65);
        frame(&mut model, geometry_of(view)).expect("the place of the jump");
        let (chapter, offset) = model.place.back_to.take().expect("a kept place");
        model.go_to(chapter, offset);
        assert_eq!(at_quit(&mut model), at("c0.xhtml", 20), "{view:?}");

        let mut model = reading(view);
        model.keep_place(KeptFor::Look, 0, 65);
        model.go_to(0, 65);
        assert_eq!(
            at_quit(&mut model),
            None,
            "{view:?}: a search moves nothing"
        );
    }
}

#[test]
fn a_search_before_the_frame_of_a_jump_keeps_the_place_of_the_jump() {
    for view in VIEWS {
        let mut model = reading(view);
        model.go_to(0, 45);
        model.keep_place(KeptFor::Look, 0, 5);
        assert_eq!(model.place.back_to, Some((0, 45)), "{view:?}");
    }
}

#[test]
fn new_text_settings_before_the_frame_of_a_jump_keep_the_place_of_the_jump() {
    for view in VIEWS {
        let mut model = reading(view);
        model.go_to(0, 45);
        for size in [24.0, 26.0] {
            model.use_settings(ReaderSettings {
                font_size: Some(size),
                ..settings(view)
            });
            assert_eq!(model.place.target(), Some(45), "{view:?}: size {size}");
        }
        assert_eq!(at_quit(&mut model), at("c0.xhtml", 45), "{view:?}");
    }
}

#[test]
fn a_book_that_closes_before_its_first_frame_keeps_its_stored_place() {
    for chapter in ["c1.xhtml", "gone.xhtml"] {
        for end in ENDS {
            let position = ReadingPosition {
                chapter: chapter.into(),
                offset: 30,
            };
            let book = ReaderBook {
                position: Some(position),
                ..model(ReaderSettings::default(), 100.0).doc.book
            };
            let source = Source::Library(LibraryId("a".into()));
            let mut model = ReaderModel::new(source, book, ReaderSettings::default());
            assert_eq!(end(&mut model), None, "{chapter}");
        }
    }
}

#[test]
fn a_bookmark_of_the_first_page_stays_while_a_jump_waits_for_its_frame() {
    let mut model = reading(ReadingView::Pages);
    model.doc.book.bookmarks = vec![Bookmark {
        id: "first".into(),
        position: ReadingPosition {
            chapter: "c0.xhtml".into(),
            offset: 0,
        },
        title: None,
        text: String::new(),
        created: Timestamp(0),
    }];
    model.go_to(0, 45);
    let toggle = model.begin_toggle_bookmark();
    assert!(
        !matches!(toggle, Some(BookmarkToggle::Remove(_))),
        "the page of the jump has no bookmark"
    );
}

#[test]
fn a_reader_aloud_before_the_frame_of_a_jump_does_not_turn_from_the_first_page() {
    let mut model = reading(ReadingView::Pages);
    model.go_to(0, 65);
    assert_eq!(model.reach(0, 25, &[]), Reach::Go);
    assert!(!model.next_spread_holds(0, 25, &NoMeasure));
}
