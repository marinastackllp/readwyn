use super::*;
use crate::reader::layout::PlacedImage;
use crate::reader::layout::tests::{FakeMeasure, chapter, paragraph};
use crate::reader::layout::{ChapterLayout, LayoutConfig, Page, paginate};
use crate::reader::model::{SpreadRef, Turn};
use crate::reader::source::Source;
use crate::reader::turn::Direction;
use ryn_api::{BookId, ImageBlock, LibraryId, PageTurn, ReaderBook, ReaderSettings, RenderBlock};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn model(per: usize) -> ReaderModel {
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: vec!["c0.xhtml".into(), "c1.xhtml".into()],
        chapter_lengths: vec![100, 100],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    };
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    );
    let page = |p: u32| {
        Arc::new(Page {
            lines: vec![],
            images: vec![],
            rules: vec![],
            marks: Vec::new(),
            start: p * 10,
            end: (p + 1) * 10,
            height: 100.0,
        })
    };
    let layout = ChapterLayout {
        pages: (0..10).map(page).collect(),
        complete: true,
    };
    model.pages.layouts.insert(0, Arc::new(layout));
    model.pages.geometry = Some(crate::reader::geometry::Geometry {
        pages: per,
        left: 0.0,
        page_width: 400.0,
        page_height: 600.0,
        margin_x: 40.0,
        margin_top: 40.0,
        margin_bottom: 40.0,
        head_top: 10.0,
        number_top: 570.0,
        turn_buttons: false,
        scroll: false,
        view_height: 600.0,
    });
    model.place.spread = SpreadRef {
        chapter: 0,
        page: 2,
    };
    model
}

fn shown(model: &ReaderModel) -> Vec<(u32, std::ops::Range<u32>)> {
    let per = model.pages.pages_per_spread();
    let first = model.place.spread.page as u32;
    vec![(0, first * 10..(first + per as u32) * 10)]
}

#[test]
fn a_run_key_gives_back_its_chapter_and_its_offset() {
    let key = run_key(3, 4_000_000_000);
    assert_eq!(run_place(key), (3, 4_000_000_000));
    assert_ne!(page_key(3, 0), run_key(3, 0));
    assert_ne!(page_key(3, 1), page_key(4, 1));
}

#[test]
fn a_picture_key_gives_back_its_chapter_and_its_picture() {
    let picture = PicturePlace { page: 2, number: 5 };
    assert_eq!(picture_place(picture_key(3, picture)), Some((3, picture)));
    let next = PicturePlace { page: 3, number: 0 };
    let far = PicturePlace {
        page: 2,
        number: 999,
    };
    assert_ne!(
        picture_key(3, far),
        picture_key(3, next),
        "a page of very many pictures takes no key of the next page"
    );
    assert_eq!(picture_place(run_key(3, 5)), None, "a key of text");
}

#[test]
fn each_chapter_has_a_document_key_of_its_own() {
    assert_ne!(document_key(3), document_key(4));
    for page in [0, 1, 1000] {
        assert_ne!(document_key(3), page_key(3, page));
    }
    assert_ne!(document_key(3), run_key(3, 0));
}

#[test]
fn a_line_of_the_spread_needs_no_turn() {
    let model = model(2);
    assert_eq!(
        model.reach(0, 25, &shown(&model), ReadBy::ScreenReader),
        Reach::Shown
    );
    assert_eq!(
        model.reach(0, 39, &shown(&model), ReadBy::ScreenReader),
        Reach::Shown
    );
}

fn near_the_end_of_the_book(picture_after_the_text: Option<u32>) -> ReaderModel {
    let mut blocks: Vec<RenderBlock> = (0..10)
        .map(|i| RenderBlock::Text(paragraph("word word", i * 10)))
        .collect();
    if let Some(height) = picture_after_the_text {
        blocks.push(RenderBlock::Image(ImageBlock {
            path: "map.png".into(),
            alt: Some("A map".into()),
            width: Some(20),
            height: Some(height),
            offset: 100,
            ..ImageBlock::default()
        }));
    }
    column_of(blocks)
}

fn column_of(blocks: Vec<RenderBlock>) -> ReaderModel {
    let config = LayoutConfig {
        width: 100.0,
        height: 1000.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: true,
    };
    let mut model = model(1);
    model.doc.settings.view = ryn_api::ReadingView::Scroll;
    let geometry = model.pages.geometry.as_mut().unwrap();
    geometry.scroll = true;
    geometry.view_height = 100.0;
    model.pages.chapter_heads = vec![0.0, 0.0];
    let layout = paginate(&chapter(blocks), &config, &FakeMeasure);
    model.pages.layouts.insert(1, Arc::new(layout));
    model.place.spread = SpreadRef {
        chapter: 1,
        page: 0,
    };
    model.place.scroll_y = 40.0;
    model
}

#[test]
fn a_picture_that_the_screen_reader_goes_to_is_the_reading_position() {
    let text = |i: u32| RenderBlock::Text(paragraph("word word", i * 10));
    let mut blocks: Vec<RenderBlock> = (0..40).map(text).collect();
    let picture = ImageBlock {
        path: "map.png".into(),
        width: Some(20),
        height: Some(20),
        offset: 200,
        ..ImageBlock::default()
    };
    blocks.insert(20, RenderBlock::Image(picture));
    let mut model = column_of(blocks);
    model.doc.book.chapter_lengths[1] = 400;
    model.place.scroll_y = 0.0;
    let place = |model: &ReaderModel| model.spread_position().map(|p| p.offset);
    model.keep_reading_position();
    assert_eq!(place(&model), Some(0));
    model.go_to(1, 0);
    model.show_node(1, CursorAt::Picture(PicturePlace { page: 0, number: 0 }));
    assert_eq!(place(&model), Some(200));
}

#[test]
fn the_view_scroll_goes_to_the_end_of_the_book_with_its_last_line() {
    const LAST_LINE: u32 = 95;
    for (has_picture, by, goes_to_the_end) in [
        (false, ReadBy::Voice, true),
        (false, ReadBy::ScreenReader, true),
        (true, ReadBy::Voice, true),
        (true, ReadBy::ScreenReader, false),
    ] {
        let case = format!("a picture after the text: {has_picture}, {by:?}");
        let mut model = near_the_end_of_the_book(has_picture.then_some(20));
        assert_eq!(model.scroll_to_end(1, 85, by), None, "{case}");
        assert_eq!(model.scroll_to_end(0, LAST_LINE, by), None, "{case}");
        let dy = model.scroll_to_end(1, LAST_LINE, by);
        assert_eq!(dy.is_some(), goes_to_the_end, "{case}");
        let Some(dy) = dy else { continue };
        assert!(model.percent() < 100, "{case}");
        assert!(model.scroll_by(dy), "{case}");
        assert_eq!(model.percent(), 100, "{case}");
        assert_eq!(model.scroll_to_end(1, LAST_LINE, by), None, "{case}");
    }
}

#[test]
fn the_view_scroll_hides_the_last_line_for_a_tall_picture_only_after_the_last_word() {
    let mut model = near_the_end_of_the_book(Some(300));
    let voice = ReadBy::Voice;
    assert_eq!(model.scroll_to_end(1, 95, voice), None, "the line shows");
    let end = model.chapter_end(1).unwrap();
    let dy = model.scroll_to_end(1, end, voice).expect("all is read");
    assert!(model.scroll_by(dy));
    assert_eq!(model.percent(), 100);
}

#[test]
fn a_line_of_the_next_spread_turns_forward_and_of_the_spread_before_back() {
    let model = model(2);
    assert_eq!(
        model.reach(0, 40, &shown(&model), ReadBy::ScreenReader),
        Reach::Next
    );
    assert_eq!(
        model.reach(0, 59, &shown(&model), ReadBy::ScreenReader),
        Reach::Next
    );
    assert_eq!(
        model.reach(0, 19, &shown(&model), ReadBy::ScreenReader),
        Reach::Previous
    );
    assert_eq!(
        model.reach(0, 0, &shown(&model), ReadBy::ScreenReader),
        Reach::Previous
    );
    let single = self::model(1);
    assert_eq!(
        single.reach(0, 30, &shown(&single), ReadBy::ScreenReader),
        Reach::Next
    );
    assert_eq!(
        single.reach(0, 40, &shown(&single), ReadBy::ScreenReader),
        Reach::Go
    );
}

#[test]
fn a_far_line_and_another_chapter_go_to_their_place() {
    let mut model = model(2);
    assert_eq!(
        model.reach(0, 75, &shown(&model), ReadBy::ScreenReader),
        Reach::Go
    );
    assert_eq!(
        model.reach(1, 5, &shown(&model), ReadBy::ScreenReader),
        Reach::Go
    );
    let layout = model.pages.layouts[&0].clone();
    model.pages.layouts.insert(1, layout);
    assert_eq!(
        model.reach(1, 45, &shown(&model), ReadBy::ScreenReader),
        Reach::Go,
        "the page of the next spread, but in another chapter"
    );
}

#[test]
fn a_line_of_the_spread_that_a_turn_goes_to_needs_no_other_turn() {
    let mut model = model(2);
    model.place.turn = Some(Turn {
        from: model.place.spread,
        to: SpreadRef {
            chapter: 0,
            page: 4,
        },
        direction: Direction::Forward,
        kind: PageTurn::Slide,
        started: Instant::now(),
        duration: Duration::from_millis(300),
    });
    assert_eq!(
        model.reach(0, 45, &shown(&model), ReadBy::ScreenReader),
        Reach::Shown
    );
}

#[test]
fn the_view_scroll_moves_to_a_near_line_that_does_not_show_and_jumps_to_a_far_one() {
    let mut model = model(1);
    model.doc.settings.view = ryn_api::ReadingView::Scroll;
    model.pages.geometry.as_mut().unwrap().scroll = true;
    model.pages.chapter_heads = vec![0.0, 0.0];
    assert_eq!(
        model.reach(0, 25, &shown(&model), ReadBy::ScreenReader),
        Reach::Shown
    );
    assert_eq!(
        model.reach(0, 85, &shown(&model), ReadBy::ScreenReader),
        Reach::Scroll(600.0)
    );
    assert_eq!(
        model.reach(0, 5, &shown(&model), ReadBy::ScreenReader),
        Reach::Scroll(-200.0)
    );
    assert_eq!(
        model.reach(1, 5, &shown(&model), ReadBy::ScreenReader),
        Reach::Go
    );
    model.place.held.wait_for(Some(25));
    assert_eq!(
        model.reach(0, 25, &shown(&model), ReadBy::ScreenReader),
        Reach::Go
    );
}

#[test]
fn a_turn_that_the_screen_reader_asks_for_keeps_the_caret() {
    let mut model = model(2);
    assert_eq!(model.caret_after_reach(0, 45, false), Some((0, 20)));
    model.place.a11y_caret = Some((0, 23));
    assert_eq!(model.caret_after_reach(0, 45, false), Some((0, 23)));
    assert_eq!(model.caret_after_reach(0, 45, true), Some((0, 45)));
}

#[test]
fn a_turn_or_a_jump_of_the_reader_puts_the_caret_at_the_start_of_the_spread() {
    let mut model = model(2);
    model.place.a11y_caret = Some((0, 23));
    let to = SpreadRef {
        chapter: 0,
        page: 4,
    };
    model.place.quiet_place = Some("Page 3 of 30, 6%".into());
    model.begin_turn(to, Direction::Forward, Instant::now());
    assert_eq!(model.place.a11y_caret, Some((0, 40)));
    assert_eq!(model.place.quiet_place, None);
    model.place.a11y_caret = Some((0, 23));
    model.place.quiet_place = Some("Page 3 of 30, 6%".into());
    model.go_to(0, 70);
    assert_eq!(model.place.a11y_caret, None);
    assert_eq!(model.place.quiet_place, None);
}

#[test]
fn the_description_of_the_page_stays_while_a_page_turns() {
    let mut model = model(2);
    model.pages.counts.insert(1, 10);
    let before = model.document_place(&model.percent_text());
    assert!(before.starts_with("Pages 3 to 4 of 20, "), "{before}");
    model.place.a11y_caret = Some((0, 35));
    assert_eq!(model.caret_page(), Some(4));
    let with_caret = model.document_place(&model.percent_text());
    assert!(
        with_caret.starts_with(&before) && with_caret.ends_with("This line is on page 4."),
        "{with_caret}"
    );
    let to = SpreadRef {
        chapter: 0,
        page: 4,
    };
    model.begin_turn(to, Direction::Forward, Instant::now());
    assert_eq!(model.document_place(&model.percent_text()), with_caret);
    assert!(model.finish_turn());
    assert_eq!(model.place.a11y_caret, Some((0, 40)));
    assert_eq!(model.caret_page(), None, "the caret is on the first page");
    let after = model.document_place(&model.percent_text());
    assert!(after.starts_with("Pages 5 to 6 of 20, "), "{after}");
}

#[test]
fn the_end_of_the_chapter_shows_on_its_last_page() {
    let mut model = model(2);
    assert_eq!(model.chapter_end(0), Some(100));
    model.place.spread = SpreadRef {
        chapter: 0,
        page: 8,
    };
    assert_eq!(
        model.reach(0, 100, &shown(&model), ReadBy::ScreenReader),
        Reach::Shown
    );
    assert_eq!(
        model.reach(0, 103, &shown(&model), ReadBy::ScreenReader),
        Reach::Shown
    );
    model.place.spread = SpreadRef {
        chapter: 0,
        page: 6,
    };
    assert_eq!(
        model.reach(0, 100, &shown(&model), ReadBy::ScreenReader),
        Reach::Next
    );
}

#[test]
fn only_a_reading_on_keeps_the_end_of_a_finished_book() {
    let end = Some(ReadPlace {
        at: (1, 100).into(),
        end: true,
    });
    let mut model = model(1);
    let is_kept = |model: &ReaderModel, chapter, offset| {
        let kept = model.end_ahead_of(chapter, CursorAt::Line(offset));
        assert!(kept.is_none() || kept == end);
        kept.is_some()
    };
    assert!(!is_kept(&model, 1, 0), "the book is not finished");
    model.keep_end(end);
    assert!(is_kept(&model, 0, 75) && is_kept(&model, 1, 0));
    assert!(!is_kept(&model, 0, 5));
    model.place.spread.chapter = 1;
    assert!(!is_kept(&model, 0, 75), "a chapter before");
    model.place.spread.chapter = 0;

    model.place.held.keep_caret(CaretKeep::Showed);
    model.place.a11y_caret = Some((0, 5));
    assert!(
        !is_kept(&model, 0, 15),
        "after the caret, but before the page"
    );
    model.place.a11y_caret = Some((0, 60));
    model.place.held.wait_for(Some(100));
    assert!(is_kept(&model, 0, 61) && !is_kept(&model, 0, 59));
    model.place.held.keep_caret(CaretKeep::CanBeOld);
    assert!(!is_kept(&model, 0, 61), "the caret did not show");
}

fn placed_picture() -> PlacedImage {
    let model = near_the_end_of_the_book(Some(20));
    let mut pages = model.pages.layouts[&1].pages.iter();
    let image = pages.find_map(|page| page.images.first().cloned());
    image.expect("a picture")
}

#[test]
fn a_reading_on_to_a_picture_goes_by_the_pages() {
    let mut model = model(1);
    model.keep_end(Some(ReadPlace {
        at: (1, 100).into(),
        end: true,
    }));
    let mut layout = ChapterLayout::clone(&model.pages.layouts[&0]);
    for page in &mut layout.pages[..6] {
        Arc::make_mut(page).start = 50;
    }
    for page in &mut layout.pages {
        Arc::make_mut(page).images = vec![placed_picture()];
    }
    model.pages.layouts.insert(0, Arc::new(layout));
    let is_kept = |model: &ReaderModel, page| {
        let picture = PicturePlace { page, number: 0 };
        model.end_ahead_of(0, CursorAt::Picture(picture)).is_some()
    };
    assert!(is_kept(&model, 5) && !is_kept(&model, 0));
    model.place.held.wait_for(Some(70));
    assert!(is_kept(&model, 8) && !is_kept(&model, 5));
}

/// Each picture is at the offset 100, the end of the chapter.
#[test]
fn a_reading_on_goes_from_picture_to_picture_after_a_new_layout() {
    let end = Some(ReadPlace {
        at: (1, 100).into(),
        end: true,
    });
    let image = placed_picture();
    let mut model = model(1);
    let mut layout = ChapterLayout::clone(&model.pages.layouts[&0]);
    Arc::make_mut(&mut layout.pages[8]).images = vec![image.clone(); 3];
    Arc::make_mut(&mut layout.pages[9]).images = vec![image];
    model.pages.layouts.insert(0, Arc::new(layout));
    model.place.spread.page = 9;
    model.keep_end(end);
    let picture = |page, number| PicturePlace { page, number };
    let at = |model: &ReaderModel, picture| {
        model
            .point_of(0, CursorAt::Picture(picture))
            .expect("a point")
    };
    let is_kept =
        |model: &ReaderModel, picture| model.end_ahead_of(0, CursorAt::Picture(picture)).is_some();
    assert!(!is_kept(&model, picture(8, 2)), "nothing was read");

    let second = at(&model, picture(8, 1));
    model.finish_reading(model.lines_to(second), None);
    assert!(is_kept(&model, picture(8, 2)) && !is_kept(&model, picture(8, 0)));

    let line_before = ReadPoint::text(0, 85);
    model.finish_reading(model.lines_to(line_before), None);
    assert!(is_kept(&model, picture(8, 0)));
    model.finish_reading(model.lines_to(ReadPoint::text(0, 100)), None);
    assert!(!is_kept(&model, picture(8, 2)), "the text is after it");

    let page = |page| SpreadRef { chapter: 0, page };
    model.place.spread = page(7);
    model.begin_turn(page(8), Direction::Forward, Instant::now());
    model.finish_reading(model.lines_to(second), None);
    assert!(model.finish_turn());
    model.place.spread = page(9);
    assert!(is_kept(&model, picture(8, 2)) && !is_kept(&model, picture(8, 0)));
}

fn at_place(chapters: usize, length: u32, place: (u32, u32)) -> ReaderModel {
    let doc = model(1).doc;
    let names = (0..chapters).map(|chapter| format!("c{chapter}.xhtml"));
    let mut book = ReaderBook {
        chapters: names.collect(),
        chapter_lengths: vec![length; chapters],
        ..doc.book
    };
    book.position = Some(ryn_api::ReadingPosition::new(
        book.chapters[place.0 as usize].clone(),
        place.1,
    ));
    ReaderModel::new(doc.source, book, doc.settings)
}

#[test]
fn a_reading_on_keeps_the_end_of_a_finished_book_that_opens_again() {
    let end = Some(ReadPlace {
        at: (1, 100).into(),
        end: true,
    });
    assert_eq!(
        at_place(2, 100, (1, 100)).end_ahead_of(1, CursorAt::Line(100)),
        end
    );
    let of_pictures = at_place(1, 1, (0, 1)).end_ahead_of(0, CursorAt::Line(1));
    assert!(
        of_pictures.is_some_and(|read| read.end),
        "of one chapter of pictures"
    );
    for (what, chapters, length, place) in [
        ("one character before the end", 2, 100, (1, 99)),
        ("the end of a chapter before", 2, 100, (0, 100)),
        ("the start of one chapter of pictures", 1, 1, (0, 0)),
    ] {
        let model = at_place(chapters, length, place);
        assert_eq!(
            model.end_ahead_of(place.0, CursorAt::Line(place.1)),
            None,
            "{what}"
        );
    }
}

#[test]
fn a_reading_on_before_a_new_layout_goes_from_the_start_of_the_old_page() {
    let mut model = at_place(2, 100, (1, 100));
    let layout = self::model(1).pages.layouts[&0].clone();
    model.pages.layouts.insert(1, layout);
    model.place.spread = SpreadRef {
        chapter: 1,
        page: 9,
    };
    model.place.held.reach(1, 100);
    model.use_settings(ReaderSettings {
        font_size: Some(30.0),
        ..model.doc.settings
    });
    assert_eq!(
        model.place.target(),
        Some(100),
        "a layout must show the end"
    );
    let is_kept = |offset| model.end_ahead_of(1, CursorAt::Line(offset)).is_some();
    assert!(is_kept(90) && !is_kept(89));
}
