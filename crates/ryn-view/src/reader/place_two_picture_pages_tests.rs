use std::sync::Arc;
use std::time::Instant;

use ryn_api::{
    BookId, Bookmark, ImageBlock, LibraryId, ReaderBook, ReaderSettings, ReadingPosition,
    RenderBlock, RenderChapter, Timestamp,
};

use crate::reader::blocks::Spot;
use crate::reader::bookmarks::on_page;
use crate::reader::geometry::Geometry;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use crate::reader::layout::{Need, Spacing};
use crate::reader::model::{LayoutKey, ReaderModel, SpreadRef};
use crate::reader::source::Source;
use crate::reader::turn::Direction;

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

fn key() -> LayoutKey {
    LayoutKey {
        width: 100.0,
        height: 60.0,
        family: "Literata",
        font_size: 10.0,
        line_spacing: 1.5,
        spacing: Spacing::NONE,
        fonts: 0,
        scroll: false,
    }
}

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
    let page = SpreadRef {
        chapter: 0,
        page: text,
    };
    reading.begin_turn(page, Direction::Forward, Instant::now());
    assert!(reading.finish_turn());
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
    let place = model
        .page_place(number)
        .expect("the page is in the counted pages");
    model.go_to_spot(place);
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

fn page_of(offset: u32, block: u32) -> usize {
    let place = ReadingPosition {
        block,
        ..ReadingPosition::new("c0.xhtml".into(), offset)
    };
    opened(Some(place)).place.spread.page
}

#[test]
fn each_picture_and_the_text_after_them_opens_at_its_own_page() {
    let text = text_page_after_the_pictures(&opened(None));
    let pages = [1, 2, ReadingPosition::TEXT_AFTER_BLOCKS].map(|block| page_of(20, block));
    assert_eq!(pages, [text - 2, text - 1, text]);
}

#[test]
fn a_jump_to_a_picture_inside_a_spread_stores_that_picture() {
    let two = Geometry {
        pages: 2,
        ..geometry()
    };
    // Without the first text, the two pictures are one spread.
    for blocks_before in [0, 1] {
        for block in [1, 2] {
            let mut model = opened(None);
            let mut chapter = chapter();
            chapter.blocks.drain(..1 - blocks_before);
            model.pages.layouts.clear();
            model.pages.paginators.clear();
            model.pages.chapters.insert(0, Arc::new(chapter));
            model.lay_out(0, Need::All, None, &FakeMeasure);
            model.update_spread_layouts(two, &FakeMeasure);
            model.go_to(0, 60);
            model.update_spread_layouts(two, &FakeMeasure);
            let to = Spot {
                block,
                ..Spot::text(0, 20)
            };
            model.go_to_spot(to);
            model.update_spread_layouts(two, &FakeMeasure);
            let request = model.save_position_request().expect("a new place");
            let stored = (request.position.offset, request.position.block);
            assert_eq!(stored, (20, block), "{blocks_before} blocks before");
        }
    }
}

#[test]
fn the_counted_pages_have_the_places_of_the_layout() {
    let model = opened(None);
    let layout = model.pages.layout(0).expect("the chapter is laid out");
    let counted = &model.pages.counted[&0];
    for (index, page) in layout.pages.iter().enumerate() {
        let place = page.spot(0);
        assert_eq!(counted.spot(0, index), Some(place));
        assert_eq!(counted.page_of(place), index, "{place:?}");
    }
}

#[test]
fn a_place_without_a_block_shows_on_one_page_of_the_group() {
    let mut model = opened(None);
    let text = text_page_after_the_pictures(&model);
    let starts = [text - 2, text - 1].map(|page| model.pages.layouts[&0].pages[page].start);
    assert_eq!(starts[0], starts[1], "a precondition");
    let place = Spot::text(0, starts[0]);
    let bookmark = Bookmark {
        id: "mark".into(),
        position: ReadingPosition::new("c0.xhtml".into(), place.offset),
        title: None,
        text: String::new(),
        created: Timestamp(0),
    };
    let layout = model
        .pages
        .layout(0)
        .expect("the chapter is laid out")
        .clone();
    let shown = layout.page_of(place);
    for page in text - 2..=text {
        let marks = [(0, &bookmark)];
        let has_bookmark = on_page(&marks, &layout, 0, page, 1).next().is_some();
        assert_eq!(has_bookmark, page == shown, "the bookmark, page {page}");
        model.place.spread = SpreadRef { chapter: 0, page };
        assert_eq!(model.shows_place(place), page == shown, "page {page}");
    }
}

#[test]
fn a_place_from_a_file_with_more_pictures_opens_at_the_last_one() {
    let text = text_page_after_the_pictures(&opened(None));
    assert_eq!(page_of(20, 9), text - 1);
    assert_eq!(
        page_of(39, 9),
        page_of(39, 0),
        "no picture is before this text"
    );
}

#[test]
fn the_voice_leaves_the_pictures_or_the_rules_before_its_text() {
    let mut model = opened(None);
    assert_eq!(model.voice_offset(0, 20..38), 21, "after the pictures");
    assert_eq!(model.voice_offset(0, 39..60), 39, "after a text");
    let mut rules = chapter();
    for block in &mut rules.blocks[1..3] {
        *block = RenderBlock::Rule {
            offset: 20,
            before_notes: false,
            width: None,
            space: None,
        };
    }
    model.pages.chapters.insert(0, Arc::new(rules));
    assert_eq!(model.voice_offset(0, 20..38), 21, "after the rules");
    model.pages.chapters.remove(&0);
    let start = "after the pictures that a chapter can start with";
    assert_eq!(model.voice_offset(0, 0..18), 1, "{start}");
    assert_eq!(model.voice_offset(0, 20..38), 20, "before the load");
}
