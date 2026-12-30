use std::sync::Arc;

use ryn_api::{BookId, ImageBlock, LibraryId, ReaderBook, RenderBlock, RenderChapter};

use super::jump_before_a_frame_tests::{Stored, place};
use super::jump_to_the_end_tests::{key, turn};
use super::*;
use crate::reader::geometry::{self, Geometry};
use crate::reader::layout::Need;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use crate::reader::model::LayoutKey;

const TEXT: &str = "Before the plates.";
const TEXT_END: u32 = 18;
const PLATES: u32 = 6;

/// The offset of the first plate, and the end of the chapter.
const AFTER_TEXT: (u32, u32) = (TEXT_END + 1, TEXT_END + 1 + PLATES);
const WITHOUT_TEXT: (u32, u32) = (0, PLATES);

struct Plates {
    model: ReaderModel,
    geometry: Geometry,
    library: Stored,
}

fn chapter((first, end): (u32, u32)) -> RenderChapter {
    let text = (first > 0).then(|| RenderBlock::Text(paragraph(TEXT, 0)));
    let plates = (first..end).map(|offset| {
        RenderBlock::Image(ImageBlock {
            path: format!("plate-{offset}.jpg").into(),
            width: Some(400),
            height: Some(300),
            offset,
            ..ImageBlock::default()
        })
    });
    RenderChapter {
        path: "c0.xhtml".into(),
        blocks: text.into_iter().chain(plates).collect(),
        length: first.saturating_sub(1),
        ..RenderChapter::default()
    }
}

impl Plates {
    fn open(places: (u32, u32), view: ReadingView, stored: Stored) -> Plates {
        let settings = ReaderSettings {
            view,
            ..ReaderSettings::default()
        };
        let book = ReaderBook {
            opened_from_device: None,
            book: BookId(7),
            title: "A book of plates".into(),
            chapters: vec!["c0.xhtml".into()],
            chapter_lengths: vec![places.1],
            toc: vec![],
            position: stored
                .clone()
                .map(|(chapter, offset)| ReadingPosition { chapter, offset }),
            language: None,
            bookmarks: vec![],
        };
        let source = Source::Library(LibraryId("a".into()));
        let geometry = Geometry {
            view_height: 300.0,
            ..geometry::geometry(700.0, 600.0, &settings, true)
        };
        let mut plates = Plates {
            model: ReaderModel::new(source, book, settings),
            geometry,
            library: stored,
        };
        let chapter = Arc::new(chapter(places));
        plates.model.pages.chapters.insert(0, chapter);
        plates.lay_out(300.0);
        plates
    }

    fn lay_out(&mut self, height: f32) {
        self.model.use_layout_key(LayoutKey {
            width: 400.0,
            height,
            scroll: self.geometry.scroll,
            ..key(10.0)
        });
        self.model.lay_out(0, Need::All, None, &FakeMeasure);
        self.frame();
    }

    fn frame(&mut self) {
        let model = &mut self.model;
        model.pages.geometry = Some(self.geometry);
        if self.geometry.scroll {
            model.update_column(self.geometry, &FakeMeasure);
        } else {
            model.update_spread_layouts(self.geometry, &FakeMeasure);
        }
        model.settle_back();
        if model.settle(self.geometry.scroll)
            && let Some(save) = model.save_position_request()
        {
            model.position_stored(&save.position);
            self.library = place(Some(save.position));
        }
    }

    fn turn(&mut self) {
        if self.geometry.scroll {
            self.model.scroll_by(200.0);
        } else {
            turn(&mut self.model, Direction::Forward);
        }
        self.frame();
    }

    fn shown_plate(&self) -> Option<u32> {
        self.model.current_offset()
    }
}

#[test]
fn a_book_opens_again_at_the_plate_where_it_closed() {
    for view in [ReadingView::Pages, ReadingView::Scroll] {
        for places in [WITHOUT_TEXT, AFTER_TEXT] {
            let mut reading = Plates::open(places, view, None);
            for _ in 0..3 {
                reading.turn();
            }
            let shown = reading.shown_plate();
            assert!(
                shown > Some(places.0) && shown < Some(places.1 - 1),
                "precondition, {view:?}: {shown:?} is a plate in the middle of {places:?}"
            );
            let again = Plates::open(places, view, reading.library.clone());
            assert_eq!(again.shown_plate(), shown, "{view:?} {places:?}");
        }
    }
}

#[test]
fn each_page_of_a_plate_opens_again() {
    for places in [WITHOUT_TEXT, AFTER_TEXT] {
        let page = |reading: &Plates| reading.model.place.spread.page;
        let mut reading = Plates::open(places, ReadingView::Pages, None);
        reading.turn();
        while !reading.model.at_last_spread() {
            let again = Plates::open(places, ReadingView::Pages, reading.library.clone());
            assert_eq!(page(&again), page(&reading), "{places:?}");
            reading.turn();
        }
        assert_eq!(page(&reading) as u32, PLATES - 1, "{places:?}");
    }
}

#[test]
fn a_book_is_read_only_at_its_last_plate() {
    for view in [ReadingView::Pages, ReadingView::Scroll] {
        for places in [WITHOUT_TEXT, AFTER_TEXT] {
            let mut reading = Plates::open(places, view, None);
            while !reading.model.at_last_spread() {
                assert!(reading.model.percent() < 100, "{view:?} {places:?}");
                assert!(reading.library.clone().is_none_or(|(_, at)| at < places.1));
                reading.turn();
            }
            assert_eq!(reading.model.percent(), 100, "{view:?} {places:?}");
            let end = Some(("c0.xhtml".into(), places.1));
            assert_eq!(reading.library, end, "{view:?}");
        }
    }
}

#[test]
fn the_end_key_shows_the_last_plate_and_back_returns() {
    for view in [ReadingView::Pages, ReadingView::Scroll] {
        for places in [WITHOUT_TEXT, AFTER_TEXT] {
            let mut reading = Plates::open(places, view, None);
            reading.turn();
            reading.turn();
            let shown = reading.shown_plate();
            let (chapter, end) = reading.model.end_of_book(true);
            reading.model.keep_place(KeptFor::Jump, chapter, end);
            reading.model.go_to(chapter, end);
            reading.frame();
            assert!(reading.model.at_last_spread(), "{view:?} {places:?}");
            assert_eq!(reading.model.go_back(), Some(0));
            reading.frame();
            assert_eq!(reading.shown_plate(), shown, "{view:?} {places:?}");
        }
    }
}

#[test]
fn a_new_layout_keeps_the_plate_that_shows() {
    for view in [ReadingView::Pages, ReadingView::Scroll] {
        let mut reading = Plates::open(AFTER_TEXT, view, None);
        for _ in 0..3 {
            reading.turn();
        }
        let shown = reading.shown_plate();
        for height in [700.0, 300.0] {
            reading.lay_out(height);
        }
        assert_eq!(reading.shown_plate(), shown, "{view:?}");
    }
}
