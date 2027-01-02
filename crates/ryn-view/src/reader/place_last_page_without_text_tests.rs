use std::sync::Arc;

use ryn_api::{ImageBlock, Inline, ReaderBook, RenderBlock, RenderChapter};

use super::jump_to_the_end_tests::{book, key, source, turn};
use super::*;
use crate::reader::continuous::{CursorAt, PicturePlace, Reach};
use crate::reader::flow::SCROLL_PAGE_HEIGHT;
use crate::reader::geometry::Geometry;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use crate::reader::layout::{Line, Need};
use crate::reader::model::LayoutKey;
use crate::reader::spoken::{PageNode, blank_line, node_place, page_nodes};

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
    PicturesAfterEmptyLines(u32, u32),
    PicturesBeforeText(u32),
    PicturesBeforeLine(u32),
    EmptyLinesBeforeLine(u32),
    LineBeforeEmptyLines(u32),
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
            Tail::EmptyLinesBeforeLine(count) => {
                blocks.extend(empty_lines(count, text));
                blocks.push(RenderBlock::Text(paragraph(LINE, text)));
                length += LINE.len() as u32;
            }
            Tail::LineBeforeEmptyLines(count) => {
                blocks.push(RenderBlock::Text(paragraph(LINE, text)));
                length += LINE.len() as u32;
                blocks.extend(empty_lines(count, length));
            }
            Tail::PicturesAfterEmptyLines(lines, count) => {
                let offset = if text == 0 { 0 } else { text + 1 };
                blocks.extend(empty_lines(lines, text));
                blocks.extend((offset..offset + count).map(picture));
                length = offset + count;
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

    fn start_of_last_text(self) -> u32 {
        let blocks = self.last_chapter().blocks;
        let mut starts = blocks.iter().filter_map(text_start);
        starts.next_back().expect("a text")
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

impl From<u32> for CursorAt {
    fn from(offset: u32) -> CursorAt {
        CursorAt::Line(offset)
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

    fn nodes(&self) -> Vec<CursorAt> {
        let pages = &self.model.pages.layouts[&1].pages;
        let name = |page: usize, node: PageNode| match node {
            PageNode::Blank => CursorAt::Blank(blank_line(pages, page).expect("a blank page")),
            PageNode::Line(line) => CursorAt::Line(pages[page].lines[line].fragments[0].start),
            PageNode::Picture(number) => CursorAt::Picture(PicturePlace { page, number }),
        };
        let of_page = |page| {
            let nodes = page_nodes(pages, page).into_iter();
            nodes.map(move |node| name(page, node))
        };
        (0..pages.len()).flat_map(of_page).collect()
    }

    fn lines(&self) -> Vec<CursorAt> {
        let mut nodes = self.nodes();
        nodes.retain(|node| !matches!(node, CursorAt::Picture(_)));
        nodes
    }

    fn text_lines(&self) -> Vec<u32> {
        let nodes = self.nodes().into_iter();
        let start = |node| match node {
            CursorAt::Line(start) => Some(start),
            _ => None,
        };
        nodes.filter_map(start).collect()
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

    fn reach_of(&self, chapter: u32, at: CursorAt) -> Reach {
        let model = &self.model;
        let shown: Vec<_> = if self.geometry.scroll {
            let column = model.column();
            column.lines_in_view(model.column_place(), self.geometry.view_height)
        } else {
            let pages = model.shown_layout_pages().into_iter();
            pages.map(|(c, page)| (c, page.start..page.end)).collect()
        };
        model.reach_at(chapter, at, &shown)
    }

    fn reach(&mut self, at: impl Into<CursorAt>) -> Reach {
        self.reach_in(1, at.into())
    }

    fn reach_in(&mut self, chapter: u32, at: CursorAt) -> Reach {
        let reach = self.reach_of(chapter, at);
        let model = &mut self.model;
        let lines = model.lines_to(model.point_of(chapter, at).expect("a node"));
        let end = if reach == Reach::Shown {
            model.read_shown(chapter, at)
        } else {
            model.end_ahead_of(chapter, at)
        };
        match (reach, at) {
            (Reach::Next, _) => turn(model, Direction::Forward),
            (Reach::Go, CursorAt::Line(offset)) => {
                model.go_to_spot(model.spot_of_line(chapter, offset));
            }
            (Reach::Go, _) => model.show_node(chapter, at),
            (Reach::Shown, _) => {}
            (Reach::Scroll(dy), _) => {
                model.scroll_by(dy);
            }
            (Reach::Previous, _) => turn(model, Direction::Backward),
        }
        model.finish_reading(lines, end);
        self.frame();
        reach
    }

    fn pictures(&self) -> Vec<CursorAt> {
        let mut nodes = self.nodes();
        nodes.retain(|node| matches!(node, CursorAt::Picture(_)));
        nodes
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
    read_each_line
);

fn read_each_line(tail: Tail) {
    for book in books(tail) {
        let laid_out = book.open(PAGES[0]);
        for view in PAGES {
            let what = format!("{book:?}, {view:?}");
            let mut reading = laid_out.open_again(view, None);
            reading.turn_to_last_chapter();
            for line in reading.lines() {
                let reach = reading.reach(line);
                let goes_over = reach == Reach::Go && reading.model.at_last_spread();
                assert!(!goes_over, "{what}: {line:?}");
            }
            if !reading.model.at_last_spread() {
                continue;
            }
            assert_eq!(reading.model.percent(), 100, "{what}");
            reading.assert_stores_the_end(&what);
        }
    }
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
    |tail: Tail| {
        let is_long = matches!(
            tail,
            Tail::Text | Tail::EmptyLines(_) | Tail::Pictures(4) | Tail::PictureInEmptyLines(_)
        );
        let of_own_test = if is_long { 4 } else { 0 };
        jump_over_a_line(books(tail).skip(of_own_test), PAGES[1]);
    }
);

mod a_jump_of_a_screen_reader_over_a_line_of_two_pages_does_not_finish_a_book_of_few_paragraphs {
    use super::*;

    #[test]
    fn text() {
        jump_over_a_line(books(Tail::Text).take(4), PAGES[1]);
    }

    #[test]
    fn an_empty_line() {
        jump_over_a_line(books(Tail::EmptyLines(1)).take(4), PAGES[1]);
    }

    #[test]
    fn five_empty_lines() {
        jump_over_a_line(books(Tail::EmptyLines(5)).take(4), PAGES[1]);
    }

    #[test]
    fn four_pictures() {
        jump_over_a_line(books(Tail::Pictures(4)).take(4), PAGES[1]);
    }

    #[test]
    fn a_picture_in_empty_lines() {
        jump_over_a_line(books(Tail::PictureInEmptyLines(5)).take(4), PAGES[1]);
    }
}

fn text_start(block: &RenderBlock) -> Option<u32> {
    let RenderBlock::Text(text) = block else {
        return None;
    };
    match &text.inlines[0] {
        Inline::Text(run) if !run.text.trim().is_empty() => Some(run.start),
        _ => None,
    }
}

fn paragraph_starts(book: Book) -> Vec<CursorAt> {
    let blocks = book.last_chapter().blocks;
    let starts = blocks.iter().filter_map(text_start);
    starts.map(CursorAt::Line).collect()
}

fn jump_over_a_line(books: impl Iterator<Item = Book>, view: View) {
    let mut pairs = 0;
    for book in books {
        let starts = paragraph_starts(book);
        let opened = book.open(view);
        let lines = opened.lines();
        let mut reading = opened.open_again(view, None);
        reading.turn_to_last_chapter();
        for from in 0..lines.len() {
            reading.reach(lines[from]);
            if reading.model.at_last_spread() {
                break;
            }
            let ends: Vec<_> = (from + 2..lines.len())
                .filter(|to| {
                    lines[from + 1..*to]
                        .iter()
                        .any(|line| starts.contains(line))
                })
                .filter(|to| reading.reach_of(1, lines[*to]) == Reach::Go)
                .collect();
            for to in &ends {
                let what = || format!("{book:?}, {view:?}, {:?} to {:?}", lines[from], lines[*to]);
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

fn read_each_line_of_the_column(tails: &[Tail], paragraphs: u32) {
    let views = [(0, 60.0), (0, 240.0), (0, 600.0)];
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
            assert_ne!(reading.reach(end), Reach::Go, "{what}");
            assert_eq!(reading.model.percent(), 100, "{what}: the end");
        }
    }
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
        read_each_line_of_the_column(&long_endings(1)[..2], 4);
    }

    #[test]
    fn with_one_block_and_a_picture_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(1)[2..], 4);
    }

    #[test]
    fn with_five_blocks_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(5)[..2], 4);
    }

    #[test]
    fn with_five_blocks_and_a_picture_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(5)[2..], 4);
    }

    #[test]
    fn with_forty_blocks_after_a_paragraph() {
        read_each_line_of_the_column(&long_endings(40), 1);
    }

    #[test]
    fn with_forty_empty_lines_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(40)[..2], 4);
    }

    #[test]
    fn with_forty_blocks_and_a_picture_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(40)[2..], 4);
    }

    #[test]
    fn with_eighty_blocks_after_a_paragraph() {
        read_each_line_of_the_column(&long_endings(80), 1);
    }

    #[test]
    fn with_eighty_empty_lines_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(80)[..2], 4);
    }

    #[test]
    fn with_eighty_blocks_and_a_picture_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(80)[3..], 4);
    }

    #[test]
    fn with_pictures_and_text_after_four_paragraphs() {
        read_each_line_of_the_column(&long_endings(80)[2..3], 4);
    }
}

#[test]
fn a_jump_of_a_screen_reader_to_the_end_of_the_column_does_not_finish_the_book() {
    let tail = Tail::Pictures(16);
    let book = Book {
        paragraphs: 2,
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
    let is_after = |line: &CursorAt| matches!(line, CursorAt::Line(start) if *start >= after);
    for line in lines.into_iter().filter(|line| !is_after(line)) {
        reading.reach(line);
    }
    assert_eq!(reading.reach(after + 4), Reach::Next);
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

fn ends_with_empty_pages(check: impl Fn(&Reading, View, Book)) {
    for (count, paragraphs) in [(5, 1), (5, 3), (15, 1), (15, 3), (40, 1), (40, 3)] {
        let tail = Tail::EmptyLines(count);
        let book = Book { paragraphs, tail };
        let opened = book.open(PAGES[0]);
        for view in PAGES {
            check(&opened, view, book);
        }
    }
}

#[test]
fn a_screen_reader_that_reads_each_line_turns_to_the_last_of_the_empty_pages() {
    ends_with_empty_pages(|opened, view, book| {
        let what = format!("{book:?}, {view:?}");
        let mut reading = opened.open_again(view, None);
        reading.turn_to_last_chapter();
        for line in reading.lines() {
            reading.reach(line);
        }
        assert!(reading.model.at_last_spread(), "{what}");
        assert_eq!(reading.model.percent(), 100, "{what}");
        reading.assert_stores_the_end(&what);
    });
}

#[test]
fn only_a_screen_reader_that_read_the_last_paragraph_finishes_the_book_at_its_empty_pages() {
    ends_with_empty_pages(|opened, view, book| {
        for reads_first_line in [true, false] {
            let mut reading = opened.open_again(view, None);
            reading.turn_to_last_chapter();
            if reads_first_line {
                reading.reach(0);
            }
            let end = reading.model.chapter_end(1).expect("a whole chapter");
            reading.reach(end);
            let finishes = reads_first_line && book.paragraphs == 1;
            let what = format!("{book:?}, {view:?}, reads the first line: {reads_first_line}");
            assert_eq!(reading.model.percent() == 100, finishes, "{what}");
        }
    });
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
    fn jump_to(&self, view: View, to: impl Into<CursorAt>) -> Reading {
        let mut jump = self.open_again(view, None);
        assert!(!jump.model.at_last_spread());
        match to.into() {
            CursorAt::Line(offset) => jump.model.go_to_spot(Spot::text(1, offset)),
            node => jump.model.show_node(1, node),
        }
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
        let mut shown = opened.text_lines();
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
        let goes_back = [&shown[..2], shown].concat();
        for lines in [shown, &goes_back] {
            let mut reading = opened.jump_to(view, 3 * TEXT_LENGTH);
            for line in lines {
                assert!(reading.model.percent() < 100, "{view:?}, {lines:?}");
                reading.reach(*line);
            }
            assert_eq!(reading.model.percent(), 100, "{view:?}, {lines:?}");
        }
    });
}

#[test]
fn a_reading_goes_on_from_the_last_line_of_a_voice_or_a_screen_reader_but_not_after_a_jump() {
    type Read = fn(&mut Reading, u32, u32);
    let readings: [(&str, Read); 3] = [
        ("a voice", |reading, _, last| {
            reading.model.hear(1, last, Some(last + 1))
        }),
        ("a screen reader", |reading, _, last| {
            _ = reading.reach(last)
        }),
        (
            "a screen reader before the voice",
            |reading, first, last| {
                reading.reach(last);
                reading.model.hear(1, first, Some(first + 1));
            },
        ),
    ];
    with_a_full_last_page(|opened, view, shown| {
        let lines = opened.text_lines();
        let before = lines[lines.len().saturating_sub(2 * shown.len())];
        for (by, read) in readings {
            for jumps in [false, true] {
                let what = format!("{view:?}, {by}, jumps: {jumps}");
                let mut reading = opened.jump_to(view, before);
                let shown = lines.iter().filter(|line| reading.shows_text_from(**line));
                let last = *shown.max().expect("a line");
                read(&mut reading, before, last);
                if jumps {
                    reading.model.go_to_spot(Spot::text(1, before));
                    reading.frame();
                }
                let next = lines.iter().find(|line| **line > last);
                reading.reach(*next.expect("a line after it"));
                assert!(reading.model.at_last_spread(), "{what}");
                assert_eq!(reading.model.percent() == 100, !jumps, "{what}");
            }
        }
    });
}

impl Reading {
    fn go_back(&mut self) {
        if self.geometry.scroll {
            self.model.scroll_by(-self.geometry.view_height);
        } else {
            turn(&mut self.model, Direction::Backward);
        }
        self.frame();
    }
}

#[test]
fn a_line_that_a_screen_reader_read_after_a_jump_and_reads_again_does_not_finish_the_book() {
    with_a_full_last_page(|opened, view, shown| {
        for line in [shown[0], shown[shown.len() - 1]] {
            let mut reading = opened.jump_to(view, 3 * TEXT_LENGTH);
            reading.reach(line);
            reading.go_back();
            reading.reach(line);
            assert!(reading.model.at_last_spread(), "{view:?}, {line}");
            assert!(reading.model.percent() < 100, "{view:?}, {line}");
        }
    });
}

#[test]
fn a_step_back_to_the_line_where_a_voice_stopped_finishes_the_book() {
    with_a_full_last_page(|opened, view, shown| {
        let mut reading = opened.jump_to(view, 3 * TEXT_LENGTH);
        reading.model.hear(1, shown[0], Some(shown[0] + 1));
        reading.go_back();
        assert!(reading.model.percent() < 100, "{view:?}");
        let reach = reading.reach(shown[0]);
        assert_eq!(reading.model.percent(), 100, "{view:?}, {reach:?}");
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
    let node = |touch: Touch| match touch {
        Touch::Start => CursorAt::Line(0),
        Touch::Line(back) => lines[lines.len() - 1 - back],
        Touch::End => CursorAt::Line(opened.model.chapter_end(1).expect("a whole chapter")),
        Touch::Picture(back) => pictures[pictures.len() - 1 - back],
    };
    let mut reading = opened.jump_to(view, node(jump));
    for touch in touches {
        assert!(reading.model.percent() < 100, "{book:?}, {touches:?}");
        reading.reach(node(*touch));
    }
    reading.model.percent() == 100
}

#[test]
fn a_skip_of_a_screen_reader_around_pictures_after_a_jump_does_not_finish_the_book() {
    use Touch::{End, Line, Picture, Start};
    let (one, four) = (Tail::Pictures(1), Tail::Pictures(4));
    let before_line = Tail::PicturesBeforeLine(4);
    let (page, column, high_column) = (PAGES[0], SCROLL[1], SCROLL[2]);
    let cases: [(Tail, u32, View, Touch, &[Touch]); 10] = [
        (four, 1, high_column, End, &[Picture(0), Picture(0)]),
        (four, 1, high_column, End, &[Picture(1), Picture(0)]),
        (four, 1, high_column, End, &[End, Picture(0), Picture(0)]),
        (four, 0, high_column, Start, &[Picture(1), Picture(0)]),
        (one, 1, column, End, &[Line(0), Picture(0)]),
        (one, 0, page, Start, &[Picture(0), Picture(0)]),
        (one, 2, page, Start, &[Line(6), Picture(0)]),
        (four, 1, page, Line(0), &[End, Picture(2), Picture(0)]),
        (before_line, 2, page, Line(2), &[Line(0), Line(0), Line(0)]),
        (before_line, 1, page, Start, &[Line(0), Line(0)]),
    ];
    for (tail, paragraphs, view, jump, touches) in cases {
        let book = Book { paragraphs, tail };
        let finishes = finishes_after_a_jump(book, view, jump, touches);
        assert!(!finishes, "{book:?}, {view:?}, {jump:?}, {touches:?}");
    }
}

#[test]
fn a_reading_of_the_last_page_after_a_jump_to_its_picture_finishes_the_book() {
    use Touch::{Line, Picture, Start};
    let before_text = Tail::PicturesBeforeText(1);
    let after_lines = Tail::PicturesAfterEmptyLines(21, 2);
    let (low, wide) = ((0, 200.0), (2, 700.0));
    let cases: [(Tail, u32, View, Touch, &[Touch]); 3] = [
        (Tail::PicturesBeforeLine(1), 0, PAGES[0], Start, &[Line(0)]),
        (before_text, 1, low, Line(4), &[Line(4), Line(0)]),
        (after_lines, 0, wide, Picture(1), &[Picture(1), Picture(0)]),
    ];
    for (tail, paragraphs, view, jump, touches) in cases {
        let book = Book { paragraphs, tail };
        let finishes = finishes_after_a_jump(book, view, jump, touches);
        assert!(finishes, "{book:?}, {view:?}");
    }
}

#[test]
fn a_screen_reader_that_reads_the_line_of_a_page_of_pictures_finishes_the_book() {
    let book = Book {
        paragraphs: 0,
        tail: Tail::Pictures(4),
    };
    for view in SCROLL {
        let mut reading = book.open(view);
        assert!(reading.model.percent() < 100, "{view:?}");
        for line in reading.lines() {
            reading.reach(line);
        }
        assert_eq!(reading.model.percent(), 100, "{view:?}");
    }
}

#[test]
fn only_the_last_empty_page_of_the_column_finishes_the_book() {
    let book = Book {
        paragraphs: 0,
        tail: Tail::EmptyLines(40),
    };
    for view in SCROLL {
        let mut reading = book.open(view);
        let lines = reading.lines();
        let (last, before) = lines.split_last().expect("lines");
        assert!(!before.is_empty(), "{view:?}");
        for line in before {
            reading.reach(*line);
            assert!(reading.model.percent() < 100, "{view:?}, {line:?}");
        }
        reading.reach(*last);
        assert_eq!(reading.model.percent(), 100, "{view:?}");
    }
}

/// The node that was read before the step to the last node.
#[derive(Debug, Clone, Copy)]
enum ReadFirst {
    Nothing,
    TheParagraphBefore,
    TheLastParagraph,
}

/// A paragraph of the last chapter has five lines.
fn step_to_the_last_node(book: Book, view: View, before: ReadFirst) -> bool {
    let opened = book.open(view);
    let mut reading = opened.open_again(view, None);
    let paragraph = match before {
        ReadFirst::Nothing => None,
        ReadFirst::TheParagraphBefore => Some(book.paragraphs - 2),
        ReadFirst::TheLastParagraph => Some(book.paragraphs - 1),
    };
    if let Some(paragraph) = paragraph {
        reading.reach(paragraph * TEXT_LENGTH);
    }
    assert!(
        reading.model.percent() < 100,
        "{book:?}, {view:?}, {before:?}"
    );
    reading.reach(*opened.nodes().last().expect("a node"));
    reading.model.percent() == 100
}

#[test]
fn a_step_finishes_the_book_if_it_skips_no_paragraph_and_no_picture_that_it_can_stop_on() {
    use ReadFirst::{Nothing, TheLastParagraph, TheParagraphBefore};
    use Tail::{
        EmptyLines, EmptyLinesBeforeLine, LineBeforeEmptyLines, Pictures, PicturesBeforeLine,
    };
    let cases = [
        (Nothing, 0, PicturesBeforeLine(2), true),
        (Nothing, 0, EmptyLinesBeforeLine(12), true),
        (Nothing, 0, EmptyLines(12), true),
        (Nothing, 0, Pictures(2), false),
        (Nothing, 1, PicturesBeforeLine(2), false),
        (Nothing, 1, EmptyLinesBeforeLine(12), false),
        (Nothing, 1, EmptyLines(12), false),
        (Nothing, 1, Pictures(1), false),
        (TheParagraphBefore, 2, PicturesBeforeLine(2), false),
        (TheParagraphBefore, 2, EmptyLinesBeforeLine(12), false),
        (TheParagraphBefore, 2, EmptyLines(12), false),
        (TheParagraphBefore, 2, Pictures(1), false),
        (TheLastParagraph, 2, PicturesBeforeLine(2), true),
        (TheLastParagraph, 2, EmptyLinesBeforeLine(12), true),
        (TheLastParagraph, 2, EmptyLines(12), true),
        (TheLastParagraph, 2, Pictures(1), true),
        (TheLastParagraph, 2, Pictures(2), false),
    ];
    for (before, paragraphs, tail, finishes) in cases {
        let book = Book { paragraphs, tail };
        for view in [PAGES[0], SCROLL[0]] {
            let found = step_to_the_last_node(book, view, before);
            assert_eq!(found, finishes, "{before:?}, {book:?}, {view:?}");
        }
    }
    let book = Book {
        paragraphs: 2,
        tail: LineBeforeEmptyLines(12),
    };
    assert!(!step_to_the_last_node(book, PAGES[0], TheLastParagraph));
}

/// The caret goes from the end of a paragraph to a place in the last one.
#[test]
fn a_caret_in_the_first_line_of_a_paragraph_does_not_skip_its_start() {
    use Tail::{EmptyLinesBeforeLine, LineBeforeEmptyLines, PicturesBeforeLine, Text};
    let (word, last_word) = (LINE.find(' ').expect("a space") as u32, LINE.len() as u32);
    let cases = [
        (0, PicturesBeforeLine(2), word, true),
        (0, PicturesBeforeLine(2), last_word, true),
        (1, PicturesBeforeLine(2), word, false),
        (1, PicturesBeforeLine(2), last_word, false),
        (0, EmptyLinesBeforeLine(12), last_word, true),
        (1, EmptyLinesBeforeLine(12), last_word, false),
        (0, LineBeforeEmptyLines(12), last_word, true),
        (1, LineBeforeEmptyLines(12), last_word, false),
        (0, Text, TEXT_LENGTH - 2, false),
        (0, Text, TEXT_LENGTH, false),
    ];
    for (unread, tail, to, finishes) in cases {
        let book = Book {
            paragraphs: 2,
            tail,
        };
        for view in [PAGES[0], SCROLL[0]] {
            let what = format!("{unread} unread, {tail:?}, {to}, {view:?}");
            let mut reading = book.open(view).open_again(view, None);
            reading.reach((2 - unread) * TEXT_LENGTH - 2);
            assert!(reading.model.percent() < 100, "{what}");
            reading.reach(book.start_of_last_text() + to);
            assert_eq!(reading.model.percent() == 100, finishes, "{what}");
        }
    }
}

#[test]
fn a_scroll_between_two_paragraphs_keeps_the_last_node_that_was_read() {
    let tail = Tail::EmptyLinesBeforeLine(12);
    for (read, finishes) in [(0, false), (1, true)] {
        let book = Book {
            paragraphs: 2,
            tail,
        };
        let mut reading = book.open(SCROLL[0]);
        reading.reach(read * TEXT_LENGTH);
        reading.model.scroll_by(30.0);
        reading.frame();
        reading.reach(2 * TEXT_LENGTH);
        assert_eq!(reading.model.percent() == 100, finishes, "paragraph {read}");
    }
}

#[test]
fn a_step_to_before_the_last_node_that_was_read_does_not_finish_the_book() {
    let book = Book {
        paragraphs: 1,
        tail: Tail::Pictures(4),
    };
    let mut reading = book.open(PAGES[1]);
    let pictures = reading.pictures();
    reading.reach(pictures[3]);
    turn(&mut reading.model, Direction::Backward);
    reading.frame();
    reading.reach(pictures[2]);
    assert!(reading.model.at_last_spread());
    assert!(reading.model.percent() < 100);
}

fn jump_to_the_last_node_of_the_column(paragraphs: u32, tail: Tail) {
    let view = SCROLL[1];
    let book = Book { paragraphs, tail };
    let opened = book.open(view);
    let last = *opened.nodes().last().expect("a node");
    for from in [0, 1] {
        let start = opened.model.position_of(Spot::text(from, 0));
        let mut reading = opened.open_again(view, start);
        reading.reach_in(from, CursorAt::Line(0));
        assert!(!reading.model.at_last_spread(), "from chapter {from}");
        reading.reach(last);
        assert!(reading.model.percent() < 100, "from chapter {from}");
    }
}

mod a_jump_of_a_screen_reader_over_unread_nodes_of_the_column_does_not_finish_the_book {
    use super::*;

    #[test]
    fn to_the_last_line() {
        jump_to_the_last_node_of_the_column(2, Tail::Text);
    }

    #[test]
    fn to_the_last_blank_page() {
        jump_to_the_last_node_of_the_column(2, Tail::EmptyLines(40));
    }

    #[test]
    fn to_the_last_picture() {
        jump_to_the_last_node_of_the_column(2, Tail::Pictures(1));
    }

    #[test]
    fn to_the_last_picture_from_the_last_line() {
        let book = Book {
            paragraphs: 1,
            tail: Tail::Pictures(4),
        };
        let mut reading = book.open(SCROLL[1]);
        for line in reading.text_lines() {
            reading.reach(line);
        }
        assert!(!reading.model.at_last_spread());
        reading.reach(*reading.pictures().last().expect("a picture"));
        assert!(reading.model.percent() < 100);
    }
}

#[test]
fn the_last_text_of_the_column_finishes_the_book_before_a_blank_page() {
    let book = Book {
        paragraphs: 7,
        tail: Tail::EmptyLines(4),
    };
    let mut reading = book.open(SCROLL[1]);
    let nodes = reading.nodes();
    assert!(
        matches!(nodes.last(), Some(CursorAt::Blank(_))),
        "{nodes:?}"
    );
    for line in reading.text_lines() {
        assert!(reading.model.percent() < 100);
        reading.reach(line);
    }
    assert_eq!(reading.model.percent(), 100);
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
    for line in reading.text_lines() {
        reading.reach_in(0, line.min(TEXT_LENGTH).into());
    }
    let lines = reading.text_lines();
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
    let lines = before_a_short_last_chapter().text_lines();
    let last = lines[lines.len() - 1];
    for first in [None, Some((0, 0)), Some((1, 0))] {
        let mut reading = before_a_short_last_chapter();
        if let Some((chapter, line)) = first {
            reading.reach_in(chapter, CursorAt::Line(line));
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
    let lines = reading.text_lines();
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
fn a_reading_that_begins_at_the_text_after_pictures_shows_it_and_can_finish_the_book() {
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
            let is_last = reading.model.at_last_spread();
            assert_eq!(
                reading.model.percent() == 100,
                is_last,
                "{book:?}, {view:?}"
            );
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
        for line in reading.text_lines() {
            if line < TEXT_LENGTH {
                reading.reach(line);
            }
        }
        let first = usize::from(!reads_first);
        for picture in reading.pictures().split_off(first) {
            assert!(reading.model.percent() < 100);
            assert_eq!(reading.reach(picture), Reach::Shown);
        }
        assert_eq!(reading.model.percent() == 100, reads_first);
    }
}

#[derive(Debug, Clone, Copy)]
enum Start {
    Open,
    Contents,
    PageBeforeTheLast,
    EndThenBack,
}

fn reads_from(opened: &Reading, view: View, start: Start) -> u64 {
    let (_, end) = opened.model.end_of_book(true);
    let first = opened.model.position_of(Spot::text(1, 0));
    let mut nodes = opened.nodes();
    let mut reading = match start {
        Start::Contents => opened.jump_to(view, 0),
        Start::EndThenBack => opened.jump_to(view, end),
        Start::Open | Start::PageBeforeTheLast => opened.open_again(view, first),
    };
    if let Start::EndThenBack = start {
        nodes = nodes.into_iter().rev().take(2).collect();
    } else if let (Start::PageBeforeTheLast, 1..) = (start, view.0) {
        let pages = &opened.model.pages.layouts[&1].pages;
        let last = reading.model.pages.spread_start(pages.len() - 1);
        while reading.model.place.spread.page + view.0 < last {
            turn(&mut reading.model, Direction::Forward);
            reading.frame();
        }
        let shown = reading.model.place.spread.page;
        nodes.retain(|node| {
            let point = opened.model.point_of(1, *node).expect("a node");
            node_place(pages, point).is_some_and(|(page, _)| page >= shown)
        });
    }
    assert!(reading.model.percent() < 100, "{view:?}, {start:?}");
    for node in nodes {
        reading.reach(node);
    }
    reading.model.percent()
}

fn table_of(paragraphs: u32, tail: Tail, views: [View; 2]) {
    let finishes = [
        (Start::Open, true),
        (Start::Contents, true),
        (Start::PageBeforeTheLast, true),
        (Start::EndThenBack, false),
    ];
    let book = Book { paragraphs, tail };
    let opened = book.open(views[0]);
    for view in views {
        for (start, finishes) in finishes {
            let percent = reads_from(&opened, view, start);
            let what = format!("{book:?}, {view:?}, {start:?}: {percent} %");
            assert_eq!(percent == 100, finishes, "{what}");
        }
    }
}

macro_rules! for_each_last_chapter {
    ($($name:ident: $paragraphs:expr, $tail:expr;)*) => {
        $(mod $name {
            use super::*;

            #[test]
            fn in_pages() {
                table_of($paragraphs, $tail, PAGES);
            }

            #[test]
            fn in_scroll() {
                table_of($paragraphs, $tail, [SCROLL[0], SCROLL[1]]);
            }
        })*
    };
}

/// A page has four lines.
mod only_a_reading_of_the_whole_last_page_finishes_a_book_that_ends_with {
    use super::Tail::{EmptyLines, Pictures, PicturesAfterEmptyLines};
    use super::*;

    for_each_last_chapter! {
        a_picture: 0, Pictures(1);
        two_pictures: 0, Pictures(2);
        text_and_two_pictures: 1, Pictures(2);
        an_empty_line_and_a_picture: 0, PicturesAfterEmptyLines(1, 1);
        pages_of_empty_lines_and_a_picture: 0, PicturesAfterEmptyLines(13, 1);
        pages_of_empty_lines_and_two_pictures: 0, PicturesAfterEmptyLines(13, 2);
        text_and_pages_of_empty_lines_and_a_picture: 1, PicturesAfterEmptyLines(13, 1);
        pages_of_empty_lines: 0, EmptyLines(40);
    }
}
