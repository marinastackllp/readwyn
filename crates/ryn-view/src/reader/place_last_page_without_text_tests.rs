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

const VIEWS: [View; 5] = [(1, 160.0), (2, 160.0), (0, 60.0), (0, 160.0), (0, 400.0)];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tail {
    Text,
    Rules(u32),
    EmptyLines(u32),
    Pictures(u32),
    PictureInEmptyLines(u32),
    PicturesBeforeText(u32),
}

const TAILS: [Tail; 8] = [
    Tail::Text,
    Tail::Rules(1),
    Tail::Rules(3),
    Tail::EmptyLines(1),
    Tail::EmptyLines(5),
    Tail::Pictures(1),
    Tail::Pictures(4),
    Tail::PictureInEmptyLines(5),
];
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

fn books() -> impl Iterator<Item = Book> {
    TAILS
        .into_iter()
        .flat_map(|tail| (0..=4).map(move |paragraphs| Book { paragraphs, tail }))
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

    fn open(self, (pages, view_height): View, position: Option<ReadingPosition>) -> Reading {
        let scroll = pages == 0;
        let view = if scroll {
            ReadingView::Scroll
        } else {
            ReadingView::Pages
        };
        let settings = ReaderSettings {
            view,
            ..ReaderSettings::default()
        };
        let first = RenderChapter {
            path: "c0.xhtml".into(),
            blocks: vec![RenderBlock::Text(paragraph(TEXT, 0))],
            length: TEXT_LENGTH,
            ..RenderChapter::default()
        };
        let chapters = [first, self.last_chapter()];
        let book = ReaderBook {
            chapter_lengths: chapters.iter().map(|c| c.length).collect(),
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
        for chapter in chapters {
            let index = chapter.index;
            model.pages.chapters.insert(index, Arc::new(chapter));
            model.lay_out(index, Need::All, None, &FakeMeasure);
        }
        let mut reading = Reading { model, geometry };
        reading.frame();
        reading
    }
}

struct Reading {
    model: ReaderModel,
    geometry: Geometry,
}

impl Reading {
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

    fn reach(&mut self, offset: u32) -> Reach {
        let model = &mut self.model;
        let shown: Vec<_> = if self.geometry.scroll {
            let column = model.column();
            column.lines_in_view(model.column_place(), self.geometry.view_height)
        } else {
            let pages = model.shown_layout_pages().into_iter();
            pages.map(|(c, page)| (c, page.start..page.end)).collect()
        };
        let end = model.end_ahead_of(1, offset);
        let reach = model.reach(1, offset, &shown);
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

#[test]
fn go_to_the_last_page_does_not_finish_a_book_that_ends_with_any_block() {
    let mut jumps = 0;
    for book in books() {
        for view in VIEWS {
            let opened = book.open(view, None);
            if opened.model.percent() == 100 {
                continue;
            }
            let last = opened.model.page_total().expect("the pages are counted");
            for page in last.saturating_sub(2).max(1)..=last {
                for why in [None, Some(KeptFor::Jump)] {
                    let what = format!("{book:?}, {view:?}, page {page} of {last}, {why:?}");
                    let mut reading = book.open(view, None);
                    let to = reading.model.page_place(page).expect("a page of the book");
                    if let Some(why) = why {
                        reading.model.keep_place_for(why, to);
                    }
                    reading.model.go_to_spot(to);
                    let stored = reading.frame();
                    assert!(reading.model.percent() < 100, "{what}: the footer");
                    if let Some(stored) = stored {
                        assert!(!reading.is_finished(&stored), "{what}: {stored:?}");
                        let mut again = book.open(view, Some(stored.clone()));
                        assert!(again.model.percent() < 100, "{what}: opens again");
                        assert_eq!(again.frame(), None, "{what}: opens again");
                    }
                    jumps += 1;
                }
            }
        }
    }
    assert!(jumps > 500, "{jumps} jumps");
}

#[test]
fn a_turn_finishes_a_book_that_ends_without_text_only_at_its_last_page() {
    for book in books() {
        for view in [VIEWS[0], VIEWS[1]] {
            let mut reading = book.open(view, None);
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

#[test]
fn a_screen_reader_that_reads_each_line_finishes_the_book_at_its_last_page() {
    let mut went_over = 0;
    for book in books() {
        for view in [VIEWS[0], VIEWS[1]] {
            let what = format!("{book:?}, {view:?}");
            let mut reading = book.open(view, None);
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
    assert!(went_over > 0);
}

#[test]
fn a_jump_of_a_screen_reader_over_a_line_does_not_finish_the_book() {
    let mut jumps = 0;
    for book in books() {
        for view in [VIEWS[0], VIEWS[1]] {
            let lines = book.open(view, None).lines();
            for (from, to) in
                (0..lines.len()).flat_map(|from| (from + 2..lines.len()).map(move |to| (from, to)))
            {
                let skips = lines[from + 1..to]
                    .iter()
                    .any(|line| (lines[from] + 1..lines[to]).contains(line));
                let mut reading = book.open(view, None);
                reading.turn_to_last_chapter();
                for line in &lines[..=from] {
                    reading.reach(*line);
                }
                if !skips || reading.model.at_last_spread() || reading.reach(lines[to]) != Reach::Go
                {
                    continue;
                }
                let what = format!("{book:?}, {view:?}, {} to {}", lines[from], lines[to]);
                assert!(reading.model.percent() < 100, "{what}");
                jumps += 1;
            }
        }
    }
    assert!(jumps > 100, "{jumps} jumps");
}

#[test]
fn a_screen_reader_that_reads_each_line_of_the_column_finishes_the_book() {
    let mut went_over = 0;
    for count in [1, 5, 40, 80] {
        for tail in [
            Tail::EmptyLines(count),
            Tail::Pictures(count.min(16)),
            Tail::PicturesBeforeText(count.min(16)),
            Tail::PictureInEmptyLines(count),
        ] {
            for paragraphs in [1, 4] {
                for view in [(0, 60.0), (0, 240.0), (0, 600.0)] {
                    let book = Book { paragraphs, tail };
                    let what = format!("{book:?}, {view:?}");
                    let mut reading = book.open(view, None);
                    for line in reading.lines() {
                        reading.reach(line);
                    }
                    let end = reading.model.chapter_end(1).expect("a whole chapter");
                    went_over += u32::from(reading.reach(end) == Reach::Go);
                    if !reading.model.at_last_spread() {
                        continue;
                    }
                    assert_eq!(reading.model.percent(), 100, "{what}");
                }
            }
        }
    }
    assert!(went_over > 0);
}

#[test]
fn a_jump_of_a_screen_reader_to_the_end_of_the_column_does_not_finish_the_book() {
    let tail = Tail::Pictures(16);
    let book = Book {
        paragraphs: 1,
        tail,
    };
    for view_height in [60.0, 240.0, 400.0] {
        let mut reading = book.open((0, view_height), None);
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
    let mut reading = book.open(VIEWS[1], None);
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
    let mut reading = book.open(VIEWS[0], None);
    let last = reading.model.page_total().expect("the pages are counted");
    let to = reading
        .model
        .page_place(last - 1)
        .expect("a page of the book");
    reading.model.go_to_spot(to);
    let stored = reading.frame().expect("a place to store");
    assert!(reading.model.percent() < 100);
    let again = book.open(VIEWS[0], Some(stored));
    assert_eq!(again.model.place.spread, reading.model.place.spread);
}
