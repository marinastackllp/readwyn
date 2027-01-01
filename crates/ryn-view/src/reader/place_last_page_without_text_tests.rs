use std::sync::Arc;

use ryn_api::{ImageBlock, ReaderBook, RenderBlock, RenderChapter};

use super::jump_to_the_end_tests::{book, key, source, turn};
use super::*;
use crate::reader::continuous::{PicturePlace, Reach};
use crate::reader::flow::{SCROLL_PAGE_HEIGHT, is_blank};
use crate::reader::geometry::Geometry;
use crate::reader::held::ReadPoint;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use crate::reader::layout::{Line, Need};
use crate::reader::model::LayoutKey;

const TEXT: &str =
    "The keeper went down the stairs and out into the cold grey morning to look at the sea.";
const TEXT_LENGTH: u32 = TEXT.len() as u32;
const LINE: &str = "He waited.";
type View = (usize, f32);

const PAGES: [View; 2] = [(1, 160.0), (2, 160.0)];
const SCROLL: [View; 3] = [(0, 60.0), (0, 160.0), (0, 400.0)];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tail {
    Text,
    Rules(u32),
    EmptyLines(u32),
    Pictures(u32),
    PictureInEmptyLines(u32),
    PicturesBeforeText(u32),
    PicturesBeforeLine(u32),
}

macro_rules! for_each_ending {
    ($name:ident, $check:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn text() {
                $check(Tail::Text);
            }

            #[test]
            fn a_rule() {
                $check(Tail::Rules(1));
            }

            #[test]
            fn three_rules() {
                $check(Tail::Rules(3));
            }

            #[test]
            fn an_empty_line() {
                $check(Tail::EmptyLines(1));
            }

            #[test]
            fn five_empty_lines() {
                $check(Tail::EmptyLines(5));
            }

            #[test]
            fn a_picture() {
                $check(Tail::Pictures(1));
            }

            #[test]
            fn four_pictures() {
                $check(Tail::Pictures(4));
            }

            #[test]
            fn a_picture_in_empty_lines() {
                $check(Tail::PictureInEmptyLines(5));
            }
        }
    };
}

#[derive(Debug, Clone, Copy)]
struct Book {
    paragraphs: u32,
    tail: Tail,
}

fn empty_lines(count: u32, offset: u32) -> impl Iterator<Item = RenderBlock> {
    (0..count).map(move |_| RenderBlock::Text(paragraph("\u{a0}", offset)))
}

fn picture(offset: u32) -> RenderBlock {
    RenderBlock::Image(ImageBlock {
        path: "plate.jpg".into(),
        width: Some(400),
        height: Some(300),
        offset,
        ..ImageBlock::default()
    })
}

fn books(tail: Tail) -> impl Iterator<Item = Book> {
    (0..=4).map(move |paragraphs| Book { paragraphs, tail })
}

impl Book {
    fn last_chapter(self) -> RenderChapter {
        let text = self.paragraphs * TEXT_LENGTH;
        let mut blocks: Vec<_> = (0..self.paragraphs)
            .map(|n| RenderBlock::Text(paragraph(TEXT, n * TEXT_LENGTH)))
            .collect();
        let mut length = text;
        match self.tail {
            Tail::Text => {
                blocks.push(RenderBlock::Text(paragraph(TEXT, text)));
                length += TEXT_LENGTH;
            }
            Tail::Rules(count) => blocks.extend((0..count).map(|_| RenderBlock::Rule {
                offset: text,
                before_notes: false,
                width: None,
                space: None,
            })),
            Tail::EmptyLines(count) => blocks.extend(empty_lines(count, text)),
            Tail::Pictures(count) => {
                let offset = if text == 0 { 0 } else { text + 1 };
                blocks.extend((offset..offset + count).map(picture));
                length = offset + count;
            }
            Tail::PicturesBeforeText(count) | Tail::PicturesBeforeLine(count) => {
                let offset = if text == 0 { 0 } else { text + 1 };
                let is_line = matches!(self.tail, Tail::PicturesBeforeLine(_));
                let last = if is_line { LINE } else { TEXT };
                blocks.extend((0..count).map(|_| picture(offset)));
                blocks.push(RenderBlock::Text(paragraph(last, offset)));
                length = offset + last.len() as u32;
            }
            Tail::PictureInEmptyLines(count) => {
                let offset = if text == 0 { 0 } else { text + 1 };
                length = offset + 1;
                blocks.extend(empty_lines(count, text));
                blocks.push(picture(offset));
                blocks.extend(empty_lines(count, length));
            }
        }
        RenderChapter {
            index: 1,
            path: "c1.xhtml".into(),
            blocks,
            length: length.max(1),
            ..RenderChapter::default()
        }
    }

    fn chapters(self) -> [RenderChapter; 2] {
        let first = RenderChapter {
            path: "c0.xhtml".into(),
            blocks: vec![RenderBlock::Text(paragraph(TEXT, 0))],
            length: TEXT_LENGTH,
            ..RenderChapter::default()
        };
        [first, self.last_chapter()]
    }

    fn open(self, view: View) -> Reading {
        let chapters = self.chapters();
        let lengths = chapters.iter().map(|c| c.length).collect();
        let mut reading = Reading::before_the_chapters(view, lengths, None);
        for chapter in chapters {
            let index = chapter.index;
            let model = &mut reading.model;
            model.pages.chapters.insert(index, Arc::new(chapter));
            model.lay_out(index, Need::All, None, &FakeMeasure);
        }
        reading.frame();
        reading
    }
}

struct Reading {
    model: ReaderModel,
    geometry: Geometry,
}

impl Reading {
    fn before_the_chapters(
        view: View,
        chapter_lengths: Vec<u32>,
        position: Option<ReadingPosition>,
    ) -> Reading {
        let (pages, view_height) = view;
        let scroll = pages == 0;
        let settings = ReaderSettings {
            view: if scroll {
                ReadingView::Scroll
            } else {
                ReadingView::Pages
            },
            ..ReaderSettings::default()
        };
        let book = ReaderBook {
            chapter_lengths,
            position,
            ..book()
        };
        let geometry = Geometry {
            pages: pages.max(1),
            left: 0.0,
            page_width: 228.0,
            page_height: 160.0,
            margin_x: 64.0,
            margin_top: 50.0,
            margin_bottom: 50.0,
            head_top: 10.0,
            number_top: 140.0,
            turn_buttons: false,
            scroll,
            view_height,
        };
        let mut model = ReaderModel::new(source(), book, settings);
        model.use_layout_key(LayoutKey {
            width: 100.0,
            height: if scroll { SCROLL_PAGE_HEIGHT } else { 60.0 },
            scroll,
            ..key(10.0)
        });
        Reading { model, geometry }
    }

    fn open_again(&self, view: View, position: Option<ReadingPosition>) -> Reading {
        assert_eq!(self.geometry.scroll, view.0 == 0, "another layout");
        let lengths = self.model.doc.book.chapter_lengths.clone();
        let mut again = Reading::before_the_chapters(view, lengths, position);
        let (from, to) = (&self.model.pages, &mut again.model.pages);
        to.chapters.clone_from(&from.chapters);
        to.layouts.clone_from(&from.layouts);
        to.counts.clone_from(&from.counts);
        to.counted.clone_from(&from.counted);
        again.frame();
        again
    }

    fn frame(&mut self) -> Option<ReadingPosition> {
        let model = &mut self.model;
        model.pages.geometry = Some(self.geometry);
        if self.geometry.scroll {
            model.update_column(self.geometry, &FakeMeasure);
        } else {
            model.update_spread_layouts(self.geometry, &FakeMeasure);
        }
        model.settle_back();
        model.settle(self.geometry.scroll);
        model.save_position_request().map(|save| save.position)
    }

    fn turn_to_last_chapter(&mut self) {
        while self.model.place.spread.chapter == 0 {
            turn(&mut self.model, Direction::Forward);
            self.frame();
        }
    }
    fn lines(&self) -> Vec<u32> {
        let pages = &self.model.pages.layouts[&1].pages;
        let mut lines = Vec::new();
        for (index, page) in pages.iter().enumerate() {
            if is_blank(pages, index) {
                lines.push(page.start);
            }
            let texts = page.lines.iter().filter(|line| line.has_text());
            lines.extend(texts.map(|line| line.fragments[0].start));
        }
        lines
    }

    fn shows_text_from(&self, offset: u32) -> bool {
        let model = &self.model;
        let starts_there = |line: &Line| line.has_text() && line.fragments[0].start == offset;
        if self.geometry.scroll {
            let (place, height) = (model.column_place(), self.geometry.view_height);
            let lines = model.column().text_lines_in_view(place, height);
            return lines
                .iter()
                .any(|(c, line)| (*c, line.start) == (1, offset));
        }
        let pages = model.shown_layout_pages();
        pages
            .iter()
            .any(|(_, page)| page.lines.iter().any(starts_there))
    }

    fn place(&self) -> (u32, u32) {
        let place = self.model.spread_position().expect("a place");
        (self.model.doc.chapter_numbers[&place.chapter], place.offset)
    }

    fn reach_of(&self, chapter: u32, offset: u32) -> Reach {
        let model = &self.model;
        let shown: Vec<_> = if self.geometry.scroll {
            let column = model.column();
            column.lines_in_view(model.column_place(), self.geometry.view_height)
        } else {
            let pages = model.shown_layout_pages().into_iter();
            pages.map(|(c, page)| (c, page.start..page.end)).collect()
        };
        model.reach(chapter, offset, &shown)
    }

    fn reach(&mut self, offset: u32) -> Reach {
        self.reach_in(1, offset)
    }

    fn reach_in(&mut self, chapter: u32, offset: u32) -> Reach {
        let reach = self.reach_of(chapter, offset);
        let model = &mut self.model;
        let lines = model.lines_to(ReadPoint::text(chapter, offset));
        let end = if reach == Reach::Shown {
            model.read_shown_line(chapter, offset)
        } else {
            model.end_ahead_of(chapter, offset)
        };
        match reach {
            Reach::Next => turn(model, Direction::Forward),
            Reach::Go => model.go_to(chapter, model.offset_in_line(chapter, offset)),
            Reach::Shown => {}
            Reach::Scroll(dy) => {
                model.scroll_by(dy);
            }
            Reach::Previous => panic!("{reach:?} to {offset}"),
        }
        model.finish_reading(lines, end);
        self.frame();
        reach
    }

    fn reach_picture(&mut self, picture: PicturePlace) -> Reach {
        let model = &mut self.model;
        let reach = model.reach_picture(1, picture);
        let at = model.picture_point(1, picture).expect("a picture");
        let lines = model.lines_to(at);
        let end = if reach == Reach::Shown {
            model.read_shown_picture(1, picture)
        } else {
            model.end_ahead_of_picture(1, picture)
        };
        match reach {
            Reach::Next => turn(model, Direction::Forward),
            Reach::Go => model.show_picture(1, picture),
            Reach::Shown => {}
            Reach::Scroll(_) | Reach::Previous => panic!("{reach:?} to {picture:?}"),
        }
        model.finish_reading(lines, end);
        self.frame();
        reach
    }

    fn pictures(&self) -> Vec<PicturePlace> {
        let pages = self.model.pages.layouts[&1].pages.iter().enumerate();
        let counts = pages.map(|(page, of)| (page, of.images.len()));
        let of_page = |(page, count): (usize, usize)| {
            (0..count).map(move |number| PicturePlace { page, number })
        };
        counts.flat_map(of_page).collect()
    }

    fn assert_stores_the_end(&mut self, what: &str) {
        let (chapter, end) = self.model.end_of_book(true);
        let stored = self.model.close_request().position;
        let end = self.model.position_of(Spot::text(chapter, end));
        assert!(stored.is_some(), "{what}");
        assert_eq!(stored, end, "{what}");
    }

    fn is_finished(&self, place: &ReadingPosition) -> bool {
        let chapter = self.model.doc.chapter_numbers[&place.chapter];
        self.model.percent_at(chapter, place.offset) >= 100
    }
}

fn go_to_the_last_page(tail: Tail, views: &[View]) {
    let mut jumps = 0;
    for book in books(tail) {
        let laid_out = book.open(views[0]);
        for &view in views {
            let opened = laid_out.open_again(view, None);
            if opened.model.percent() == 100 {
                continue;
            }
            let last = opened.model.page_total().expect("the pages are counted");
            for page in last.saturating_sub(2).max(1)..=last {
                for why in [None, Some(KeptFor::Jump)] {
                    let what = format!("{book:?}, {view:?}, page {page} of {last}, {why:?}");
                    let mut reading = opened.open_again(view, None);
                    let to = reading.model.page_place(page).expect("a page of the book");
                    if let Some(why) = why {
                        reading.model.keep_place_for(why, to);
                    }
                    reading.model.go_to_spot(to);
                    let stored = reading.frame();
                    assert!(reading.model.percent() < 100, "{what}: the footer");
                    if let Some(stored) = stored {
                        assert!(!reading.is_finished(&stored), "{what}: {stored:?}");
                        let mut again = opened.open_again(view, Some(stored.clone()));
                        assert!(again.model.percent() < 100, "{what}: opens again");
                        assert_eq!(again.frame(), None, "{what}: opens again");
                    }
                    jumps += 1;
                }
            }
        }
    }
    assert!(jumps > 40, "{jumps} jumps");
}

for_each_ending!(
    go_to_the_last_page_does_not_finish_the_book,
    |tail: Tail| go_to_the_last_page(tail, &PAGES)
);
for_each_ending!(
    go_to_the_last_page_of_the_column_does_not_finish_the_book,
    |tail: Tail| go_to_the_last_page(tail, &SCROLL)
);
for_each_ending!(
    a_turn_finishes_the_book_only_at_its_last_page,
    turn_to_the_last_page
);

fn turn_to_the_last_page(tail: Tail) {
    for book in books(tail) {
        let laid_out = book.open(PAGES[0]);
        for view in PAGES {
            let mut reading = laid_out.open_again(view, None);
            while !reading.model.at_last_spread() {
                let what = format!("{book:?}, {view:?}, {:?}", reading.model.place.spread);
                assert!(reading.model.percent() < 100, "{what}");
                turn(&mut reading.model, Direction::Forward);
                reading.frame();
            }
            assert_eq!(reading.model.percent(), 100, "{book:?}, {view:?}");
        }
    }
}

for_each_ending!(
    a_screen_reader_that_reads_each_line_finishes_the_book_at_its_last_page,
    |tail: Tail| {
        let can_go_over = matches!(tail, Tail::EmptyLines(5) | Tail::PictureInEmptyLines(_));
        assert_eq!(read_each_line(tail) > 0, can_go_over);
    }
);

fn read_each_line(tail: Tail) -> u32 {
    let mut went_over = 0;
    for book in books(tail) {
        let laid_out = book.open(PAGES[0]);
        for view in PAGES {
            let what = format!("{book:?}, {view:?}");
            let mut reading = laid_out.open_again(view, None);
            reading.turn_to_last_chapter();
            for line in reading.lines() {
                let reach = reading.reach(line);
                went_over += u32::from(reach == Reach::Go && reading.model.at_last_spread());
            }
            if !reading.model.at_last_spread() {
                continue;
            }
            assert_eq!(reading.model.percent(), 100, "{what}");
            reading.assert_stores_the_end(&what);
        }
    }
    went_over
}

for_each_ending!(
    a_jump_of_a_screen_reader_over_a_line_does_not_finish_the_book,
    |tail: Tail| jump_over_a_line(books(tail).take(4), PAGES[0])
);
for_each_ending!(
    a_jump_of_a_screen_reader_over_a_line_does_not_finish_a_book_of_four_paragraphs,
    |tail: Tail| jump_over_a_line(books(tail).skip(4), PAGES[0])
);
for_each_ending!(
    a_jump_of_a_screen_reader_over_a_line_of_two_pages_does_not_finish_the_book,
    |tail: Tail| jump_over_a_line(books(tail), PAGES[1])
);

fn jump_over_a_line(books: impl Iterator<Item = Book>, view: View) {
    let mut pairs = 0;
    for book in books {
        let opened = book.open(view);
        let lines = opened.lines();
        let mut reading = opened.open_again(view, None);
        reading.turn_to_last_chapter();
        for from in 0..lines.len() {
            reading.reach(lines[from]);
            if reading.model.at_last_spread() {
                break;
            }
            let over_a_line = |to: &usize| {
                let between = lines[from] + 1..lines[*to];
                lines[from + 1..*to]
                    .iter()
                    .any(|line| between.contains(line))
            };
            let ends: Vec<_> = (from + 2..lines.len())
                .filter(over_a_line)
                .filter(|to| reading.reach_of(1, lines[*to]) == Reach::Go)
                .collect();
            for to in &ends {
                let what = || format!("{book:?}, {view:?}, {} to {}", lines[from], lines[*to]);
                let end = reading.model.end_ahead_of(1, lines[*to]);
                assert_eq!(end, None, "{}", what());
                pairs += 1;
                if from > 0 && Some(to) != ends.last() {
                    continue;
                }
                let mut jump = opened.open_again(view, None);
                jump.turn_to_last_chapter();
                for line in &lines[..=from] {
                    jump.reach(*line);
                }
                assert_eq!(jump.reach(lines[*to]), Reach::Go, "{}", what());
                assert!(jump.model.percent() < 100, "{}", what());
            }
        }
    }
    assert!(pairs > 20, "{pairs} jumps");
}

fn long_endings(count: u32) -> [Tail; 4] {
    [
        Tail::EmptyLines(count),
        Tail::Pictures(count.min(16)),
        Tail::PicturesBeforeText(count.min(16)),
        Tail::PictureInEmptyLines(count),
    ]
}

fn read_each_line_of_the_column(tails: &[Tail], paragraphs: u32) -> u32 {
    let views = [(0, 60.0), (0, 240.0), (0, 600.0)];
    let mut went_over = 0;
    for &tail in tails {
        let book = Book { paragraphs, tail };
        let laid_out = book.open(views[0]);
        for view in views {
            let mut reading = laid_out.open_again(view, None);
            for line in reading.lines() {
                reading.reach(line);
            }
            let what = format!("{book:?}, {view:?}");
            let ends_with_line = !matches!(tail, Tail::Pictures(_) | Tail::PictureInEmptyLines(_));
            if ends_with_line {
                assert_eq!(reading.model.percent(), 100, "{what}: each line");
            }
            let end = reading.model.chapter_end(1).expect("a whole chapter");
            went_over += u32::from(reading.reach(end) == Reach::Go);
            assert_eq!(reading.model.percent(), 100, "{what}: the end");
        }
    }
    went_over
}

mod a_screen_reader_that_reads_each_line_of_the_column_finishes_the_book {
    use super::*;

    #[test]
    fn with_one_or_five_blocks_after_a_paragraph() {
        for count in [1, 5] {
            read_each_line_of_the_column(&long_endings(count), 1);
        }
    }

    #[test]
    fn with_one_block_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(1), 4);
    }

    #[test]
    fn with_five_blocks_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(5), 4);
    }

    #[test]
    fn with_forty_blocks_after_a_paragraph() {
        assert!(read_each_line_of_the_column(&long_endings(40), 1) > 0);
    }

    #[test]
    fn with_forty_blocks_after_four_paragraphs() {
        assert!(read_each_line_of_the_column(&long_endings(40), 4) > 0);
    }

    #[test]
    fn with_eighty_blocks_after_a_paragraph() {
        assert!(read_each_line_of_the_column(&long_endings(80), 1) > 0);
    }

    #[test]
    fn with_eighty_empty_lines_after_four_paragraphs() {
        assert!(read_each_line_of_the_column(&long_endings(80)[..2], 4) > 0);
    }

    #[test]
    fn with_eighty_blocks_and_a_picture_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(80)[2..], 4);
    }
}

#[test]
fn a_jump_of_a_screen_reader_to_the_end_of_the_column_does_not_finish_the_book() {
    let tail = Tail::Pictures(16);
    let book = Book {
        paragraphs: 1,
        tail,
    };
    for view_height in [60.0, 240.0, 400.0] {
        let mut reading = book.open((0, view_height));
        reading.reach(0);
        let end = reading.model.chapter_end(1).expect("a whole chapter");
        assert_eq!(reading.reach(end), Reach::Go, "{view_height}");
        assert!(reading.model.at_last_spread(), "{view_height}");
        assert!(reading.model.percent() < 100, "{view_height}");
    }
}

#[test]
fn a_screen_reader_that_goes_into_the_last_line_finishes_the_book() {
    let tail = Tail::PicturesBeforeText(4);
    let book = Book {
        paragraphs: 1,
        tail,
    };
    let mut reading = book.open(PAGES[1]);
    reading.turn_to_last_chapter();
    let lines = reading.lines();
    let after = TEXT_LENGTH + 1;
    for line in lines.iter().filter(|line| **line < after) {
        reading.reach(*line);
    }
    assert_eq!(reading.reach(after + 4), Reach::Go);
    assert!(reading.model.at_last_spread());
    assert_eq!(reading.model.percent(), 100);
}

#[test]
fn the_book_opens_again_at_the_empty_page_of_a_jump() {
    let tail = Tail::PictureInEmptyLines(12);
    let book = Book {
        paragraphs: 1,
        tail,
    };
    let mut reading = book.open(PAGES[0]);
    let last = reading.model.page_total().expect("the pages are counted");
    let to = reading
        .model
        .page_place(last - 1)
        .expect("a page of the book");
    reading.model.go_to_spot(to);
    let stored = reading.frame().expect("a place to store");
    assert!(reading.model.percent() < 100);
    let again = reading.open_again(PAGES[0], Some(stored));
    assert_eq!(again.model.place.spread, reading.model.place.spread);
}

fn ends_with_empty_pages() -> impl Iterator<Item = (Book, View)> {
    let books = [5, 15, 40].into_iter().flat_map(|count| {
        let tail = Tail::EmptyLines(count);
        [1, 3].map(|paragraphs| Book { paragraphs, tail })
    });
    books.flat_map(|book| PAGES.map(|view| (book, view)))
}

#[test]
fn a_screen_reader_that_reads_each_line_turns_to_the_last_of_the_empty_pages() {
    for (book, view) in ends_with_empty_pages() {
        let what = format!("{book:?}, {view:?}");
        let mut reading = book.open(view);
        reading.turn_to_last_chapter();
        for line in reading.lines() {
            reading.reach(line);
        }
        assert!(reading.model.at_last_spread(), "{what}");
        assert_eq!(reading.model.percent(), 100, "{what}");
        reading.assert_stores_the_end(&what);
    }
}

#[test]
fn a_jump_of_a_screen_reader_over_a_line_to_the_empty_pages_does_not_finish_the_book() {
    for (book, view) in ends_with_empty_pages() {
        for reads_first_line in [true, false] {
            let what = format!("{book:?}, {view:?}, reads the first line: {reads_first_line}");
            let mut reading = book.open(view);
            reading.turn_to_last_chapter();
            if reads_first_line {
                reading.reach(0);
            }
            let end = reading.model.chapter_end(1).expect("a whole chapter");
            reading.reach(end);
            assert!(reading.model.percent() < 100, "{what}");
        }
    }
}

#[test]
fn a_screen_reader_that_reads_each_line_finishes_a_book_with_a_line_after_pictures() {
    for view in PAGES.into_iter().chain(SCROLL) {
        for count in [1, 8, 16] {
            let book = Book {
                paragraphs: 1,
                tail: Tail::PicturesBeforeLine(count),
            };
            let mut reading = book.open(view);
            if view.0 > 0 {
                reading.turn_to_last_chapter();
            }
            for line in reading.lines() {
                reading.reach(line);
            }
            let what = format!("{book:?}, {view:?}");
            assert!(reading.shows_text_from(TEXT_LENGTH + 1), "{what}");
            assert_eq!(reading.model.percent(), 100, "{what}");
        }
    }
}

impl Reading {
    fn jump_to(&self, view: View, offset: u32) -> Reading {
        let mut jump = self.open_again(view, None);
        assert!(!jump.model.at_last_spread());
        jump.model.go_to_spot(Spot::text(1, offset));
        jump.frame();
        jump
    }
}

fn with_a_full_last_page(check: impl Fn(&Reading, View, &[u32])) {
    for view in [PAGES[0], PAGES[1], SCROLL[1]] {
        let book = Book {
            paragraphs: 2,
            tail: Tail::Text,
        };
        let opened = book.open(view);
        let at_end = opened.jump_to(view, 3 * TEXT_LENGTH);
        let mut shown = opened.lines();
        shown.retain(|line| at_end.shows_text_from(*line));
        assert!(shown.len() > 2, "{view:?}");
        check(&opened, view, &shown);
    }
}

#[test]
fn a_line_that_a_screen_reader_reaches_again_after_a_jump_does_not_finish_the_book() {
    with_a_full_last_page(|opened, view, shown| {
        let [.., before, last] = *shown else {
            panic!("{shown:?}");
        };
        let end = 3 * TEXT_LENGTH;
        for lines in [
            [last, last, last],
            [last, last + 5, last],
            [last, before, last],
            [before, last, last],
            [last, before, end],
            [last, end, end],
        ] {
            for to in [last, end] {
                let mut reading = opened.jump_to(view, to);
                for line in lines {
                    reading.reach(line);
                    let percent = reading.model.percent();
                    assert!(percent < 100, "{view:?}, to {to}, {lines:?}");
                }
            }
        }
    });
}

#[test]
fn a_reading_of_each_line_of_the_last_page_after_a_jump_finishes_the_book() {
    with_a_full_last_page(|opened, view, shown| {
        let mut reading = opened.jump_to(view, 3 * TEXT_LENGTH);
        for line in shown {
            assert!(reading.model.percent() < 100, "{view:?}");
            reading.reach(*line);
        }
        assert_eq!(reading.model.percent(), 100, "{view:?}");
    });
}

/// `Line` and `Picture` count from the last one.
#[derive(Debug, Clone, Copy)]
enum Touch {
    Start,
    Line(usize),
    Picture(usize),
    End,
}

fn finishes_after_a_jump(book: Book, view: View, jump: Touch, touches: &[Touch]) -> bool {
    let opened = book.open(view);
    let (lines, pictures) = (opened.lines(), opened.pictures());
    let offset = |touch: Touch| match touch {
        Touch::Start => Some(0),
        Touch::Line(back) => Some(lines[lines.len() - 1 - back]),
        Touch::End => opened.model.chapter_end(1),
        Touch::Picture(_) => None,
    };
    let mut reading = opened.jump_to(view, offset(jump).expect("a line"));
    for touch in touches {
        assert!(reading.model.percent() < 100, "{book:?}, {touches:?}");
        match (*touch, offset(*touch)) {
            (Touch::Picture(back), _) => {
                reading.reach_picture(pictures[pictures.len() - 1 - back]);
            }
            (_, offset) => {
                reading.reach(offset.expect("a line"));
            }
        }
    }
    reading.model.percent() == 100
}

#[test]
fn a_skip_of_a_screen_reader_around_pictures_after_a_jump_does_not_finish_the_book() {
    use Touch::{End, Line, Picture, Start};
    let (one, four) = (Tail::Pictures(1), Tail::Pictures(4));
    let before_line = Tail::PicturesBeforeLine(4);
    let (page, column, high_column) = (PAGES[0], SCROLL[1], SCROLL[2]);
    let cases: [(Tail, u32, View, Touch, &[Touch]); 9] = [
        (four, 1, high_column, End, &[Picture(0), Picture(0)]),
        (four, 1, high_column, End, &[Picture(1), Picture(0)]),
        (four, 1, high_column, End, &[End, Picture(0), Picture(0)]),
        (four, 0, high_column, Start, &[Picture(1), Picture(0)]),
        (one, 1, column, End, &[Line(0), Picture(0)]),
        (one, 0, page, Start, &[Picture(0), Picture(0)]),
        (one, 2, page, Start, &[Line(2), Picture(0)]),
        (four, 1, page, Line(0), &[End, Picture(2), Picture(0)]),
        (before_line, 2, page, Line(2), &[Line(0), Line(0), Line(0)]),
    ];
    for (tail, paragraphs, view, jump, touches) in cases {
        let book = Book { paragraphs, tail };
        let finishes = finishes_after_a_jump(book, view, jump, touches);
        assert!(!finishes, "{book:?}, {view:?}, {jump:?}, {touches:?}");
    }
}

#[test]
fn a_reading_of_the_last_page_around_pictures_after_a_jump_finishes_the_book() {
    use Touch::{End, Line, Picture, Start};
    let (one, four) = (Tail::PicturesBeforeLine(1), Tail::PicturesBeforeLine(4));
    let cases: [(Tail, Touch, &[Touch]); 2] = [
        (one, Start, &[Line(0), End]),
        (four, Line(0), &[Line(0), Picture(2), End]),
    ];
    for (tail, jump, touches) in cases {
        let book = Book {
            paragraphs: 0,
            tail,
        };
        let finishes = finishes_after_a_jump(book, PAGES[0], jump, touches);
        assert!(finishes, "{book:?}, {jump:?}, {touches:?}");
    }
}

/// The view shows all of the book, and the book opened at the start of its first chapter.
fn before_a_short_last_chapter() -> Reading {
    let view = (0, 600.0);
    let book = Book {
        paragraphs: 1,
        tail: Tail::Text,
    };
    let opened = book.open(view);
    let start = opened.model.position_of(Spot::text(0, 1));
    let reading = opened.open_again(view, start);
    assert!(reading.model.at_last_spread());
    assert!(reading.model.percent() < 100);
    reading
}

#[test]
fn the_place_goes_with_a_screen_reader_into_a_short_last_chapter() {
    let mut reading = before_a_short_last_chapter();
    for line in reading.lines() {
        reading.reach_in(0, line.min(TEXT_LENGTH));
    }
    let lines = reading.lines();
    let (last, before) = lines.split_last().expect("lines");
    for line in before {
        assert_eq!(reading.reach(*line), Reach::Shown);
        assert_eq!(reading.place(), (1, *line));
    }
    reading.reach(before[0]);
    let furthest = (1, before[before.len() - 1]);
    assert_eq!(reading.place(), furthest, "a reading back");
    for line in lines.iter().filter(|line| *line > &before[0]) {
        reading.reach(*line);
    }
    assert!(last > &before[0]);
    assert_eq!(reading.model.percent(), 100);
    reading.assert_stores_the_end("the last line");
}

#[test]
fn a_step_of_a_screen_reader_over_a_line_of_a_short_last_chapter_does_not_finish_the_book() {
    let lines = before_a_short_last_chapter().lines();
    let last = lines[lines.len() - 1];
    for first in [None, Some((0, 0)), Some((1, 0))] {
        let mut reading = before_a_short_last_chapter();
        if let Some((chapter, line)) = first {
            reading.reach_in(chapter, line);
        }
        reading.reach(last);
        assert_eq!(reading.place(), (1, last), "{first:?}");
        assert!(reading.model.percent() < 100, "{first:?}");
    }
}

#[test]
fn a_reading_at_a_match_of_find_keeps_the_place_of_the_reader() {
    let view = (0, 100.0);
    let book = Book {
        paragraphs: 3,
        tail: Tail::Text,
    };
    let opened = book.open(view);
    let start = opened.model.position_of(Spot::text(0, 1));
    let mut reading = opened.open_again(view, start);
    let lines = reading.lines();
    let last_lines = &lines[lines.len() - 3..];
    let to = Spot::text(1, last_lines[0]);
    reading.model.keep_place_for(KeptFor::Look, to);
    reading.model.go_to_spot(to);
    reading.frame();
    assert!(reading.model.at_last_spread());
    for line in last_lines {
        assert_eq!(reading.reach(*line), Reach::Shown);
    }
    assert_eq!(reading.model.close_request().position, None);
    reading.model.go_back();
    reading.frame();
    assert_eq!(reading.place(), (0, 1));
    assert!(reading.model.percent() < 100);
}

#[test]
fn a_jump_of_a_screen_reader_to_the_text_after_pictures_shows_it_and_does_not_finish_the_book() {
    for count in 1..=4 {
        let book = Book {
            paragraphs: 0,
            tail: Tail::PicturesBeforeText(count),
        };
        for view in PAGES {
            let mut reading = book.open(view);
            reading.turn_to_last_chapter();
            reading.reach(0);
            assert!(reading.shows_text_from(0), "{book:?}, {view:?}");
            assert!(reading.model.percent() < 100, "{book:?}, {view:?}");
        }
    }
}

#[test]
fn a_screen_reader_that_reads_each_picture_of_a_short_last_chapter_finishes_the_book() {
    let book = Book {
        paragraphs: 1,
        tail: Tail::Pictures(2),
    };
    let view = (0, 900.0);
    let opened = book.open(view);
    let start = opened.model.position_of(Spot::text(0, 1));
    for reads_first in [true, false] {
        let mut reading = opened.open_again(view, start.clone());
        for line in reading.lines() {
            if line < TEXT_LENGTH {
                reading.reach(line);
            }
        }
        let first = usize::from(!reads_first);
        for picture in reading.pictures().split_off(first) {
            assert!(reading.model.percent() < 100);
            assert_eq!(reading.reach_picture(picture), Reach::Shown);
        }
        assert_eq!(reading.model.percent() == 100, reads_first);
    }
}
