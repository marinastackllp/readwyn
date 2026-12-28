use std::path::PathBuf;

use super::jump_before_a_frame_tests::{ENDS, VIEWS, at, at_quit, geometry_of, place};
use super::jump_to_the_end_tests::{frame, layout, model, turn};
use super::look_after_a_move_tests::{MOVES, look};
use super::*;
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
    model.pages.layouts.insert(0, layout(100, 300.0));
    model.pages.layouts.insert(1, layout(40, 300.0));
    model.go_to(0, 20);
    assert_eq!(frame(&mut model, geometry_of(view)), None);
    model
}

fn add(model: &mut ReaderModel, private: bool) {
    let book = ReaderBook {
        book: BookId(44),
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
            assert_eq!(model.place.back_to, Some((0, to)), "the look goes on");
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
    let mut model = reading_a_file(ReadingView::Pages);
    model.go_to(1, 0);
    frame(&mut model, geometry_of(ReadingView::Pages));
    turn(&mut model, Direction::Forward);
    look(&mut model, 0, 5);
    add(&mut model, false);
    assert_eq!(at_quit(&mut model), at("c1.xhtml", 40));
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
