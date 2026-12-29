use std::sync::Arc;

use super::jump_before_a_frame_tests::{Stored, at, at_quit, geometry_of, place};
use super::jump_to_the_end_tests::{NoMeasure, key, layout, model, turn};
use super::*;
use crate::reader::geometry::{self, Geometry};
use crate::reader::layout::{ChapterLayout, Page};
use crate::reader::model::LayoutKey;
use ryn_api::ReaderBook;

/// The pages that show (0: the view Scroll) and the characters of a page.
pub(super) type Shape = (usize, u32);

pub(super) const TWO: Shape = (2, 10);
pub(super) const ONE: Shape = (1, 10);
pub(super) const COLUMN: Shape = (0, 10);
pub(super) const LAYOUTS: [Shape; 3] = [TWO, ONE, COLUMN];

pub(super) struct Reading {
    pub(super) model: ReaderModel,
    geometry: Geometry,
    pub(super) library: Stored,
    pub(super) loaded: bool,
}

fn pages(end: u32, characters: u32) -> Arc<ChapterLayout> {
    let half = |page: &Arc<Page>| {
        let mut page = Page::clone(page);
        for at in [&mut page.start, &mut page.end] {
            *at = (*at / 10 * characters).min(end);
        }
        for (line, start) in page.lines.iter_mut().zip([0, characters / 2]) {
            line.fragments[0].start = (page.start + start).min(end - 1);
        }
        Arc::new(page)
    };
    let pages = layout(end.div_ceil(characters) * 10, 300.0);
    Arc::new(ChapterLayout {
        pages: pages.pages.iter().map(half).collect(),
        complete: true,
    })
}

impl Reading {
    pub(super) fn open(lengths: &[u32], stored: Stored, shape: Shape) -> Reading {
        Reading::open_with(lengths, stored, shape, true)
    }

    pub(super) fn open_with(
        lengths: &[u32],
        stored: Stored,
        shape: Shape,
        loaded: bool,
    ) -> Reading {
        let doc = model(ReaderSettings::default(), 300.0).doc;
        let names = (0..lengths.len()).map(|chapter| format!("c{chapter}.xhtml"));
        let book = ReaderBook {
            chapters: names.collect(),
            chapter_lengths: lengths.to_vec(),
            position: stored
                .clone()
                .map(|(chapter, offset)| ReadingPosition { chapter, offset }),
            ..doc.book
        };
        let mut reading = Reading {
            model: ReaderModel::new(doc.source, book, ReaderSettings::default()),
            geometry: geometry_of(ReadingView::Pages),
            library: stored,
            loaded,
        };
        reading.use_shape(shape);
        reading
    }

    pub(super) fn load(&mut self) {
        self.loaded = true;
        self.lay_out();
        self.frame();
    }

    pub(super) fn lay_out(&mut self) {
        let characters = self.model.doc.settings.font_size.expect("a size") as u32;
        let lengths = self.model.doc.book.chapter_lengths.clone();
        for (chapter, length) in (0..).zip(lengths) {
            if self.loaded || chapter + 1 < self.model.doc.book.chapters.len() as u32 {
                let pages = pages(length, characters);
                self.model.pages.layouts.insert(chapter, pages);
            }
        }
    }

    pub(super) fn use_shape(&mut self, (shown, characters): Shape) {
        let settings = ReaderSettings {
            view: if shown == 0 {
                ReadingView::Scroll
            } else {
                ReadingView::Pages
            },
            font_size: Some(characters as f32),
            ..ReaderSettings::default()
        };
        self.geometry = match shown {
            1 => geometry::geometry(1280.0, 700.0, &settings, true),
            _ => geometry_of(settings.view),
        };
        self.model.use_settings(settings);
        self.model.use_layout_key(LayoutKey {
            scroll: shown == 0,
            ..key(characters as f32)
        });
        self.lay_out();
        self.frame();
    }

    fn store(&mut self, save: Option<PositionRequest>) {
        if let Some(save) = save {
            self.model.position_stored(&save.position);
            self.library = place(Some(save.position));
        }
    }

    pub(super) fn frame(&mut self) {
        let model = &mut self.model;
        model.pages.geometry = Some(self.geometry);
        if self.geometry.scroll {
            model.update_column(self.geometry, &NoMeasure);
        } else {
            model.update_spread_layouts(self.geometry, &NoMeasure);
        }
        if model.place.turn.is_some() || model.place.target.is_some() {
            return;
        }
        model.settle_back();
        if model.settle(self.geometry.scroll) {
            let save = model.save_position_request();
            self.store(save);
        }
    }

    pub(super) fn go(&mut self, (chapter, offset): (u32, u32)) {
        self.model.go_to(chapter, offset);
        self.frame();
    }

    fn jump(&mut self, why: KeptFor, to: (u32, u32)) {
        let kept = self.model.keep_place(why, to.0, to.1);
        self.store(kept.save);
        self.go(to);
    }

    pub(super) fn look(&mut self, to: (u32, u32)) {
        self.jump(KeptFor::Look, to);
    }

    pub(super) fn contents(&mut self, to: (u32, u32)) {
        self.jump(KeptFor::Jump, to);
    }

    #[track_caller]
    pub(super) fn back(&mut self) {
        assert!(self.model.go_back().is_some(), "a way back");
        self.frame();
    }

    pub(super) fn turn(&mut self, direction: Direction) {
        if self.geometry.scroll {
            let dy = if direction == Direction::Forward {
                150.0
            } else {
                -150.0
            };
            self.model.scroll_by(dy);
        } else {
            turn(&mut self.model, direction);
        }
        self.frame();
    }

    fn turn_to(&mut self, ends: impl Fn(&ReaderModel) -> bool) {
        for _ in 0..40 {
            if ends(&self.model) {
                return;
            }
            self.turn(Direction::Forward);
        }
        panic!("the pages end");
    }

    fn end(&self) -> Stored {
        let book = &self.model.doc.book;
        at(book.chapters.last()?, *book.chapter_lengths.last()?)
    }

    fn assert_read(&mut self, read: bool, what: &str) {
        let percent = self.model.percent();
        assert_eq!(percent == 100, read, "{what}: {percent} % shows");
        assert_eq!(self.model.percent_share() == 1.0, read, "{what}");
        let library = self.library.clone();
        assert_eq!(library == self.end(), read, "{what}: stores {library:?}");
    }

    fn assert_looks(&mut self, what: &str) {
        assert!(self.model.percent() < 100, "{what}: the page of the look");
        assert_eq!(self.library, self.end(), "{what}: the look stores nothing");
    }
}

pub(super) const BOOK: [u32; 2] = [200, 40];

fn finished(shape: Shape) -> Reading {
    let mut reading = Reading::open(&BOOK, None, shape);
    reading.go((1, 0));
    reading.turn_to(|model| model.at_end_of_book());
    reading
}

fn opened_again(shape: Shape) -> Reading {
    Reading::open(&BOOK, at("c1.xhtml", 40), shape)
}

fn shown_by_a_layout(shape: Shape) -> Reading {
    let mut reading = Reading::open(&BOOK, None, (shape.0, 5));
    reading.go((1, 0));
    reading.turn_to(|model| model.place.spread.chapter == 1 && model.current_offset() >= Some(10));
    reading.use_shape((shape.0, 40));
    assert!(reading.model.at_last_spread());
    reading
}

fn jumped_to_the_last_page(shape: Shape) -> Reading {
    let mut reading = Reading::open(&BOOK, None, shape);
    reading.go((1, 40));
    assert!(reading.model.at_last_spread());
    reading
}

fn before_the_end(shape: Shape) -> Reading {
    let mut reading = Reading::open(&BOOK, None, shape);
    reading.go((0, 95));
    reading
}

type Start = (&'static str, fn(Shape) -> Reading, bool);

const STARTS: [Start; 5] = [
    ("the end", finished, true),
    ("a finished book opens", opened_again, true),
    ("a layout shows the last page", shown_by_a_layout, false),
    ("a jump to the last page", jumped_to_the_last_page, false),
    ("before the end", before_the_end, false),
];

const FAR: (u32, u32) = (0, 5);

type Act = fn(&mut Reading);

type Way = (&'static str, Act, bool);

const WAYS: [Way; 12] = [
    ("nothing", |_| {}, true),
    (
        "a look, Back",
        |r| {
            r.look(FAR);
            r.back();
        },
        true,
    ),
    (
        "two looks, Back",
        |r| {
            r.look(FAR);
            r.look((0, 25));
            r.back();
        },
        true,
    ),
    (
        "a look, a new layout, Back",
        |r| {
            r.look(FAR);
            r.use_shape((1, 20));
            r.back();
        },
        true,
    ),
    (
        "a look, a page turn, Back",
        |r| {
            r.look(FAR);
            r.turn(Direction::Forward);
            r.back();
        },
        true,
    ),
    (
        "a jump, Back",
        |r| {
            r.contents(FAR);
            r.back();
        },
        true,
    ),
    (
        "a jump, a new layout, Back",
        |r| {
            r.contents(FAR);
            r.use_shape((0, 20));
            r.back();
        },
        true,
    ),
    (
        "a look, Stay here",
        |r| {
            r.look(FAR);
            assert!(r.model.place.stay_here());
            r.frame();
        },
        false,
    ),
    ("a jump", |r| r.contents(FAR), false),
    (
        "a jump, a look, Back",
        |r| {
            r.contents(FAR);
            r.look((0, 65));
            r.back();
        },
        false,
    ),
    ("the slider", |r| r.go(FAR), false),
    ("a page turn back", |r| r.turn(Direction::Backward), false),
];

#[test]
fn each_way_keeps_or_ends_a_book_that_was_read() {
    for shape in LAYOUTS {
        for (start, open, was_read) in STARTS {
            for (way, act, keeps) in WAYS {
                let what = format!("{shape:?}, {start}, {way}");
                let mut reading = open(shape);
                reading.assert_read(was_read, &format!("{what}: the start"));
                act(&mut reading);
                reading.assert_read(was_read && keeps, &what);
                let quit = at_quit(&mut reading.model);
                reading.library = quit.or(reading.library);
                reading.assert_read(was_read && keeps, &format!("{what}: the quit"));
            }
        }
    }
}

#[test]
fn a_new_text_size_window_size_or_view_neither_reads_nor_unreads_a_book() {
    let new = [
        TWO,
        ONE,
        COLUMN,
        (2, 5),
        (1, 5),
        (0, 5),
        (2, 20),
        (1, 40),
        (0, 20),
    ];
    for shape in LAYOUTS {
        for (start, open, was_read) in STARTS {
            for first in new {
                for second in new {
                    let mut reading = open(shape);
                    for layout in [first, second] {
                        reading.use_shape(layout);
                        let what = format!("{shape:?}, {start}, {first:?}, {second:?}");
                        reading.assert_read(was_read, &what);
                    }
                    let (stored, layout) = (reading.library.clone(), second);
                    let mut again = Reading::open(&BOOK, stored, layout);
                    again.assert_read(was_read, "the book opens again");
                }
            }
        }
    }
}

#[test]
fn a_jump_on_the_page_that_shows_changes_nothing() {
    for shape in LAYOUTS {
        for (start, open, was_read) in STARTS {
            for why in [KeptFor::Look, KeptFor::Jump] {
                let mut reading = open(shape);
                let offset = reading.model.current_offset().expect("a page");
                let shown = (reading.model.place.spread.chapter, offset);
                reading.jump(why, shown);
                assert_eq!(reading.model.place.back_to, None, "{shape:?}, {start}");
                reading.assert_read(was_read, &format!("{shape:?}, {start}, {why:?}"));
            }
        }
    }
}

#[test]
fn a_new_layout_that_shows_the_kept_page_ends_a_look_at_the_end_and_a_jump_below_it() {
    for (from, to) in [
        (ONE, (2, 10)),
        (ONE, (1, 40)),
        (TWO, (1, 40)),
        (ONE, (0, 5)),
    ] {
        for turns in [0, 1] {
            for (why, reads) in [(KeptFor::Look, true), (KeptFor::Jump, false)] {
                let what = format!("{from:?} to {to:?}, {why:?}, {turns} turns");
                let mut reading = finished(from);
                let first = if turns == 0 { (1, 20) } else { (1, 0) };
                reading.jump(why, if from == TWO { (1, 5) } else { first });
                for _ in 0..turns {
                    reading.turn(Direction::Backward);
                    reading.turn(Direction::Forward);
                }
                if why == KeptFor::Look {
                    reading.assert_looks(&what);
                }
                reading.use_shape(to);
                if reading.model.place.back_to.is_none() {
                    reading.assert_read(reads, &what);
                } else {
                    reading.back();
                    reading.assert_read(true, &what);
                }
            }
        }
    }
}

const MOVES_TO_THE_KEPT_PAGE: [(&str, Act); 5] = [
    ("a look", |r| r.look((1, 35))),
    ("the slider", |r| r.go((1, 35))),
    ("the End key", |r| r.go((1, 40))),
    ("the contents", |r| r.contents((1, 35))),
    ("a larger text", |r| r.use_shape((1, 400))),
];

#[test]
fn each_move_to_the_kept_page_gives_the_end_again_in_a_look_and_none_after_a_jump() {
    for shape in LAYOUTS {
        for (way, act) in MOVES_TO_THE_KEPT_PAGE {
            for why in [KeptFor::Look, KeptFor::Jump] {
                let what = format!("{shape:?}, {way}, {why:?}");
                let mut reading = finished(shape);
                reading.jump(why, (1, 0));
                if reading.model.place.back_to.is_none() {
                    continue;
                }
                act(&mut reading);
                if (way, why) == ("a look", KeptFor::Jump) {
                    assert!(reading.model.place.back_to.is_some(), "{what}");
                    assert!(reading.model.percent() < 100, "{what}");
                } else {
                    assert_eq!(reading.model.place.back_to, None, "{what}");
                    reading.assert_read(why == KeptFor::Look, &what);
                }
            }
        }
    }
}

#[test]
fn a_look_from_the_end_stores_no_lower_place_until_stay_here() {
    let moves: [(&str, Act); 5] = [
        ("the slider", |r| r.go((0, 65))),
        ("the contents", |r| r.contents((0, 65))),
        ("page turns", |r| {
            r.turn(Direction::Forward);
            r.turn(Direction::Backward);
        }),
        ("the Home key", |r| r.go((0, 0))),
        ("a new layout", |r| r.use_shape((1, 20))),
    ];
    for shape in LAYOUTS {
        for (way, act) in moves {
            let mut reading = finished(shape);
            reading.look(FAR);
            act(&mut reading);
            reading.assert_looks(&format!("{shape:?}, {way}"));
            assert_eq!(at_quit(&mut reading.model), None, "{shape:?}, {way}");
        }
    }
}

const SHAPES_BEFORE_THE_LOAD: [&[Shape]; 5] =
    [&[], &[ONE], &[TWO], &[(2, 20)], &[(1, 5), (0, 20), (1, 20)]];

#[test]
fn a_turn_to_the_last_page_counts_when_its_chapter_loads_after_new_layouts() {
    for shape in [TWO, ONE] {
        for new in SHAPES_BEFORE_THE_LOAD {
            let what = format!("{shape:?}, {new:?}");
            let mut reading = Reading::open_with(&[20, 5], None, shape, false);
            reading.turn_to(|model| model.place.spread.chapter == 1);
            new.iter().for_each(|shape| reading.use_shape(*shape));
            assert!(reading.model.percent() < 100, "{what}: the wait");
            reading.load();
            reading.assert_read(true, &what);
        }
    }
}

#[test]
fn a_turn_to_a_chapter_that_loads_late_does_not_read_its_later_pages() {
    for shape in [TWO, ONE] {
        for new in SHAPES_BEFORE_THE_LOAD {
            let what = format!("{shape:?}, {new:?}");
            let mut reading = Reading::open_with(&[20, 200], None, shape, false);
            reading.turn_to(|model| model.place.spread.chapter == 1);
            new.iter().for_each(|shape| reading.use_shape(*shape));
            reading.load();
            reading.assert_read(false, &what);
            reading.use_shape((shape.0, 400));
            assert!(reading.model.at_last_spread());
            reading.assert_read(false, &format!("{what}, larger pages"));
        }
    }
}

#[test]
fn a_book_that_fits_and_loads_late_is_read_after_new_layouts() {
    for shape in LAYOUTS {
        for new in SHAPES_BEFORE_THE_LOAD {
            let what = format!("{shape:?}, {new:?}");
            let mut reading = Reading::open_with(&[5], None, shape, false);
            new.iter().for_each(|shape| reading.use_shape(*shape));
            assert!(reading.model.percent() < 100, "{what}: the wait");
            reading.load();
            reading.assert_read(true, &what);
        }
    }
}

#[test]
fn a_book_that_fits_on_the_spread_is_read_from_its_open() {
    let ways: [(&str, Act); 7] = [
        ("nothing", |_| {}),
        ("a look", |r| r.look((0, 7))),
        ("two looks", |r| {
            r.look((0, 7));
            r.look((0, 2));
        }),
        ("a jump", |r| r.contents((0, 7))),
        ("the slider", |r| r.go((0, 7))),
        ("the End key", |r| r.go((0, 10))),
        ("smaller pages, a look, Back", |r| {
            r.use_shape((1, 2));
            r.look((0, 5));
            r.back();
        }),
    ];
    for shape in LAYOUTS {
        for (way, act) in ways {
            let what = format!("{shape:?}, {way}");
            let mut reading = Reading::open(&[10], None, shape);
            reading.assert_read(true, &format!("{what}: the open"));
            act(&mut reading);
            reading.assert_read(true, &what);
            let mut again = Reading::open(&[10], reading.library.clone(), shape);
            again.assert_read(true, &format!("{what}: opens again"));
        }
    }
}

#[test]
fn page_turns_read_the_book_after_a_layout_that_only_showed_its_last_page() {
    for shape in LAYOUTS {
        let mut reading = shown_by_a_layout(shape);
        reading.turn(Direction::Backward);
        reading.assert_read(false, "back");
        reading.turn_to(|model| model.at_end_of_book());
        reading.assert_read(true, "the turn to the last page");
    }
}

#[test]
fn a_finished_book_that_loads_late_stays_read_after_the_end_key() {
    let ways: [(&str, Act); 4] = [
        ("End", |r| r.go((1, 40))),
        ("a new layout, End", |r| {
            r.use_shape((1, 5));
            r.go((1, 40));
        }),
        ("End, a new layout", |r| {
            r.go((1, 40));
            r.use_shape((2, 20));
        }),
        ("the slider, End", |r| {
            r.go((1, 5));
            r.go((1, 40));
        }),
    ];
    for shape in LAYOUTS {
        for (way, act) in ways {
            let what = format!("{shape:?}, {way}");
            let mut reading = Reading::open_with(&BOOK, at("c1.xhtml", 40), shape, false);
            act(&mut reading);
            reading.load();
            reading.assert_read(true, &what);
            assert_eq!(at_quit(&mut reading.model), None, "{what}");
        }
    }
}

#[test]
fn page_turns_in_a_look_to_a_last_page_that_a_layout_showed_store_the_end() {
    for shape in LAYOUTS {
        let mut reading = shown_by_a_layout(shape);
        reading.look((0, 100));
        assert!(reading.model.place.back_to.is_some(), "{shape:?}");
        reading.turn_to(|model| model.at_end_of_book());
        reading.assert_read(true, &format!("{shape:?}"));
    }
}

#[test]
fn two_jumps_on_the_last_page_before_a_frame_keep_the_book_read() {
    for shape in LAYOUTS {
        for (first, second) in [(35, 37), (40, 37), (37, 40)] {
            let mut reading = finished(shape);
            reading.model.go_to(1, first);
            reading.go((1, second));
            reading.assert_read(true, &format!("{shape:?}, {first}, {second}"));
        }
    }
}

#[test]
fn a_small_scroll_away_from_the_last_screen_is_stored_at_once() {
    let mut reading = jumped_to_the_last_page(COLUMN);
    let (page, before) = (reading.model.place.spread, reading.library.clone());
    reading.model.scroll_by(-160.0);
    reading.frame();
    assert_eq!(reading.model.place.spread, page, "the same page");
    let shown = place(reading.model.spread_position());
    assert_ne!(shown, before);
    assert_eq!(reading.library, shown);
}
