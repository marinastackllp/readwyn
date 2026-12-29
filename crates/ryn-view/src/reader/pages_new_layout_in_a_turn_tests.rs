use super::*;
use crate::reader::layout::Spacing;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use crate::reader::turn::Direction;
use ryn_api::{ReaderBook, ReaderSettings, ReadingPosition, RenderBlock};

const PARAGRAPHS: u32 = 120;
const LENGTH: u32 = PARAGRAPHS * 20;

pub(super) fn key(height: f32) -> LayoutKey {
    LayoutKey {
        width: 100.0,
        height,
        family: "Literata",
        font_size: 10.0,
        line_spacing: 1.5,
        spacing: Spacing::NONE,
        fonts: 0,
        scroll: false,
    }
}

pub(super) fn geometry(pages: usize) -> Geometry {
    Geometry {
        pages,
        left: 0.0,
        page_width: 228.0,
        page_height: 160.0,
        margin_x: 64.0,
        margin_top: 50.0,
        margin_bottom: 50.0,
        head_top: 10.0,
        number_top: 140.0,
        turn_buttons: false,
        scroll: false,
        view_height: 160.0,
    }
}

pub(super) fn frame(model: &mut ReaderModel, height: f32, pages: usize) {
    let geometry = geometry(pages);
    model.pages.geometry = Some(geometry);
    model.use_layout_key(key(height));
    model.update_spread_layouts(geometry, &FakeMeasure);
}

fn opened(book: u64) -> ReaderModel {
    opened_with(book, PARAGRAPHS)
}

pub(super) fn opened_with(book: u64, paragraphs: u32) -> ReaderModel {
    let length = paragraphs * 20;
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("turn-in-a-new-layout".into())),
        ReaderBook {
            opened_from_device: None,
            book: BookId(book),
            title: "One long chapter".into(),
            chapters: vec!["c0.xhtml".into()],
            chapter_lengths: vec![length],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
        },
        ReaderSettings::default(),
    );
    let chapter = RenderChapter {
        path: "c0.xhtml".into(),
        blocks: (0..paragraphs)
            .map(|i| RenderBlock::Text(paragraph("word word word word", i * 20)))
            .collect(),
        length,
        ..Default::default()
    };
    model.pages.chapters.insert(0, Arc::new(chapter));
    model
}

fn turn(model: &mut ReaderModel, direction: Direction) -> u32 {
    let to = model
        .turn_destination(direction, Some(&FakeMeasure))
        .expect("a spread to turn to");
    assert!(!model.begin_turn(to, direction, Instant::now()));
    model.pages.layouts[&0].pages[to.page].start
}

fn shown(model: &ReaderModel) -> std::ops::Range<u32> {
    let pages = &model.pages.layouts[&0].pages;
    let first = model.place.spread.page;
    let last = (first + model.pages.pages_per_spread()).min(pages.len()) - 1;
    pages[first].start..pages[last].end
}

fn stored(model: &mut ReaderModel) -> ReadingPosition {
    model.settle(false);
    model
        .save_position_request()
        .expect("the turn moved the place")
        .position
}

#[test]
fn a_turn_that_a_larger_window_meets_ends_at_the_text_of_its_target() {
    for (book, direction) in [(1, Direction::Forward), (2, Direction::Backward)] {
        let mut model = opened(book);
        frame(&mut model, 60.0, 1);
        model.go_to(0, LENGTH / 2);
        frame(&mut model, 60.0, 1);
        let target = turn(&mut model, direction);
        frame(&mut model, 200.0, 1);
        model.finish_turn();
        frame(&mut model, 200.0, 1);
        assert!(
            shown(&model).contains(&target),
            "{direction:?}: {:?} without {target}",
            shown(&model)
        );
        let stored = stored(&mut model).offset;
        assert!(
            shown(&model).contains(&stored) && stored <= target,
            "{direction:?}: {stored}"
        );
        assert!(model.percent() < 60, "{}", model.percent());
    }
}

#[test]
fn a_turn_near_the_end_does_not_read_the_book_if_the_new_window_has_two_pages() {
    let mut model = opened(3);
    frame(&mut model, 60.0, 1);
    model.lay_out(0, Need::All, None, &FakeMeasure);
    model.place.spread.page = model.pages.layouts[&0].pages.len() - 3;
    let target = turn(&mut model, Direction::Forward);
    frame(&mut model, 59.0, 2);
    frame(&mut model, 30.0, 2);
    assert!(shown(&model).contains(&target));
    assert!(!model.at_last_spread());
    assert!(model.percent() < 100, "no turn reached the end");
}
