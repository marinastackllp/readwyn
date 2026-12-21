//! A page that holds only a picture is reached by its place. The canonical text gives an
//! image the position of the text after it: for `<p>Before the picture.</p><img/><p>After
//! the picture.</p>` the image is at 20, and "After" starts at 20 (19 characters, then the
//! space of the block boundary at 19). The page of the picture starts where the page
//! before it ended, so the stored place of the picture page, and "Go to page" of its
//! number, show the picture and not the page after it.

use std::sync::Arc;

use ryn_api::{
    BookId, ImageBlock, LibraryId, ReaderBook, ReaderSettings, ReadingPosition, RenderBlock,
    RenderChapter,
};

use crate::reader::geometry::Geometry;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use crate::reader::layout::{Need, Spacing};
use crate::reader::model::{LayoutKey, ReaderModel};
use crate::reader::source::Source;

fn book(position: Option<ReadingPosition>) -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A picture book".into(),
        chapters: vec!["c0.xhtml".into()],
        chapter_lengths: vec![38],
        toc: vec![],
        position,
        language: None,
        bookmarks: vec![],
    }
}

/// A paragraph, a picture that takes a page, and a paragraph.
fn chapter() -> RenderChapter {
    RenderChapter {
        index: 0,
        path: "c0.xhtml".into(),
        blocks: vec![
            RenderBlock::Text(paragraph("Before the picture.", 0)),
            RenderBlock::Image(ImageBlock {
                path: "picture.jpg".into(),
                width: Some(400),
                height: Some(300),
                alt: None,
                offset: 20,
                ..ImageBlock::default()
            }),
            RenderBlock::Text(paragraph("After the picture.", 20)),
        ],
        highlights: Vec::new(),
        length: 38,
        ..Default::default()
    }
}

/// 10 px text with the fake measure: 20 characters a line, 4 lines a page. The picture
/// fits as 68 x 51 px, so it takes a page of its own.
fn key() -> LayoutKey {
    LayoutKey {
        width: 100.0,
        height: 60.0,
        family: "Literata",
        font_size: 10.0,
        line_spacing: 1.5,
        spacing: Spacing::NONE,
        fonts: 0,
    }
}

/// One page in a spread.
fn geometry() -> Geometry {
    Geometry {
        pages: 1,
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

/// The reader of the book, opened at `position`, with the chapter laid out.
fn opened(position: Option<ReadingPosition>) -> ReaderModel {
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book(position),
        ReaderSettings::default(),
    );
    model.use_layout_key(key());
    model.pages.chapters.insert(0, Arc::new(chapter()));
    model.lay_out(0, Need::All, None, &FakeMeasure);
    model.update_spread_layouts(geometry(), &FakeMeasure);
    model
}

/// The index of the page of the picture.
fn picture_page(model: &ReaderModel) -> usize {
    let layout = model.pages.layout(0).expect("the chapter is laid out");
    assert!(layout.complete);
    let picture = layout
        .pages
        .iter()
        .position(|p| !p.images.is_empty())
        .expect("a page with the picture");
    assert!(
        layout.pages[picture].lines.is_empty() && picture + 1 < layout.pages.len(),
        "the picture has a page of its own, and text follows it: {:?}",
        layout.pages
    );
    picture
}

#[test]
fn a_book_closed_on_a_picture_page_opens_on_that_page() {
    let mut reading = opened(None);
    let picture = picture_page(&reading);
    // The user turns to the page of the picture, and the reader stores the place.
    reading.place.spread.page = picture;
    let saved = reading
        .save_position_request()
        .expect("the place of the picture page is new")
        .position;
    let again = opened(Some(saved.clone()));
    assert_eq!(
        again.place.spread.page,
        picture,
        "the book closed on the picture page (page {}, stored as {saved:?}) opens on page {}",
        picture + 1,
        again.place.spread.page + 1
    );
}

#[test]
fn go_to_page_of_a_picture_page_shows_that_page() {
    let mut model = opened(None);
    let number = picture_page(&model) + 1;
    let (chapter, offset) = model
        .page_place(number)
        .expect("the page is in the counted pages");
    model.go_to(chapter, offset);
    model.update_spread_layouts(geometry(), &FakeMeasure);
    assert_eq!(
        model.current_page(),
        Some(number),
        "Go to page {number} (the picture) shows another page"
    );
}

/// The reader of the book with `chapter` laid out, opened at its start.
fn opened_with(chapter: RenderChapter) -> ReaderModel {
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book(None),
        ReaderSettings::default(),
    );
    model.use_layout_key(key());
    model.pages.chapters.insert(0, Arc::new(chapter));
    model.lay_out(0, Need::All, None, &FakeMeasure);
    model.update_spread_layouts(geometry(), &FakeMeasure);
    model
}

/// "Go to page" of each page of the chapter shows that page.
fn each_page_is_reached_by_go_to_page(mut model: ReaderModel) {
    let pages = model
        .pages
        .layout(0)
        .expect("the chapter is laid out")
        .pages
        .len();
    for number in 1..=pages {
        let (chapter, offset) = model
            .page_place(number)
            .expect("the page is in the counted pages");
        model.go_to(chapter, offset);
        model.update_spread_layouts(geometry(), &FakeMeasure);
        assert_eq!(
            model.current_page(),
            Some(number),
            "Go to page {number} of {pages} shows another page"
        );
    }
}

#[test]
fn go_to_page_of_each_page_around_a_picture_shows_that_page() {
    each_page_is_reached_by_go_to_page(opened(None));
}

#[test]
fn the_start_of_a_chapter_that_opens_with_a_picture_shows_the_picture() {
    // `<body><img/><p>After the picture.</p></body>`: the picture and "After" are at 0.
    let opens_with_a_picture = RenderChapter {
        index: 0,
        path: "c0.xhtml".into(),
        blocks: vec![
            RenderBlock::Image(ImageBlock {
                path: "picture.jpg".into(),
                width: Some(400),
                height: Some(300),
                alt: None,
                offset: 0,
                ..ImageBlock::default()
            }),
            RenderBlock::Text(paragraph("After the picture.", 0)),
        ],
        highlights: Vec::new(),
        length: 18,
        ..Default::default()
    };
    let mut model = opened_with(opens_with_a_picture);
    let picture = picture_page(&model);
    assert_eq!(picture, 0, "the picture is the first page of the chapter");
    // A contents entry or a bookmark at the start of the chapter.
    model.go_to(0, 0);
    model.update_spread_layouts(geometry(), &FakeMeasure);
    assert_eq!(
        model.current_page(),
        Some(1),
        "the start of the chapter shows the picture"
    );
}
