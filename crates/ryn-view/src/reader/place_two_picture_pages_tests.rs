//! The text page after two pages of pictures in a row is reached by its place.
//!
//! For `<p>Before the picture.</p><img/><img/><p>After the picture.</p><p>The keeper…</p>`
//! the canonical text gives both pictures the offset of the text after them (20). Each
//! picture takes a page of its own (`page_holding` in `crates/ryn-view/src/reader/layout.rs`):
//! the stored place of that page, and "Go to Page…" of its number, show the picture, and the
//! text page after it keeps its own start. With two pictures in a row, the second
//! picture page starts at 20, where the first picture page ended, and the text page after
//! it starts at 20 too: the place of the text page (20) shows the second picture.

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

/// "Before the picture." (0..19), a space, "After the picture." (20..38), a space, and
/// a paragraph of 86 characters (39..125).
const LENGTH: u32 = 125;
const LAST: &str =
    "The keeper went down the stairs and out into the cold grey morning to look at the sea.";

fn book(position: Option<ReadingPosition>) -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book of plates".into(),
        chapters: vec!["c0.xhtml".into()],
        chapter_lengths: vec![LENGTH],
        toc: vec![],
        position,
        language: None,
        bookmarks: vec![],
    }
}

fn picture(path: &str) -> RenderBlock {
    RenderBlock::Image(ImageBlock {
        path: path.into(),
        width: Some(400),
        height: Some(300),
        alt: None,
        offset: 20,
        ..ImageBlock::default()
    })
}

/// A paragraph, two pictures that take a page each, and two paragraphs.
fn chapter() -> RenderChapter {
    RenderChapter {
        index: 0,
        path: "c0.xhtml".into(),
        blocks: vec![
            RenderBlock::Text(paragraph("Before the picture.", 0)),
            picture("plate-1.jpg"),
            picture("plate-2.jpg"),
            RenderBlock::Text(paragraph("After the picture.", 20)),
            RenderBlock::Text(paragraph(LAST, 39)),
        ],
        highlights: Vec::new(),
        length: LENGTH,
        ..Default::default()
    }
}

/// 10 px text with the fake measure: 20 characters a line, 4 lines a page. A picture
/// fits as 68 x 51 px, so each picture takes a page of its own.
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

/// The index of the text page right after the two picture pages.
fn text_page_after_the_pictures(model: &ReaderModel) -> usize {
    let layout = model.pages.layout(0).expect("the chapter is laid out");
    assert!(layout.complete);
    let pictures: Vec<usize> = layout
        .pages
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.images.is_empty())
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        pictures.len(),
        2,
        "precondition: each picture has a page of its own: {:?}",
        layout.pages
    );
    let after = pictures[1] + 1;
    assert!(
        pictures.iter().all(|&i| layout.pages[i].lines.is_empty())
            && pictures[1] == pictures[0] + 1
            && after + 1 < layout.pages.len()
            && !layout.pages[after].lines.is_empty(),
        "precondition: two picture pages in a row, then a text page that is not the last \
         page: {:?}",
        layout.pages
    );
    after
}

#[test]
fn a_book_closed_on_the_text_page_after_two_pictures_opens_on_that_page() {
    let mut reading = opened(None);
    let text = text_page_after_the_pictures(&reading);
    // The user turns to the text page after the pictures and closes the book there.
    reading.place.spread.page = text;
    let saved = reading
        .save_position_request()
        .expect("the place of the text page is new")
        .position;
    let again = opened(Some(saved.clone()));
    assert_eq!(
        again.place.spread.page,
        text,
        "the book closed on the text page after two picture pages (page {}, stored as \
         {saved:?}) opens on page {}, the second picture",
        text + 1,
        again.place.spread.page + 1
    );
}

#[test]
fn go_to_page_of_the_text_page_after_two_pictures_shows_that_page() {
    let mut model = opened(None);
    let number = text_page_after_the_pictures(&model) + 1;
    let (chapter, offset) = model
        .page_place(number)
        .expect("the page is in the counted pages");
    model.go_to(chapter, offset);
    model.update_spread_layouts(geometry(), &FakeMeasure);
    assert_eq!(
        model.current_page(),
        Some(number),
        "Go to page {number} (the text page after two picture pages) shows another page: \
         the text page starts where the second picture page starts"
    );
}

#[test]
fn a_place_on_the_first_word_after_two_pictures_shows_its_text_page() {
    // A Find match, a highlight ("Show in book"), or a bookmark on "After" (offset 20).
    let mut model = opened(None);
    let text = text_page_after_the_pictures(&model);
    model.go_to(0, 20);
    model.update_spread_layouts(geometry(), &FakeMeasure);
    assert_eq!(
        model.place.spread.page,
        text,
        "the place of \"After\" (offset 20) shows page {} (the second picture), not page {} \
         where the word is",
        model.place.spread.page + 1,
        text + 1
    );
}
