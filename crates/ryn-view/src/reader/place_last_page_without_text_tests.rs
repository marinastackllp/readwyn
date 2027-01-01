use std::sync::Arc;

use ryn_api::{ImageBlock, ReaderBook, RenderBlock, RenderChapter};

use super::jump_to_the_end_tests::{book, key, source, turn};
use super::*;
use crate::reader::geometry::Geometry;
use crate::reader::layout::Need;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use crate::reader::model::LayoutKey;

const TEXT: &str =
    "The keeper went down the stairs and out into the cold grey morning to look at the sea.";
const TEXT_LENGTH: u32 = TEXT.len() as u32;

/// The pages of a spread (0: the view Scroll) and the height of the view.
type View = (usize, f32);

const VIEWS: [View; 5] = [(1, 160.0), (2, 160.0), (0, 60.0), (0, 160.0), (0, 400.0)];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tail {
    Text,
    Rules(u32),
    EmptyLines(u32),
    Picture,
}

const TAILS: [Tail; 6] = [
    Tail::Text,
    Tail::Rules(1),
    Tail::Rules(3),
    Tail::EmptyLines(1),
    Tail::EmptyLines(5),
    Tail::Picture,
];

/// The last chapter has this number of paragraphs before `tail`.
#[derive(Debug, Clone, Copy)]
struct Book {
    paragraphs: u32,
    tail: Tail,
}

fn books() -> impl Iterator<Item = Book> {
    TAILS
        .into_iter()
        .flat_map(|tail| (0..=4).map(move |paragraphs| Book { paragraphs, tail }))
}

impl Book {
    /// The offsets and the length are the ones of `ryn_reader`: only a picture has an offset of its
    /// own, and a chapter without text and pictures has the length 1.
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
            Tail::EmptyLines(count) => {
                blocks.extend((0..count).map(|_| RenderBlock::Text(paragraph("\u{a0}", text))));
            }
            Tail::Picture => {
                let offset = if text == 0 { 0 } else { text + 1 };
                blocks.push(RenderBlock::Image(ImageBlock {
                    path: "plate.jpg".into(),
                    width: Some(400),
                    height: Some(300),
                    offset,
                    ..ImageBlock::default()
                }));
                length = offset + 1;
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
            height: 60.0,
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
