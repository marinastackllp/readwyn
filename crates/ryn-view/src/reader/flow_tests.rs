use super::*;
use crate::reader::layout::tests::paragraph;
use crate::reader::layout::{FragmentFont, Spacing};
use crate::reader::model::LayoutKey;
use crate::reader::source::Source;
use ryn_api::{
    BookId, HighlightColor, LibraryId, PlacedHighlight, ReaderBook, ReaderSettings, ReadingView,
    RenderBlock, RenderChapter,
};

fn book(chapters: usize) -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: (0..chapters).map(|c| format!("c{c}.xhtml")).collect(),
        chapter_lengths: vec![100; chapters],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    }
}

fn model(chapters: usize, view: ReadingView) -> ReaderModel {
    let settings = ReaderSettings {
        view,
        ..ReaderSettings::default()
    };
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book(chapters),
        settings,
    )
}

fn layout(pages: usize, complete: bool) -> Arc<ChapterLayout> {
    let page = |p: u32| {
        Arc::new(Page {
            lines: vec![],
            images: vec![],
            rules: vec![],
            start: p * 10,
            end: (p + 1) * 10,
            height: 100.0,
        })
    };
    Arc::new(ChapterLayout {
        pages: (0..pages as u32).map(page).collect(),
        complete,
    })
}

fn chapter(index: u32) -> Arc<RenderChapter> {
    Arc::new(RenderChapter {
        index,
        path: format!("c{index}.xhtml"),
        blocks: Vec::<RenderBlock>::new(),
        highlights: vec![],
        length: 100,
        ..Default::default()
    })
}

fn scroll(view_height: f32) -> Geometry {
    Geometry {
        pages: 1,
        left: 0.0,
        page_width: 600.0,
        page_height: SCROLL_PAGE_HEIGHT,
        margin_x: 0.0,
        margin_top: 0.0,
        margin_bottom: 0.0,
        head_top: 0.0,
        number_top: 0.0,
        turn_buttons: false,
        scroll: true,
        view_height,
    }
}

struct FakeMeasure;

impl Measure for FakeMeasure {
    fn width(&self, text: &str, _: FragmentFont, size: f32) -> f32 {
        text.chars().count() as f32 * size * 0.5
    }
    fn metrics(&self, _: FragmentFont, size: f32) -> (f32, f32) {
        (size * 0.8, size * 0.2)
    }
    fn x_for_char(&self, _: &str, _: FragmentFont, size: f32, index: usize) -> f32 {
        index as f32 * size * 0.5
    }
    fn char_at_x(&self, text: &str, _: FragmentFont, size: f32, x: f32) -> usize {
        ((x / (size * 0.5)).round().max(0.0) as usize).min(text.chars().count())
    }
}

#[test]
fn the_column_moves_by_what_is_laid_out_and_drops_its_anchor() {
    let mut model = model(2, ReadingView::Scroll);
    model.pages.layouts.insert(0, layout(3, true));
    model.pages.layouts.insert(1, layout(2, true));
    assert!(!model.scroll_by(50.0));
    model.pages.geometry = Some(scroll(200.0));
    model.place.held.reach(0, 4);
    assert!(model.scroll_by(50.0));
    assert_eq!(
        model.column_place(),
        Place {
            chapter: 0,
            page: 0,
            y: 50.0
        }
    );
    assert_eq!(model.place.held.anchor(), None);
    assert!(model.scroll_by(100.0));
    assert_eq!(
        model.column_place(),
        Place {
            chapter: 0,
            page: 1,
            y: 10.0
        }
    );
    model.set_column_place(Place {
        chapter: 0,
        page: 0,
        y: 0.0,
    });
    assert!(!model.scroll_by(-100.0));
    model.place.held.wait_for(Some(3));
    assert!(!model.scroll_by(50.0));
    assert_eq!(model.place.scroll_y, 0.0);
}

#[test]
fn a_move_without_a_press_leaves_the_selection_and_the_pressed_chapter() {
    let mut model = model(2, ReadingView::Scroll);
    model.marks.selection = Some(1..4);
    model.place.pressed_chapter = Some(1);
    model.leave_place();
    assert_eq!(model.marks.selection, None);
    assert_eq!(model.place.pressed_chapter, None);
}

#[test]
fn the_near_chapter_is_the_loaded_chapter_that_is_not_laid_out_in_full() {
    let mut model = model(3, ReadingView::Pages);
    model.pages.chapters.insert(0, chapter(0));
    assert_eq!(model.near_chapter(), None);
    let mut model = self::model(3, ReadingView::Scroll);
    model.pages.chapters.insert(0, chapter(0));
    model.pages.chapters.insert(1, chapter(1));
    model.pages.layouts.insert(0, layout(1, true));
    assert_eq!(model.near_chapter(), Some(1));
    assert!(model.near_chapter_missing());
    model.pages.layouts.insert(1, layout(1, true));
    assert_eq!(model.near_chapter(), None);
    assert!(!model.near_chapter_missing());
}

#[test]
fn in_the_view_pages_a_screen_reader_wants_the_chapter_of_the_spread_in_full() {
    let mut model = model(3, ReadingView::Pages);
    model.pages.chapters.insert(0, chapter(0));
    model.pages.layouts.insert(0, layout(2, false));
    assert_eq!(model.near_chapter(), None, "without a screen reader");
    model.pages.whole_chapter = true;
    assert_eq!(model.near_chapter(), Some(0));
    model.pages.layouts.insert(0, layout(9, true));
    assert_eq!(
        model.near_chapter(),
        None,
        "the chapter is laid out in full"
    );
}

#[test]
fn a_place_that_waits_goes_to_the_top_of_the_column_once_its_chapter_is_laid_out() {
    let mut model = model(3, ReadingView::Scroll);
    model.pages.layouts.insert(0, layout(3, true));
    model.place.held.wait_for(Some(25));
    model.update_column(scroll(600.0), &FakeMeasure);
    assert_eq!(
        model.place.spread,
        SpreadRef {
            chapter: 0,
            page: 2
        }
    );
    assert_eq!(model.place.scroll_y, 0.0);
    assert_eq!(model.place.held.anchor(), Some((0, 25)));
    assert_eq!(model.place.target(), None);
    assert_eq!(model.place.column_chapters, (0, 0));
}

#[test]
fn a_place_whose_chapter_is_not_laid_out_keeps_waiting() {
    let mut model = model(3, ReadingView::Scroll);
    model.place.held.wait_for(Some(25));
    model.update_column(scroll(600.0), &FakeMeasure);
    assert_eq!(model.place.target(), Some(25));
    assert_eq!(model.place.held.anchor(), None);
}

fn four_lines(index: u32, note: bool) -> RenderChapter {
    let blocks = (0..4u32)
        .map(|i| RenderBlock::Text(paragraph("word word word word", i * 20)))
        .collect();
    let highlight = PlacedHighlight {
        id: "h".into(),
        start: 60,
        end: 64,
        color: HighlightColor::Yellow,
        note: Some("A note.".into()),
    };
    RenderChapter {
        blocks,
        highlights: note.then_some(highlight).into_iter().collect(),
        length: 80,
        ..RenderChapter::clone(&chapter(index))
    }
}

#[test]
fn the_view_keeps_the_end_of_a_chapter_that_loses_its_last_page_with_a_note() {
    const HEIGHT: f32 = 60.0;
    let mut model = model(2, ReadingView::Scroll);
    model.use_layout_key(LayoutKey {
        width: 100.0,
        height: HEIGHT,
        family: "Literata",
        font_size: 10.0,
        line_spacing: 1.5,
        spacing: Spacing {
            letter: 0.0,
            word: 0.0,
        },
        fonts: 0,
        scroll: false,
    });
    model.keep_chapter(0, 1, four_lines(0, true));
    model.keep_chapter(1, 1, four_lines(1, false));
    model.set_column_place(Place {
        chapter: 0,
        page: 1,
        y: 0.0,
    });
    model.update_column(scroll(HEIGHT), &FakeMeasure);
    let count = |model: &ReaderModel| model.pages.layouts[&0].pages.len();
    assert_eq!(count(&model), 2, "setup: the note adds a page");
    assert_eq!(model.column_place().page, 1);

    model.keep_chapter(0, 2, four_lines(0, false));
    for _ in 0..2 {
        model.update_column(scroll(HEIGHT), &FakeMeasure);
        assert_eq!(count(&model), 1);
        let place = model.column_place();
        assert_eq!((place.chapter, place.page), (0, 0));
        let column = model.column();
        let last_line = model.pages.layouts[&0].pages[0].lines.last();
        assert_eq!(
            Some(place.y - column.head(0, 0)),
            last_line.map(|line| line.top),
            "the last line is at the top"
        );
        let shown = column.shown(place, HEIGHT, 0.0);
        let shown: Vec<_> = shown.iter().map(|s| (s.chapter, s.page)).collect();
        assert_eq!(shown, [(0, 0), (1, 0)]);
    }
}

#[test]
fn a_new_note_keeps_the_place_inside_its_page() {
    let mut model = model(2, ReadingView::Pages);
    model.use_layout_key(LayoutKey {
        width: 100.0,
        height: 60.0,
        family: "Literata",
        font_size: 10.0,
        line_spacing: 1.5,
        spacing: Spacing {
            letter: 0.0,
            word: 0.0,
        },
        fonts: 0,
        scroll: false,
    });
    let geometry = Geometry {
        scroll: false,
        ..scroll(60.0)
    };
    model.keep_chapter(0, 1, four_lines(0, false));
    model.go_to(0, 25);
    model.update_spread_layouts(geometry, &FakeMeasure);
    assert_eq!(model.current_offset(), Some(0), "the start of the page");
    model.keep_chapter(0, 2, four_lines(0, true));
    model.update_spread_layouts(geometry, &FakeMeasure);
    assert_eq!(model.place_to_show(), Some((0, 25)));
}

#[test]
fn a_place_after_the_last_page_of_the_book_goes_to_a_page_that_exists() {
    let mut model = model(1, ReadingView::Scroll);
    model.pages.layouts.insert(0, layout(2, true));
    model.set_column_place(Place {
        chapter: 0,
        page: 2,
        y: 0.0,
    });
    model.update_column(scroll(150.0), &FakeMeasure);
    let place = model.column_place();
    assert!(place.page < 2, "{place:?}");
    assert!(!model.column().shown(place, 150.0, 0.0).is_empty());
}
