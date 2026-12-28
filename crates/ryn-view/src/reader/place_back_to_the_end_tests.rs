use std::path::PathBuf;

use super::jump_before_a_frame_tests::{ENDS, Stored, at, at_quit, geometry_of, place};
use super::jump_to_the_end_tests::{NoMeasure, layout, model, scroll_geometry, turn};
use super::*;
use crate::reader::geometry;
use crate::reader::source::OutsideFile;
use ryn_api::ReaderBook;

const END: (&str, u32) = ("c1.xhtml", 40);

type Shape = (&'static str, ReadingView, Geometry, f32);

fn shapes() -> [Shape; 4] {
    let two = geometry_of(ReadingView::Pages);
    let one = geometry::geometry(1280.0, 700.0, &ReaderSettings::default(), true);
    assert_eq!((two.pages, one.pages), (2, 1));
    [
        ("two pages", ReadingView::Pages, two, 300.0),
        ("one page", ReadingView::Pages, one, 300.0),
        ("a column", ReadingView::Scroll, scroll_geometry(), 300.0),
        (
            "a view with two chapters",
            ReadingView::Scroll,
            scroll_geometry(),
            100.0,
        ),
    ]
}

fn frame(model: &mut ReaderModel, geometry: Geometry) -> Stored {
    model.pages.geometry = Some(geometry);
    if geometry.scroll {
        model.update_column(geometry, &NoMeasure);
    } else {
        model.update_spread_layouts(geometry, &NoMeasure);
    }
    assert!(model.place.target.is_none(), "the place is found");
    model.settle_back();
    if !model.settle(geometry.scroll) {
        return None;
    }
    let save = model.save_position_request()?;
    model.position_stored(&save.position);
    place(Some(save.position))
}

fn read_on_to_the_end(model: &mut ReaderModel, geometry: Geometry) {
    model.go_to(1, 0);
    frame(model, geometry);
    while !model.at_last_spread() || model.place.jumped {
        if geometry.scroll {
            // The last screen can show at once: only a scroll reads the book to its end.
            model.scroll_by(-50.0);
            frame(model, geometry);
            model.scroll_by(400.0);
        } else {
            turn(model, Direction::Forward);
        }
        frame(model, geometry);
    }
    assert_eq!(model.percent(), 100);
}

fn settings(view: ReadingView) -> ReaderSettings {
    ReaderSettings {
        view,
        ..ReaderSettings::default()
    }
}

fn read_to_the_end((what, view, geometry, height): Shape) -> ReaderModel {
    let mut model = model(settings(view), height);
    read_on_to_the_end(&mut model, geometry);
    let saved = place(model.place.saved.clone());
    assert_eq!(saved, at(END.0, END.1), "{what}");
    model
}

fn jump(model: &mut ReaderModel, why: KeptFor, to: (u32, u32)) -> bool {
    let kept = model.keep_place(why, to.0, to.1);
    if let Some(save) = kept.save {
        model.position_stored(&save.position);
    }
    model.go_to(to.0, to.1);
    kept.back.is_some()
}

fn shown(model: &ReaderModel) -> (SpreadRef, f32) {
    (model.place.spread, model.place.scroll_y)
}

fn assert_read(model: &mut ReaderModel, geometry: Geometry, what: &str) {
    assert_eq!(model.percent(), 100, "{what}");
    assert_eq!(model.percent_share(), 1.0, "{what}");
    let saved = place(model.place.saved.clone());
    assert_eq!(saved, at(END.0, END.1), "{what}: the stored place");
    assert_eq!(frame(model, geometry), None, "{what}: no new place");
}

#[test]
fn back_to_the_end_of_the_book_keeps_the_book_read() {
    for shape in shapes() {
        for why in [KeptFor::Look, KeptFor::Jump] {
            for frames in [0, 1] {
                let what = format!("{}, {why:?}, {frames} frames", shape.0);
                let mut model = read_to_the_end(shape);
                let last = shown(&model);
                assert!(jump(&mut model, why, (0, 5)), "{what}: a way back");
                for _ in 0..frames {
                    frame(&mut model, shape.2);
                }
                assert_eq!(model.go_back(), Some(last.0.chapter), "{what}");
                frame(&mut model, shape.2);
                assert_eq!(shown(&model), last, "{what}: the last page shows");
                assert_read(&mut model, shape.2, &what);
            }
        }
    }
}

#[test]
fn back_to_the_end_before_the_next_frame_stores_no_lower_place() {
    for shape in shapes() {
        for end in ENDS {
            let mut model = read_to_the_end(shape);
            jump(&mut model, KeptFor::Look, (0, 5));
            frame(&mut model, shape.2);
            model.go_back();
            assert_eq!(end(&mut model), None, "{}: a look", shape.0);

            let mut model = read_to_the_end(shape);
            jump(&mut model, KeptFor::Jump, (0, 5));
            frame(&mut model, shape.2).expect("the place of the jump");
            model.go_back();
            assert_eq!(end(&mut model), at(END.0, END.1), "{}: a jump", shape.0);
        }
    }
}

#[test]
fn a_second_look_from_the_end_keeps_the_book_read() {
    for shape in shapes() {
        let mut model = read_to_the_end(shape);
        for _ in 0..2 {
            assert!(jump(&mut model, KeptFor::Look, (0, 5)), "{}", shape.0);
            frame(&mut model, shape.2);
            jump(&mut model, KeptFor::Look, (0, 45));
            frame(&mut model, shape.2);
            model.go_back();
            frame(&mut model, shape.2);
            assert_read(&mut model, shape.2, shape.0);
        }
    }
}

#[test]
fn a_jump_inside_the_last_page_keeps_the_book_read() {
    for shape in shapes() {
        for why in [KeptFor::Look, KeptFor::Jump] {
            let mut model = read_to_the_end(shape);
            let last = shown(&model);
            assert!(!jump(&mut model, why, (1, 35)), "{}: no way back", shape.0);
            frame(&mut model, shape.2);
            assert_eq!(shown(&model), last, "{}", shape.0);
            assert_read(&mut model, shape.2, shape.0);
        }
    }
}

#[test]
fn a_look_that_comes_back_to_the_last_page_keeps_the_book_read() {
    for shape in shapes() {
        let mut model = read_to_the_end(shape);
        jump(&mut model, KeptFor::Look, (0, 5));
        frame(&mut model, shape.2);
        jump(&mut model, KeptFor::Look, (1, 35));
        frame(&mut model, shape.2);
        assert_eq!(model.place.back_to, None, "{}: its page shows", shape.0);
        assert_read(&mut model, shape.2, shape.0);
    }
}

#[test]
fn a_move_after_back_to_the_end_stores_the_lower_place() {
    for shape in shapes() {
        let mut model = read_to_the_end(shape);
        jump(&mut model, KeptFor::Look, (0, 5));
        frame(&mut model, shape.2);
        model.go_back();
        frame(&mut model, shape.2);
        if shape.2.scroll {
            assert!(model.scroll_by(-400.0));
        } else {
            turn(&mut model, Direction::Backward);
        }
        assert!(model.percent() < 100, "{}", shape.0);
        let stored = at_quit(&mut model);
        assert!(stored.is_some(), "{}: the new place", shape.0);
        assert_ne!(stored, at(END.0, END.1), "{}", shape.0);
    }
}

#[test]
fn stay_here_after_a_look_from_the_end_stores_the_page_that_shows() {
    for shape in shapes() {
        let mut model = read_to_the_end(shape);
        jump(&mut model, KeptFor::Look, (0, 5));
        frame(&mut model, shape.2);
        assert!(model.place.stay_here());
        let stored = frame(&mut model, shape.2).expect("the page that shows");
        assert_eq!(stored.0, "c0.xhtml", "{}", shape.0);
        assert!(model.percent() < 100, "{}", shape.0);
        jump(&mut model, KeptFor::Look, (1, 5));
        model.go_back();
        frame(&mut model, shape.2);
        assert!(model.percent() < 100, "{}: a later look", shape.0);
    }
}

#[test]
fn a_jump_to_the_last_page_and_back_does_not_read_the_book() {
    for shape in shapes() {
        let mut model = model(settings(shape.1), shape.3);
        model.go_to(1, 35);
        frame(&mut model, shape.2);
        assert!(model.at_last_spread(), "{}", shape.0);
        jump(&mut model, KeptFor::Look, (0, 5));
        frame(&mut model, shape.2);
        model.go_back();
        frame(&mut model, shape.2);
        assert!(model.percent() < 100, "{}", shape.0);
        assert_ne!(place(model.place.saved.clone()), at(END.0, END.1));
    }
}

fn reopened((_, view, _, height): Shape) -> ReaderModel {
    let whole = model(settings(view), height);
    let position = ReadingPosition {
        chapter: END.0.into(),
        offset: END.1,
    };
    let book = ReaderBook {
        position: Some(position),
        ..whole.doc.book.clone()
    };
    let mut model = ReaderModel::new(whole.doc.source.clone(), book, settings(view));
    model.pages.layouts = whole.pages.layouts;
    model
}

#[test]
fn a_finished_book_that_opens_again_stays_read_after_a_jump_and_back() {
    for shape in shapes() {
        for why in [KeptFor::Look, KeptFor::Jump] {
            for frames in [0, 1] {
                let what = format!("{}, {why:?}, {frames} frames", shape.0);
                let mut model = reopened(shape);
                for _ in 0..frames {
                    frame(&mut model, shape.2);
                }
                assert!(jump(&mut model, why, (0, 5)), "{what}");
                let moved = frame(&mut model, shape.2);
                assert_eq!(moved.is_some(), why == KeptFor::Jump, "{what}");
                model.go_back();
                frame(&mut model, shape.2);
                assert_eq!(model.percent(), 100, "{what}");
                model.place.settled_page = None;
                frame(&mut model, shape.2);
                let stored = model.spread_position();
                assert_eq!(place(stored), at(END.0, END.1), "{what}");
            }
        }
    }
}

#[test]
fn a_file_that_was_read_to_its_end_is_added_as_read_after_looks() {
    for shape in shapes() {
        for looks in [1, 2, 3] {
            let what = format!("{}, {looks} looks", shape.0);
            let file = OutsideFile::new(FileId(3), PathBuf::from("/c/book.epub"), Vec::new());
            let book = model(settings(shape.1), shape.3).doc.book;
            let mut model = ReaderModel::for_file(file, book, settings(shape.1));
            model.pages.layouts.insert(0, layout(100, shape.3));
            model.pages.layouts.insert(1, layout(40, shape.3));
            read_on_to_the_end(&mut model, shape.2);
            for look in 0..looks {
                if look > 0 {
                    model.go_back();
                    frame(&mut model, shape.2);
                }
                jump(&mut model, KeptFor::Look, (0, 5));
                frame(&mut model, shape.2);
            }
            let book = ReaderBook {
                book: BookId(44),
                ..model.doc.book.clone()
            };
            assert!(model.attach(LibraryId("home".into()), book, false));
            assert_eq!(at_quit(&mut model), at(END.0, END.1), "{what}");
        }
    }
}

#[test]
fn back_to_the_end_in_another_view_keeps_the_book_read() {
    for (from, to) in [(0, 2), (2, 0), (1, 3), (3, 1)] {
        let (from, to) = (shapes()[from], shapes()[to]);
        let what = format!("{} to {}", from.0, to.0);
        let mut model = read_to_the_end(from);
        jump(&mut model, KeptFor::Look, (0, 5));
        frame(&mut model, from.2);
        model.use_settings(settings(to.1));
        model.pages.layouts.insert(0, layout(100, to.3));
        model.pages.layouts.insert(1, layout(40, to.3));
        frame(&mut model, to.2);
        model.go_back();
        frame(&mut model, to.2);
        assert_read(&mut model, to.2, &what);
    }
}
