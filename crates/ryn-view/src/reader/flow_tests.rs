use super::*;
use crate::reader::layout::FragmentFont;
use crate::reader::source::Source;
use ryn_api::{
    BookId, LibraryId, ReaderBook, ReaderSettings, ReadingView, RenderBlock, RenderChapter,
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

/// A chapter of `pages` pages of 10 characters and 100 px each.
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

/// The view Scroll with a view of `view_height`.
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

/// A measure of fixed widths. The layouts of the tests are complete and the model has no
/// layout key, so no layout uses it.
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
    // Without the geometry of the view Scroll the column does not move.
    assert!(!model.scroll_by(50.0));
    model.pages.geometry = Some(scroll(200.0));
    model.place.anchor = Some(4);
    assert!(model.scroll_by(50.0));
    assert_eq!(
        model.column_place(),
        Place {
            chapter: 0,
            page: 0,
            y: 50.0
        }
    );
    assert_eq!(model.place.anchor, None);
    // Past the first page, the place goes to the next page.
    assert!(model.scroll_by(100.0));
    assert_eq!(
        model.column_place(),
        Place {
            chapter: 0,
            page: 1,
            y: 10.0
        }
    );
    // Above the start of the book the column stops: the place does not move.
    model.set_column_place(Place {
        chapter: 0,
        page: 0,
        y: 0.0,
    });
    assert!(!model.scroll_by(-100.0));
    // A place that waits to be found holds the column.
    model.place.target = Some(3);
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
    model.place.target = Some(25);
    model.update_column(scroll(600.0), &FakeMeasure);
    assert_eq!(
        model.place.spread,
        SpreadRef {
            chapter: 0,
            page: 2
        }
    );
    assert_eq!(model.place.scroll_y, 0.0);
    assert_eq!(model.place.anchor, Some(25));
    assert_eq!(model.place.target, None);
    assert_eq!(model.place.column_chapters, (0, 0));
}

#[test]
fn a_place_whose_chapter_is_not_laid_out_keeps_waiting() {
    let mut model = model(3, ReadingView::Scroll);
    model.place.target = Some(25);
    model.update_column(scroll(600.0), &FakeMeasure);
    assert_eq!(model.place.target, Some(25));
    assert_eq!(model.place.anchor, None);
}
