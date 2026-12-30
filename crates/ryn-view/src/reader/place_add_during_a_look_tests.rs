use std::path::PathBuf;

use super::jump_before_a_frame_tests::{ENDS, VIEWS, at, at_quit, geometry_of, place};
use super::jump_to_the_end_tests::{frame, layout, model, turn};
use super::look_after_a_move_tests::{MOVES, look};
use super::*;
use crate::book::BookTarget;
use crate::opened::place::PlaceOfAdd;
use crate::reader::source::OutsideFile;
use ryn_api::ReaderBook;

fn home() -> LibraryId {
    LibraryId("home".into())
}

fn reading_a_file(view: ReadingView) -> ReaderModel {
    let settings = ReaderSettings {
        view,
        ..ReaderSettings::default()
    };
    let file = OutsideFile::new(FileId(3), PathBuf::from("/c/book.epub"), Vec::new());
    let mut model = ReaderModel::for_file(file, model(settings, 300.0).doc.book, settings);
    model = with_layouts(model);
    model.go_to(0, 20);
    assert_eq!(frame(&mut model, geometry_of(view)), None);
    model
}

fn add(model: &mut ReaderModel, private: bool) {
    let book = ReaderBook {
        book: BookId(44),
        position: None,
        ..model.doc.book.clone()
    };
    assert!(model.attach(home(), book, private));
}

#[test]
fn an_add_during_a_look_stores_the_place_that_the_look_keeps() {
    for (what, view, moves, to) in MOVES {
        for frames in [0, 1] {
            let mut model = reading_a_file(view);
            moves(&mut model);
            assert_eq!(look(&mut model, 1, 5), None, "no library has the file");
            for _ in 0..frames {
                assert_eq!(frame(&mut model, geometry_of(view)), None, "{what}");
            }
            add(&mut model, false);
            let save = model.save_position_request().expect("the kept place");
            assert_eq!((save.library, save.book), (home(), BookId(44)));
            let stored = place(Some(save.position.clone()));
            assert_eq!(stored, at("c0.xhtml", to), "{view:?}: {what}");
            assert_eq!(
                model.place.back_to,
                Some((0, to).into()),
                "the look goes on"
            );
            model.position_stored(&save.position);
            assert_eq!(frame(&mut model, geometry_of(view)), None, "{what}");
            assert_eq!(at_quit(&mut model), None, "{view:?}: {what} is stored once");
        }
        for end in ENDS {
            let mut model = reading_a_file(view);
            moves(&mut model);
            look(&mut model, 1, 5);
            add(&mut model, false);
            let stored = end(&mut model);
            assert_eq!(stored, at("c0.xhtml", to), "{view:?}: {what}");
        }
    }
}

#[test]
fn an_add_during_a_look_from_the_end_of_the_book_stores_the_end() {
    for view in VIEWS {
        for looks_before in [0, 1, 2] {
            let mut model = reading_a_file(view);
            read_to_the_end(&mut model, view);
            for _ in 0..looks_before {
                look(&mut model, 0, 5);
                frame(&mut model, geometry_of(view));
                model.go_back();
                frame(&mut model, geometry_of(view));
            }
            look(&mut model, 0, 5);
            add(&mut model, false);
            let stored = at_quit(&mut model);
            assert_eq!(stored, at(END.0, END.1), "{view:?}: {looks_before} before");
        }
    }
}

#[test]
fn an_add_during_a_second_look_stores_the_place_before_the_first() {
    for view in VIEWS {
        let mut model = reading_a_file(view);
        model.go_to(0, 60);
        look(&mut model, 1, 5);
        frame(&mut model, geometry_of(view));
        look(&mut model, 1, 25);
        add(&mut model, false);
        assert_eq!(at_quit(&mut model), at("c0.xhtml", 60), "{view:?}");
    }
}

#[test]
fn an_add_after_a_look_stores_the_place_that_shows() {
    for view in VIEWS {
        let mut model = reading_a_file(view);
        model.go_to(0, 60);
        look(&mut model, 1, 5);
        frame(&mut model, geometry_of(view));
        assert!(model.place.stay_here());
        let shown = place(model.spread_position());
        add(&mut model, false);
        assert_eq!(at_quit(&mut model), shown, "{view:?}");
        look(&mut model, 0, 5);
        assert_eq!(
            at_quit(&mut model),
            None,
            "{view:?}: the look moves nothing"
        );
    }
}

#[test]
fn an_add_for_private_reading_during_a_look_stores_nothing() {
    for view in VIEWS {
        for end in ENDS {
            let mut model = reading_a_file(view);
            model.go_to(0, 60);
            look(&mut model, 1, 5);
            add(&mut model, true);
            assert!(model.save_position_request().is_none(), "{view:?}");
            assert_eq!(end(&mut model), None, "{view:?}");
        }
    }
}

fn adding(view: ReadingView, stores_place: bool) -> (ReaderModel, PlaceOfAdd) {
    let mut model = reading_a_file(view);
    assert!(model.doc.start_add());
    let place = model.doc.running_add().expect("the file").place;
    place.begin(stores_place);
    (model, place)
}

fn added_book() -> BookTarget {
    BookTarget {
        library: home(),
        book: BookId(44),
    }
}

#[test]
fn a_reader_that_ends_during_an_add_gives_the_place_that_shows_or_that_a_look_keeps() {
    for view in VIEWS {
        for end in ENDS {
            for looks in [false, true] {
                let (mut model, add) = adding(view, true);
                model.go_to(0, 60);
                if looks {
                    look(&mut model, 1, 5);
                    frame(&mut model, geometry_of(view));
                }
                assert_eq!(end(&mut model), None, "no library has the file");
                let stored = add.added(added_book(), true).map(|added| added.place);
                let stored = stored.expect("the place");
                assert_eq!((stored.library, stored.book), (home(), BookId(44)));
                let what = format!("{view:?}, looks: {looks}");
                assert_eq!(place(Some(stored.position)), at("c0.xhtml", 60), "{what}");
            }
        }
    }
}

#[test]
fn the_end_of_the_app_after_the_add_stores_the_place_of_a_file_that_still_shows() {
    for view in VIEWS {
        let (mut model, add) = adding(view, true);
        model.go_to(0, 60);
        assert_eq!(add.added(added_book(), true), None, "the reader is open");
        assert_eq!(at_quit(&mut model), at("c0.xhtml", 60), "{view:?}");
        assert_eq!(at_quit(&mut model), None, "{view:?}: one time");
    }
}

const END: (&str, u32) = ("c1.xhtml", 40);

fn with_layouts(mut model: ReaderModel) -> ReaderModel {
    model.pages.layouts.insert(0, layout(100, 300.0));
    model.pages.layouts.insert(1, layout(40, 300.0));
    model
}

fn read_on(model: &mut ReaderModel, view: ReadingView, direction: Direction) {
    match (view, direction) {
        (ReadingView::Scroll, Direction::Forward) => assert!(model.scroll_by(400.0)),
        (ReadingView::Scroll, Direction::Backward) => assert!(model.scroll_by(-400.0)),
        _ => turn(model, direction),
    }
    frame(model, geometry_of(view));
}

fn read_to_the_end(model: &mut ReaderModel, view: ReadingView) {
    model.go_to(1, 0);
    frame(model, geometry_of(view));
    while model.percent() < 100 {
        read_on(model, view, Direction::Forward);
    }
}

/// The user leaves the file at `from` during its add and opens it again. `frames`: the user acts
/// before or after the first frame.
fn opened_again(view: ReadingView, from: (&str, u32), frames: usize) -> (ReaderModel, PlaceOfAdd) {
    let (mut model, add) = adding(view, true);
    if from == END {
        read_to_the_end(&mut model, view);
        assert_eq!(at_quit(&mut model), None, "no library has the file");
    } else {
        // A smaller window left it: its page starts inside a spread of this window.
        let mut book = model.doc.book.clone();
        book.position = Some(ReadingPosition::new(from.0.into(), from.1));
        assert_eq!(add.leave(FileContent::Book(book)), None);
    }
    let running = model.doc.running_add().expect("the add runs");
    let Some(FileContent::Book(book)) = add.left() else {
        panic!("the reader left a book");
    };
    assert_eq!(place(book.position.clone()), at(from.0, from.1), "{view:?}");
    let file = OutsideFile::new(FileId(3), PathBuf::from("/c/book.epub"), Vec::new());
    let mut again = with_layouts(ReaderModel::for_file(
        file.during(&running),
        book,
        model.doc.settings,
    ));
    for _ in 0..frames {
        assert_eq!(frame(&mut again, geometry_of(view)), None);
    }
    (again, add)
}

#[test]
fn a_file_that_opens_again_keeps_its_place_until_the_user_moves() {
    for view in VIEWS {
        for from in [END, ("c0.xhtml", 35)] {
            for frames in [0, 1, 2] {
                let what = format!("{view:?}, {from:?}, {frames} frames");
                let (mut model, _) = opened_again(view, from, frames);
                self::add(&mut model, false);
                let save = model.save_position_request().expect("the first store");
                model.position_stored(&save.position);
                assert_eq!(place(Some(save.position)), at(from.0, from.1), "{what}");
                assert_eq!(frame(&mut model, geometry_of(view)), None, "{what}: stays");
                assert_eq!(at_quit(&mut model), None, "{what}: stays");

                for end in ENDS {
                    let (mut model, add) = opened_again(view, from, frames);
                    assert_eq!(end(&mut model), None, "{what}: no library has the file");
                    let stored = add.added(added_book(), true).expect("the place").place;
                    assert_eq!(place(Some(stored.position)), at(from.0, from.1), "{what}");
                }
            }
        }
    }
}

#[test]
fn a_look_after_a_file_opened_again_at_its_end_keeps_the_end() {
    for view in VIEWS {
        for frames in [0, 1] {
            let (mut model, _) = opened_again(view, END, frames);
            look(&mut model, 0, 5);
            frame(&mut model, geometry_of(view));
            self::add(&mut model, false);
            assert_eq!(at_quit(&mut model), at(END.0, END.1), "{view:?}");
        }
    }
}

#[test]
fn a_move_after_a_file_opened_again_at_its_end_stores_the_lower_place() {
    let moves: [fn(&mut ReaderModel, ReadingView); 2] = [
        |model, view| read_on(model, view, Direction::Backward),
        |model, view| {
            model.go_to(0, 20);
            frame(model, geometry_of(view));
        },
    ];
    for view in VIEWS {
        for back in moves {
            let (mut model, _) = opened_again(view, END, 1);
            back(&mut model, view);
            let shown = place(model.spread_position());
            assert!(shown.is_some() && shown != at(END.0, END.1), "{shown:?}");
            self::add(&mut model, false);
            assert_eq!(at_quit(&mut model), shown, "{view:?}: stays open");

            let (mut model, add) = opened_again(view, END, 1);
            back(&mut model, view);
            assert_eq!(at_quit(&mut model), None, "no library has the file");
            let stored = add.added(added_book(), true).expect("the place").place;
            assert_eq!(place(Some(stored.position)), shown, "{view:?}: closes");
        }
    }
}
