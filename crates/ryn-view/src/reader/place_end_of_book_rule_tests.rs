use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use super::jump_before_a_frame_tests::{ENDS, Stored, at, at_quit, geometry_of, place};
use super::jump_to_the_end_tests::{NoMeasure, book, key, layout, source, turn};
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
/// The last screen shows the last two chapters.
pub(super) const LOW_COLUMN: Shape = (0, 40);

/// Of `key`: a page of this height holds as many characters as the size of the text.
const PAGE_HEIGHT: f32 = 600.0;

pub(super) struct Reading {
    pub(super) model: ReaderModel,
    geometry: Geometry,
    pub(super) library: Stored,
    pub(super) loaded: bool,
    /// The characters of the last chapter after its last line, such as hidden text.
    hidden: u32,
}

/// The tests lay out the same few chapters again and again: each thread makes each layout once.
fn pages(end: u32, characters: u32) -> Arc<ChapterLayout> {
    thread_local! {
        static MADE: RefCell<HashMap<(u32, u32), Arc<ChapterLayout>>> = RefCell::default();
    }
    MADE.with_borrow_mut(|made| {
        let layout = made.entry((end, characters));
        layout.or_insert_with(|| new_pages(end, characters)).clone()
    })
}

fn picture_pages() -> Arc<ChapterLayout> {
    let without_text = |page: &Arc<Page>| {
        Arc::new(Page {
            lines: vec![],
            start: 0,
            end: 0,
            ..Page::clone(page)
        })
    };
    let pages = layout(50, 300.0);
    Arc::new(ChapterLayout {
        pages: pages.pages.iter().map(without_text).collect(),
        complete: true,
    })
}

fn new_pages(end: u32, characters: u32) -> Arc<ChapterLayout> {
    if end == 0 {
        return picture_pages();
    }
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
        Reading::open_hidden(lengths, 0, stored, shape, loaded)
    }

    pub(super) fn open_hidden(
        lengths: &[u32],
        hidden: u32,
        stored: Stored,
        shape: Shape,
        loaded: bool,
    ) -> Reading {
        let names = (0..lengths.len()).map(|chapter| format!("c{chapter}.xhtml"));
        let book = ReaderBook {
            chapters: names.collect(),
            chapter_lengths: lengths.to_vec(),
            position: stored
                .clone()
                .map(|(chapter, offset)| ReadingPosition { chapter, offset }),
            ..book()
        };
        let mut reading = Reading {
            model: ReaderModel::new(source(), book, ReaderSettings::default()),
            geometry: geometry_of(ReadingView::Pages),
            library: stored,
            loaded,
            hidden,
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
        let key = self.model.pages.layout_key.expect("a layout");
        let characters = (key.font_size * key.height / PAGE_HEIGHT) as u32;
        let lengths = self.model.doc.book.chapter_lengths.clone();
        for (chapter, length) in (0..).zip(lengths) {
            let last = chapter + 1 == self.model.doc.book.chapters.len() as u32;
            if self.loaded || !last {
                let end = if last { length - self.hidden } else { length };
                let pages = pages(end, characters);
                self.model.pages.layouts.insert(chapter, pages);
            }
        }
    }

    pub(super) fn use_shape(&mut self, shape: Shape) {
        self.use_shape_before_a_frame(shape);
        self.frame();
    }

    fn use_shape_before_a_frame(&mut self, (shown, characters): Shape) {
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
    }

    /// As the contents panel: the settings and the layout stay.
    pub(super) fn show_pages(&mut self, pages: usize) {
        self.geometry.pages = pages;
        self.frame();
    }

    pub(super) fn resize(&mut self, characters: u32) {
        let old = self.model.pages.layout_key.expect("a layout");
        let height = PAGE_HEIGHT * characters as f32 / old.font_size;
        self.model.use_layout_key(LayoutKey { height, ..old });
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
        if model.place.turn.is_some() || model.place.target().is_some() {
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
        self.jump_before_a_frame(why, to);
        self.frame();
    }

    fn jump_before_a_frame(&mut self, why: KeptFor, to: (u32, u32)) {
        let kept = self.model.keep_place(why, to.0, to.1);
        self.store(kept.save);
        self.model.go_to(to.0, to.1);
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

    pub(super) fn turn_to(&mut self, ends: impl Fn(&ReaderModel) -> bool) {
        for _ in 0..40 {
            if ends(&self.model) {
                return;
            }
            self.turn(Direction::Forward);
        }
        panic!("the pages end");
    }

    pub(super) fn shown(&self) -> (SpreadRef, f32) {
        (self.model.place.spread, self.model.place.scroll_y)
    }

    fn end(&self) -> Stored {
        let book = &self.model.doc.book;
        at(book.chapters.last()?, *book.chapter_lengths.last()?)
    }

    pub(super) fn assert_read(&mut self, read: bool, what: &str) {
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
    reading.go((0, BOOK[0] - 2 * shape.1));
    reading.turn_to(|model| model.at_end_of_book());
    reading
}

fn opened_again(shape: Shape) -> Reading {
    Reading::open(&BOOK, at("c1.xhtml", 40), shape)
}

fn opened_again_before_a_frame(shape: Shape) -> Reading {
    let mut reading = opened_again(shape);
    let doc = &reading.model.doc;
    reading.model = ReaderModel::new(doc.source.clone(), doc.book.clone(), doc.settings);
    reading.use_shape_before_a_frame(shape);
    reading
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
    reading.go((0, 125));
    reading
}

type Start = (&'static str, fn(Shape) -> Reading, bool);

const STARTS: [Start; 6] = [
    ("the end", finished, true),
    ("a finished book opens", opened_again, true),
    (
        "a finished book opens, no frame",
        opened_again_before_a_frame,
        true,
    ),
    ("a layout shows the last page", shown_by_a_layout, false),
    ("a jump to the last page", jumped_to_the_last_page, false),
    ("before the end", before_the_end, false),
];

const FAR: (u32, u32) = (0, 5);

pub(super) type Act = fn(&mut Reading);

type Way = (&'static str, Act, bool);

const WAYS: [Way; 20] = [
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
        "two looks, Back, two times",
        |r| {
            for _ in 0..2 {
                r.look(FAR);
                r.look((0, 25));
                r.back();
            }
        },
        true,
    ),
    (
        "a look, Back before a frame",
        |r| {
            r.jump_before_a_frame(KeptFor::Look, FAR);
            r.back();
        },
        true,
    ),
    (
        "a jump, Back before a frame",
        |r| {
            r.jump_before_a_frame(KeptFor::Jump, FAR);
            r.back();
        },
        true,
    ),
    (
        "a look, the slider to the last page before a frame",
        |r| {
            r.jump_before_a_frame(KeptFor::Look, FAR);
            r.go((1, 35));
        },
        true,
    ),
    (
        "a jump, the End key before a frame",
        |r| {
            r.jump_before_a_frame(KeptFor::Jump, FAR);
            r.go((1, 40));
        },
        true,
    ),
    (
        "a jump, the slider to the last page before a frame",
        |r| {
            r.jump_before_a_frame(KeptFor::Jump, FAR);
            r.go((1, 35));
        },
        false,
    ),
    (
        "a new layout, a look, Back",
        |r| {
            r.use_shape((1, 5));
            r.look(FAR);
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
        "a look, the view Scroll, Back",
        |r| {
            r.look(FAR);
            r.use_shape(LOW_COLUMN);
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
            assert_eq!(r.library, place(r.model.spread_position()), "the page");
        },
        false,
    ),
    (
        "a look, Stay here, a look, Back",
        |r| {
            r.look(FAR);
            assert!(r.model.place.stay_here());
            r.frame();
            r.look((1, 5));
            r.back();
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
    (
        "a page turn back",
        |r| {
            r.frame();
            r.turn(Direction::Backward);
        },
        false,
    ),
];

fn assert_each_way(shape: Shape, starts: &[Start]) {
    for &(start, open, was_read) in starts {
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

fn starts(read: bool) -> Vec<Start> {
    let starts = STARTS.into_iter();
    starts
        .filter(|(_, _, was_read)| *was_read == read)
        .collect()
}

#[test]
fn each_way_keeps_or_ends_a_book_that_was_read_in_the_pages() {
    assert_each_way(TWO, &STARTS);
    assert_each_way(ONE, &STARTS);
}

#[test]
fn each_way_keeps_or_ends_a_book_that_was_read_in_the_column() {
    assert_each_way(COLUMN, &starts(true));
}

#[test]
fn no_way_reads_a_book_that_was_not_read_in_the_column() {
    assert_each_way(COLUMN, &starts(false));
}

#[test]
fn each_way_keeps_or_ends_a_book_that_was_read_in_a_low_column() {
    assert_each_way(LOW_COLUMN, &starts(true));
}

#[test]
fn no_way_reads_a_book_that_was_not_read_in_a_low_column() {
    assert_each_way(LOW_COLUMN, &starts(false));
}

#[test]
fn back_to_the_end_before_the_next_frame_stores_no_lower_place() {
    for shape in [TWO, ONE, COLUMN, LOW_COLUMN] {
        for why in [KeptFor::Look, KeptFor::Jump] {
            for end in ENDS {
                let mut reading = finished(shape);
                reading.jump(why, FAR);
                assert!(reading.model.go_back().is_some());
                let last = end(&mut reading.model).or(reading.library);
                assert_eq!(last, at("c1.xhtml", 40), "{shape:?}, {why:?}");
            }
        }
    }
}

#[test]
fn back_to_the_end_shows_the_last_page_again() {
    for shape in [TWO, ONE, COLUMN, LOW_COLUMN] {
        for why in [KeptFor::Look, KeptFor::Jump] {
            for has_frame in [true, false] {
                let mut reading = finished(shape);
                let last = reading.shown();
                reading.jump_before_a_frame(why, FAR);
                if has_frame {
                    reading.frame();
                }
                reading.back();
                assert_eq!(reading.shown(), last, "{shape:?}, {why:?}, {has_frame}");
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
    // A book that opens again depends only on the stored place and the layout.
    let mut opened = Vec::new();
    for shape in LAYOUTS {
        for (start, open, was_read) in STARTS {
            let mut reading = open(shape);
            for layout in new.into_iter().chain(new.into_iter().rev()) {
                let what = format!("{shape:?}, {start}, then {layout:?}");
                reading.use_shape(layout);
                reading.assert_read(was_read, &what);
                let again = (reading.library.clone(), layout);
                if !opened.contains(&again) {
                    let mut again = Reading::open(&BOOK, reading.library.clone(), layout);
                    again.assert_read(was_read, &format!("{what}: opens again"));
                    opened.push((reading.library.clone(), layout));
                }
            }
        }
    }
}

#[test]
fn a_jump_on_the_page_that_shows_changes_nothing() {
    for shape in [TWO, ONE, COLUMN, LOW_COLUMN] {
        for (start, open, was_read) in STARTS {
            for why in [KeptFor::Look, KeptFor::Jump] {
                for in_the_last_page in [false, true] {
                    let what = format!("{shape:?}, {start}, {why:?}, {in_the_last_page}");
                    let mut reading = open(shape);
                    reading.frame();
                    if in_the_last_page && !reading.model.at_last_spread() {
                        continue;
                    }
                    let offset = reading.model.current_offset().expect("a page");
                    let top = (reading.model.place.spread.chapter, offset);
                    let (page, library) = (reading.shown(), reading.library.clone());
                    reading.jump(why, if in_the_last_page { (1, 35) } else { top });
                    assert_eq!(reading.model.place.back_to, None, "{what}");
                    assert_eq!(reading.shown(), page, "{what}");
                    assert_eq!(reading.library, library, "{what}");
                    reading.assert_read(was_read, &what);
                }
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

type MoveBack = (&'static str, (u32, u32), Act);

const MOVES_TO_THE_KEPT_PAGE: [MoveBack; 5] = [
    ("a look", FAR, |r| r.look((1, 35))),
    ("the slider", FAR, |r| r.go((1, 35))),
    ("the End key", FAR, |r| r.go((1, 40))),
    ("the contents", FAR, |r| r.contents((1, 35))),
    ("a larger text", (1, 0), |r| r.use_shape((1, 400))),
];

#[test]
fn each_move_to_the_kept_page_gives_the_end_again_in_a_look_and_none_after_a_jump() {
    for shape in [TWO, ONE, COLUMN, LOW_COLUMN] {
        for (way, from, act) in MOVES_TO_THE_KEPT_PAGE {
            for why in [KeptFor::Look, KeptFor::Jump] {
                let what = format!("{shape:?}, {way}, {why:?}");
                let mut reading = finished(shape);
                reading.jump(why, from);
                if reading.model.place.back_to.is_none() {
                    assert_ne!(from, FAR, "{what}");
                    continue;
                }
                act(&mut reading);
                if (way, why) == ("a look", KeptFor::Jump) {
                    reading.assert_read(false, &what);
                    reading.back();
                    reading.assert_read(false, &format!("{what}, Back"));
                } else {
                    assert_eq!(reading.model.place.back_to, None, "{what}");
                    reading.assert_read(why == KeptFor::Look, &what);
                }
                let quit = at_quit(&mut reading.model);
                assert_eq!(quit, None, "{what}: the quit");
            }
        }
    }
}

#[test]
fn page_turns_to_the_kept_page_in_a_new_layout_keep_the_end_only_in_a_look() {
    for (from, to) in [(TWO, (2, 5)), (TWO, (1, 5)), (ONE, (1, 5))] {
        for why in [KeptFor::Look, KeptFor::Jump] {
            let what = format!("{from:?} to {to:?}, {why:?}");
            let mut reading = finished(from);
            reading.jump(why, (0, 185));
            reading.use_shape(to);
            reading.turn_to(|model| model.place.back_to.is_none());
            assert!(!reading.model.at_last_spread(), "{what}: pages follow");
            reading.assert_read(why == KeptFor::Look, &what);
            assert_eq!(at_quit(&mut reading.model), None, "{what}: the quit");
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
            assert_eq!(reading.model.place.back_to, None, "{what}");
            reading.assert_read(true, &what);
            let mut again = Reading::open(&[10], reading.library.clone(), shape);
            again.assert_read(true, &format!("{what}: opens again"));
        }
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
fn only_a_voice_that_begins_on_the_last_page_keeps_the_end_of_a_finished_book() {
    for shape in LAYOUTS {
        let mut model = opened_again(shape).model;
        model.begin_voice((0, 0));
        assert_eq!(
            model.end_ahead(),
            None,
            "{shape:?}: far before the last page"
        );
        model.begin_voice(model.listen_start());
        assert!(model.end_ahead().is_some(), "{shape:?}: the last page");
    }
}
