//! ⌘D in the view Scroll marks the first line or picture that starts in the view: its ribbon
//! shows there, and a second press removes it.

use std::sync::Arc;

use ryn_api::{
    ImageBlock, ReaderBook, ReaderSettings, RenderBlock, RenderChapter, TextBlock, Timestamp,
};

use super::super::geometry::Geometry;
use super::super::layout::tests::{FakeMeasure, paragraph};
use super::super::layout::{Need, Spacing};
use super::super::model::LayoutKey;
use super::super::source::Source;
use super::*;

/// The height of a line of [`column_of`].
const LINE: f32 = 15.0;

/// A paragraph of `lines` lines at `start`.
fn text(lines: usize, start: u32) -> RenderBlock {
    let words: TextBlock = paragraph(&"four ".repeat(4 * lines), start);
    RenderBlock::Text(words)
}

/// A picture 400 px high, with the offset of the text after it.
fn picture(offset: u32) -> RenderBlock {
    RenderBlock::Image(ImageBlock {
        path: "picture.jpg".into(),
        width: Some(100),
        height: Some(400),
        offset,
        ..ImageBlock::default()
    })
}

/// The column of a book of `chapters`, all laid out, in a view `height` high at the start of
/// the book.
fn column_of(chapters: Vec<Vec<RenderBlock>>, height: f32) -> ReaderModel {
    let paths: Vec<String> = (0..chapters.len()).map(|c| format!("c{c}.xhtml")).collect();
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        ReaderBook {
            opened_from_device: None,
            book: BookId(1),
            title: "Book".into(),
            chapters: paths.clone(),
            chapter_lengths: vec![2000; chapters.len()],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
        },
        ReaderSettings {
            view: ReadingView::Scroll,
            ..ReaderSettings::default()
        },
    );
    model.pages.geometry = Some(Geometry {
        pages: 1,
        left: 0.0,
        page_width: 200.0,
        page_height: flow::SCROLL_PAGE_HEIGHT,
        margin_x: 50.0,
        margin_top: 0.0,
        margin_bottom: 0.0,
        head_top: 0.0,
        number_top: 0.0,
        turn_buttons: false,
        scroll: true,
        view_height: height,
    });
    model.use_layout_key(LayoutKey {
        width: 100.0,
        height: flow::SCROLL_PAGE_HEIGHT,
        family: "Literata",
        font_size: 10.0,
        line_spacing: 1.5,
        spacing: Spacing::NONE,
        fonts: 0,
    });
    for (index, (path, blocks)) in paths.into_iter().zip(chapters).enumerate() {
        let chapter = RenderChapter {
            index: index as u32,
            path,
            blocks,
            length: 2000,
            ..Default::default()
        };
        model.pages.chapters.insert(index as u32, Arc::new(chapter));
        model.lay_out(index as u32, Need::All, None, &FakeMeasure);
    }
    model
}

/// Goes to `offset` of `chapter`, and then `down` px down the column.
fn go(model: &mut ReaderModel, chapter: u32, offset: u32, down: f32) {
    model.place.go_to(chapter, offset);
    let geometry = model.pages.geometry.unwrap();
    model.update_column(geometry, &FakeMeasure);
    assert!(down == 0.0 || model.scroll_by(down));
}

fn ribbons(model: &ReaderModel) -> Vec<f32> {
    let height = model.pages.geometry.unwrap().view_height;
    let strips = column(model).shown(place(model), height, RIBBON_HEIGHT);
    let ribbons = model.column_ribbons(&strips, height);
    ribbons.into_iter().map(|(_, top)| top).collect()
}

/// Presses ⌘D two times: the first press fills the button, and the second one removes the
/// bookmark. Returns the chapter and the offset of the bookmark, and the tops of the ribbons
/// between the presses.
fn press_twice(model: &mut ReaderModel) -> (String, u32, Vec<f32>) {
    let Some(BookmarkToggle::Add(request)) = model.begin_toggle_bookmark() else {
        panic!("the first press adds a bookmark");
    };
    let position = request.position;
    model.apply_add_bookmark(Ok(Bookmark {
        id: "m".into(),
        position: position.clone(),
        title: None,
        text: String::new(),
        created: Timestamp(0),
    }));
    let ribbons = ribbons(model);
    assert!(
        model.bookmark_button("⌘D").marked,
        "the button is filled after a bookmark at {position:?}"
    );
    assert!(
        matches!(model.begin_toggle_bookmark(), Some(BookmarkToggle::Remove(r)) if r.ids == ["m"]),
        "the second press removes the bookmark at {position:?}"
    );
    (position.chapter, position.offset, ribbons)
}

#[test]
fn a_jump_to_a_short_last_chapter_marks_the_line_at_the_top_of_the_view() {
    let mut model = column_of(vec![vec![text(60, 0)], vec![text(1, 0)]], 300.0);
    go(&mut model, 1, 0, 0.0);
    assert_eq!(
        model.place.spread.chapter, 0,
        "the end of the chapter before fills the view"
    );
    let (chapter, offset, ribbons) = press_twice(&mut model);
    assert_eq!(chapter, "c0.xhtml");
    assert!(offset > 0, "not the start of the chapter before");
    assert!(
        matches!(ribbons[..], [top] if (-0.5..LINE).contains(&top)),
        "{ribbons:?}"
    );
}
#[test]
fn a_place_inside_a_picture_marks_the_line_after_it() {
    let blocks = vec![text(1, 0), picture(20), text(60, 20)];
    let mut model = column_of(vec![blocks], 500.0);
    go(&mut model, 0, 20, 200.0);
    let (_, offset, ribbons) = press_twice(&mut model);
    assert_eq!(offset, 20);
    assert!(
        matches!(ribbons[..], [top] if top >= 200.0),
        "the ribbon stands at the line, not above the view: {ribbons:?}"
    );
}

#[test]
fn a_picture_at_the_top_of_the_view_gets_the_ribbon() {
    let blocks = vec![text(1, 0), picture(20), text(60, 20)];
    let mut model = column_of(vec![blocks], 500.0);
    go(&mut model, 0, 20, 0.0);
    assert_eq!(press_twice(&mut model), ("c0.xhtml".into(), 20, vec![0.0]));
}

#[test]
fn a_bookmark_inside_the_line_after_a_picture_stands_at_that_line() {
    let blocks = vec![text(1, 0), picture(20), text(60, 20)];
    let mut model = column_of(vec![blocks], 500.0);
    // A jump to a word inside the line, as to a match of the find.
    go(&mut model, 0, 25, 0.0);
    assert_eq!(press_twice(&mut model), ("c0.xhtml".into(), 25, vec![0.0]));
    assert!(model.scroll_by(-100.0));
    assert_eq!(ribbons(&model), [100.0], "the ribbon moves with the line");
}

#[test]
fn a_place_inside_the_first_of_two_pictures_marks_the_second_one() {
    let blocks = vec![picture(0), picture(0), text(60, 0)];
    let mut model = column_of(vec![blocks], 500.0);
    go(&mut model, 0, 0, 240.0);
    let (_, offset, ribbons) = press_twice(&mut model);
    assert_eq!(offset, 0);
    assert!(
        matches!(ribbons[..], [top] if (0.0..500.0).contains(&top)),
        "{ribbons:?}"
    );
}

#[test]
fn a_place_inside_the_last_picture_of_a_chapter_marks_the_next_chapter() {
    let chapters = vec![vec![text(1, 0), picture(20)], vec![text(60, 0)]];
    let mut model = column_of(chapters, 500.0);
    go(&mut model, 0, 20, 200.0);
    let (chapter, offset, ribbons) = press_twice(&mut model);
    assert_eq!((chapter.as_str(), offset), ("c1.xhtml", 0));
    assert!(
        matches!(ribbons[..], [top] if (0.0..500.0).contains(&top)),
        "{ribbons:?}"
    );
}

#[test]
fn a_picture_higher_than_the_view_takes_one_bookmark() {
    let chapters = vec![vec![text(1, 0), picture(20)], vec![text(60, 0)]];
    let mut model = column_of(chapters, 200.0);
    go(&mut model, 0, 20, 100.0);
    let (chapter, offset, _) = press_twice(&mut model);
    assert_eq!((chapter.as_str(), offset), ("c0.xhtml", 20));
}
