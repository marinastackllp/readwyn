use std::time::Instant;

use ryn_api::{PageTurn, ReaderSettings, ReadingView, RenderBlock, RenderChapter};

use super::super::layout::tests::paragraph;
use super::tests::{FakeMeasure, model, scroll};
use super::*;
use crate::reader::layout::Spacing;
use crate::reader::model::LayoutKey;
use crate::reader::turn::Direction;

const HEIGHT: f32 = 60.0;
const LINES: u32 = 30;

fn chapter(index: u32) -> RenderChapter {
    RenderChapter {
        index,
        path: format!("c{index}.xhtml"),
        blocks: (0..LINES)
            .map(|i| RenderBlock::Text(paragraph("word word word word", i * 20)))
            .collect(),
        length: LINES * 20,
        ..RenderChapter::default()
    }
}

fn lay_out_with(model: &mut ReaderModel, scroll: bool) {
    model.use_layout_key(LayoutKey {
        width: 100.0,
        height: HEIGHT,
        family: "Literata",
        font_size: 10.0,
        line_spacing: 1.5,
        spacing: Spacing::default(),
        fonts: 0,
        scroll,
    });
}

/// The view Scroll after a turn back from chapter 1 into chapter 0, which is not loaded.
fn turned_back_into_a_chapter_that_loads() -> ReaderModel {
    let mut model = model(2, ReadingView::Pages);
    let pages = Geometry {
        scroll: false,
        ..scroll(HEIGHT)
    };
    model.pages.geometry = Some(pages);
    lay_out_with(&mut model, false);
    model.keep_chapter(1, 1, chapter(1));
    model.go_to(1, 0);
    model.update_spread_layouts(pages, &FakeMeasure);
    let to = model
        .turn_destination(Direction::Backward, None)
        .expect("the chapter before");
    model.begin_turn(to, Direction::Backward, Instant::now());
    assert!(model.finish_turn());
    model.update_spread_layouts(pages, &FakeMeasure);
    model.use_settings(ReaderSettings {
        view: ReadingView::Scroll,
        page_turn: PageTurn::None,
        ..ReaderSettings::default()
    });
    model.pages.geometry = Some(scroll(HEIGHT));
    lay_out_with(&mut model, true);
    model
}

/// Without the limit, a fault of this kind blocks the test run: each page number down from
/// `usize::MAX` is one step.
fn in_time<T: Send + 'static>(what: &str, work: impl FnOnce() -> T + Send + 'static) -> T {
    ryn_test_rules::cpu::within(Duration::from_secs(1), what, work)
}

#[test]
fn the_view_scroll_after_a_turn_back_into_a_chapter_that_loads_shows_its_last_page() {
    let (place, last, shown) = in_time("the view Scroll", || {
        let mut model = turned_back_into_a_chapter_that_loads();
        for _ in 0..2 {
            model.update_column(scroll(HEIGHT), &FakeMeasure);
        }
        assert_eq!(model.place.spread.chapter, 0);
        model.keep_chapter(0, 1, chapter(0));
        model.update_column(scroll(HEIGHT), &FakeMeasure);
        let place = model.column_place();
        let shown = model.column().shown(place, HEIGHT, 0.0);
        let last = model.pages.layouts[&0].pages.len() - 1;
        (place, last, shown)
    });
    assert!(last > 1, "setup: chapter 0 has {} pages", last + 1);
    let expected = Place {
        chapter: 0,
        page: last,
        y: 0.0,
    };
    assert_eq!(place, expected, "the top of the last page of the chapter");
    assert_eq!(shown.first().map(|s| (s.chapter, s.page)), Some((0, last)));
}

#[test]
fn a_scroll_and_a_drag_before_the_chapter_loads_do_not_move_the_place() {
    for dy in [-50.0, 50.0] {
        let (moved, before, after) = in_time("a scroll", move || {
            let mut model = turned_back_into_a_chapter_that_loads();
            let before = model.column_place();
            let moved = model.scroll_by(dy);
            (moved, before, model.column_place())
        });
        assert!(!moved, "a scroll by {dy}");
        assert_eq!(after, before, "a scroll by {dy}");
    }
    let at_edge = in_time("a drag", || {
        turned_back_into_a_chapter_that_loads().drag_at_chapter_edge(-1.0, HEIGHT)
    });
    assert!(at_edge, "no page above is known");
}
