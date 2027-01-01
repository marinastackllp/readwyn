use std::sync::Arc;

use ryn_api::{ImageBlock, ReaderBook, RenderBlock, RenderChapter};

use super::jump_to_the_end_tests::{book, key, source, turn};
use super::*;
use crate::reader::continuous::Reach;
use crate::reader::flow::{SCROLL_PAGE_HEIGHT, is_blank};
use crate::reader::geometry::Geometry;
use crate::reader::held::ReadPoint;
use crate::reader::layout::Need;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use crate::reader::model::LayoutKey;

const TEXT: &str =
    "The keeper went down the stairs and out into the cold grey morning to look at the sea.";
const TEXT_LENGTH: u32 = TEXT.len() as u32;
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
            Tail::PicturesBeforeText(count) => {
                let offset = if text == 0 { 0 } else { text + 1 };
                blocks.extend((0..count).map(|_| picture(offset)));
                blocks.push(RenderBlock::Text(paragraph(TEXT, offset)));
                length = offset + TEXT_LENGTH;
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

    fn reach_of(&self, offset: u32) -> Reach {
        let model = &self.model;
        let shown: Vec<_> = if self.geometry.scroll {
            let column = model.column();
            column.lines_in_view(model.column_place(), self.geometry.view_height)
        } else {
            let pages = model.shown_layout_pages().into_iter();
            pages.map(|(c, page)| (c, page.start..page.end)).collect()
        };
        model.reach(1, offset, &shown)
    }

    fn reach(&mut self, offset: u32) -> Reach {
        let reach = self.reach_of(offset);
        let model = &mut self.model;
        let end = model.end_ahead_of(1, offset);
        match reach {
            Reach::Next => turn(model, Direction::Forward),
            Reach::Go => model.go_to(1, offset),
            Reach::Shown => {}
            Reach::Scroll(dy) => {
                model.scroll_by(dy);
            }
            Reach::Previous => panic!("{reach:?} to {offset}"),
        }
        let end = end.filter(|_| reach != Reach::Shown);
        model.finish_reading(ReadPoint::text(1, offset), end);
        self.frame();
        reach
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
        let can_go_over = matches!(tail, Tail::PictureInEmptyLines(_));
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
            let (chapter, end) = reading.model.end_of_book(true);
            let stored = reading.model.close_request().position;
            let end = reading.model.position_of(Spot::text(chapter, end));
            assert!(stored.is_some(), "{what}");
            assert_eq!(stored, end, "{what}");
        }
    }
    went_over
}

for_each_ending!(
    a_jump_of_a_screen_reader_over_a_line_does_not_finish_the_book,
    |tail: Tail| jump_over_a_line(tail, PAGES[0])
);
for_each_ending!(
    a_jump_of_a_screen_reader_over_a_line_of_two_pages_does_not_finish_the_book,
    |tail: Tail| jump_over_a_line(tail, PAGES[1])
);

fn jump_over_a_line(tail: Tail, view: View) {
    let mut pairs = 0;
    for book in books(tail) {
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
                .filter(|to| reading.reach_of(lines[*to]) == Reach::Go)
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
            let end = reading.model.chapter_end(1).expect("a whole chapter");
            went_over += u32::from(reading.reach(end) == Reach::Go);
            if reading.model.at_last_spread() {
                assert_eq!(reading.model.percent(), 100, "{book:?}, {view:?}");
            }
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
