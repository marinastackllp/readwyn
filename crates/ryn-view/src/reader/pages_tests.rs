use super::*;
use crate::reader::layout::{Page, Spacing};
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

fn model(chapters: usize) -> ReaderModel {
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book(chapters),
        ReaderSettings::default(),
    )
}

fn page(start: u32, end: u32) -> Arc<Page> {
    Arc::new(Page {
        lines: vec![],
        images: vec![],
        rules: vec![],
        start,
        end,
        height: 100.0,
    })
}

fn layout(pages: usize, complete: bool) -> Arc<ChapterLayout> {
    Arc::new(ChapterLayout {
        pages: (0..pages as u32)
            .map(|p| page(p * 10, (p + 1) * 10))
            .collect(),
        complete,
    })
}

fn chapter(index: u32) -> RenderChapter {
    RenderChapter {
        index,
        path: format!("c{index}.xhtml"),
        blocks: Vec::<RenderBlock>::new(),
        highlights: vec![],
        length: 100,
        ..Default::default()
    }
}

fn key(width: f32) -> LayoutKey {
    LayoutKey {
        width,
        height: 600.0,
        family: "Literata",
        font_size: 16.0,
        line_spacing: 1.5,
        spacing: Spacing {
            letter: 0.0,
            word: 0.0,
        },
        fonts: 0,
    }
}

#[test]
fn begin_chapter_asks_once_for_a_chapter_of_the_book() {
    let mut model = model(2);
    assert!(model.begin_chapter(5).is_none());
    let request = model.begin_chapter(1).expect("a chapter of the book");
    assert_eq!((request.book, request.index), (BookId(7), 1));
    assert!(model.pages.is_loading());
    assert!(model.begin_chapter(1).is_none());
    assert!(model.apply_chapter(1, false, chapter(1), 1));
    assert!(!model.pages.is_loading());
    assert!(model.begin_chapter(1).is_none());
}

#[test]
fn a_quiet_chapter_draws_only_when_it_is_near_the_spread() {
    let mut model = model(5);
    assert!(model.begin_chapter(4).is_some());
    assert!(!model.apply_chapter(4, true, chapter(4), 1));
    assert!(model.begin_chapter(1).is_some());
    assert!(model.apply_chapter(1, true, chapter(1), 2));
}

#[test]
fn the_first_chapter_of_the_open_is_kept_and_not_read_again() {
    let mut model = model(3);
    model.keep_first_chapter(crate::reader::open::FirstChapter {
        index: 0,
        chapter: chapter(0),
    });
    assert!(model.pages.chapters.contains_key(&0));
    assert!(!model.pages.is_loading());
    assert!(model.begin_chapter(0).is_none());
    // The next read of the chapter is a later read.
    assert_eq!(*model.pages.reads.lock(), 1);
}

#[test]
fn a_first_chapter_away_from_the_place_is_not_kept() {
    let mut model = model(3);
    model.keep_first_chapter(crate::reader::open::FirstChapter {
        index: 2,
        chapter: chapter(2),
    });
    assert!(model.pages.chapters.is_empty());
    assert!(model.begin_chapter(0).is_some());
}

#[test]
fn an_older_read_does_not_replace_a_later_read() {
    let mut model = model(1);
    let mut newer = chapter(0);
    newer.length = 200;
    model.keep_chapter(0, 2, newer);
    model.keep_chapter(0, 1, chapter(0));
    assert_eq!(model.pages.chapters[&0].length, 200);
    assert_eq!(model.pages.chapter_reads[&0], 2);
}

#[test]
fn a_page_count_comes_from_the_counts_or_a_complete_layout() {
    let mut model = model(3);
    model.pages.counts.insert(0, 4);
    model.pages.layouts.insert(1, layout(2, true));
    model.pages.layouts.insert(2, layout(2, false));
    assert_eq!(model.page_counts(), vec![Some(4), Some(2), None]);
    assert!(model.counts_missing());
    assert_eq!(model.pages.page_count(1), Some(2));
}

#[test]
fn a_new_layout_key_drops_the_layouts_and_keeps_the_place() {
    let mut model = model(1);
    model.use_layout_key(key(400.0));
    model.pages.layouts.insert(0, layout(3, true));
    model.place.spread.page = 1;
    model.use_layout_key(key(400.0));
    assert_eq!(model.pages.kept_chapters().0, 1);
    assert_eq!(model.place.target, None);
    model.use_layout_key(key(500.0));
    assert_eq!(model.pages.kept_chapters().0, 0);
    assert_eq!(model.pages.layout_key, Some(key(500.0)));
    assert_eq!(model.place.target, Some(10));
}

#[test]
fn near_chapters_follow_the_spread_or_the_column() {
    let mut model = model(10);
    model.place.spread.chapter = 4;
    assert!(model.is_near(3) && model.is_near(5));
    assert!(!model.is_near(2));
    model.doc.settings.view = ReadingView::Scroll;
    model.place.column_chapters = (1, 2);
    assert!(model.is_near(0) && model.is_near(3));
    assert!(!model.is_near(4));
}

#[test]
fn the_column_loads_the_chapters_that_it_keeps() {
    let mut model = model(10);
    model.doc.settings.view = ReadingView::Scroll;
    model.place.column_chapters = (1, 2);
    assert_eq!(model.column_loads(), 0..=3);
    assert!(model.column_loads().all(|c| model.is_near(c)));
    model.place.column_chapters = (0, 0);
    assert_eq!(model.column_loads(), 0..=1);
}

#[test]
fn far_chapters_keep_a_count_and_lose_their_pages() {
    let mut model = model(5);
    for c in [0, 4] {
        model.pages.layouts.insert(c, layout(1, true));
        model.pages.chapters.insert(c, Arc::new(chapter(c)));
    }
    model.pages.counts.insert(4, 1);
    model.forget_far_chapters();
    assert!(model.pages.layouts.contains_key(&0));
    assert!(!model.pages.layouts.contains_key(&4));
    assert!(!model.pages.chapters.contains_key(&4));
}

#[test]
fn the_shown_numbers_hold_the_counts_while_other_pages_show() {
    let mut model = model(2);
    model.pages.counts.insert(0, 3);
    model.pages.counts.insert(1, 2);
    let spread_only = model.shown_numbers(false);
    assert_eq!(
        (spread_only.page, spread_only.total, spread_only.counts),
        (Some(1), Some(5), None)
    );
    assert_eq!(
        model.shown_numbers(true).counts,
        Some(vec![Some(3), Some(2)])
    );
}

#[test]
fn a_left_page_has_the_title_of_the_book_and_a_page_number() {
    let mut model = model(1);
    model.pages.geometry = Some(crate::reader::geometry::geometry(
        1280.0,
        694.0,
        &ReaderSettings::default(),
        false,
    ));
    let left = page(0, 10);
    assert_eq!(
        model.folio_of(0, 0, &left, &[Some(3)]),
        (Some("A book".to_owned()), Some(1))
    );
    assert_eq!(model.folio_of(0, 1, &left, &[Some(3)]).1, Some(2));
}

#[test]
fn the_counting_loads_chapters_without_a_count_up_to_the_loads_ahead() {
    let mut model = model(6);
    model.pages.counts.insert(0, 2);
    model.pages.chapters.insert(1, Arc::new(chapter(1)));
    model.pages.loading.insert(2);
    // Chapter 2 loads already: two more loads run, for chapters 3 and 4.
    assert_eq!(model.chapters_to_count(3, false), vec![3, 4]);
    assert_eq!(model.chapters_to_count(1, false), Vec::<u32>::new());
    // While the column moves, nothing loads.
    assert_eq!(model.chapters_to_count(3, true), Vec::<u32>::new());
}

#[test]
fn the_counting_lays_out_the_near_chapter_first_then_a_loaded_chapter() {
    let mut model = model(6);
    model.pages.counts.insert(0, 2);
    model.pages.chapters.insert(0, Arc::new(chapter(0)));
    model.pages.chapters.insert(4, Arc::new(chapter(4)));
    // The view Pages has no near chapter: the first loaded chapter without a count.
    assert_eq!(model.next_count_chapter(false), Some(4));
    assert_eq!(model.next_count_chapter(true), None);
    // The view Scroll: the chapter of the place, which is not laid out in full.
    model.doc.settings.view = ReadingView::Scroll;
    model.pages.layouts.insert(0, layout(1, false));
    assert_eq!(model.next_count_chapter(true), Some(0));
    assert_eq!(model.next_count_chapter(false), Some(0));
}

/// A chapter of `pages` pages of 8 characters each: a narrower layout.
fn narrow_layout(pages: usize) -> Arc<ChapterLayout> {
    Arc::new(ChapterLayout {
        pages: (0..pages as u32)
            .map(|p| page(p * 8, (p + 1) * 8))
            .collect(),
        complete: true,
    })
}

/// After the contents panel narrows the page and closes, the place is where it was when the
/// panel opened. If each new layout took the start of the spread of the layout before it,
/// the place would move back by a page with each layout.
#[test]
fn a_layout_that_comes_back_keeps_the_place_of_the_first() {
    let mut model = model(1);
    model.use_layout_key(key(500.0));
    model.pages.layouts.insert(0, layout(3, true));
    model.place.spread.page = 1;
    // The panel opens: the place is the start of the spread, offset 10.
    model.use_layout_key(key(400.0));
    assert_eq!(model.place.target, Some(10));
    // The narrow layout shows offset 10 on its page 1, which starts at 8.
    model.place.target = None;
    model.pages.layouts.insert(0, narrow_layout(4));
    model.place.spread.page = 1;
    // The panel closes: the place is offset 10 again, not 8.
    model.use_layout_key(key(500.0));
    assert_eq!(model.place.target, Some(10));
    // After a turn, a new layout takes the start of the spread again.
    model.place.target = None;
    model.pages.layouts.insert(0, layout(3, true));
    model.place.spread.page = 1;
    let to = SpreadRef {
        chapter: 0,
        page: 2,
    };
    model.begin_turn(
        to,
        crate::reader::turn::Direction::Forward,
        std::time::Instant::now(),
    );
    model.place.turn = None;
    model.place.spread = to;
    model.use_layout_key(key(400.0));
    assert_eq!(model.place.target, Some(20));
}
