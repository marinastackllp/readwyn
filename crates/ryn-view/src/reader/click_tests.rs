use std::sync::Arc;
use std::time::{Duration, Instant};

use super::*;
use crate::reader::model::{SpreadRef, Turn};
use crate::reader::source::Source;
use ryn_api::{
    BookId, HighlightColor, LibraryId, PageTurn, ReaderBook, ReaderSettings, ReadingView,
    RenderChapter,
};

fn model() -> ReaderModel {
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "Book".into(),
        chapters: vec!["a".into(), "b".into()],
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
    model.pages.chapters.insert(
        0,
        Arc::new(RenderChapter {
            index: 0,
            path: "a".into(),
            blocks: vec![],
            highlights: vec![placed("under", 10, 20)],
            length: 100,
            ..Default::default()
        }),
    );
    model
}

fn placed(id: &str, start: u32, end: u32) -> PlacedHighlight {
    PlacedHighlight {
        id: id.into(),
        start,
        end,
        color: HighlightColor::Yellow,
        note: Some("note".into()),
    }
}

fn link(footnote: Option<&str>) -> LinkTarget {
    LinkTarget {
        chapter: 1,
        offset: 40,
        footnote: footnote.map(str::to_owned),
        web: None,
        ..LinkTarget::default()
    }
}

fn reference() -> (String, Rect) {
    (
        "1".into(),
        Rect {
            x: 30.0,
            y: 50.0,
            width: 8.0,
            height: 20.0,
        },
    )
}

fn nothing() -> ClickHits {
    ClickHits {
        note_mark: None,
        character: None,
        offset: None,
        link: None,
        picture: None,
        at: (500.0, 300.0),
        area_width: 1000.0,
        click_count: 1,
    }
}

fn link_hit(footnote: Option<&str>, reference: Option<(String, Rect)>) -> Option<LinkHit> {
    Some(LinkHit {
        link: link(footnote),
        reference,
        page_point: (400.0, 200.0),
    })
}

fn turning(model: &mut ReaderModel) {
    let spread = SpreadRef {
        chapter: 0,
        page: 0,
    };
    model.place.turn = Some(Turn {
        from: spread,
        to: spread,
        direction: Direction::Forward,
        kind: PageTurn::None,
        started: Instant::now(),
        duration: Duration::ZERO,
    });
}

#[test]
fn a_note_mark_comes_first() {
    let model = model();
    let hits = ClickHits {
        note_mark: Some(placed("mark", 60, 70)),
        character: Some(15),
        link: link_hit(None, None),
        at: (10.0, 300.0),
        ..nothing()
    };
    assert_eq!(
        model.click_target(hits),
        ClickTarget::NoteMark(placed("mark", 60, 70))
    );
}

#[test]
fn a_highlight_under_the_character_or_the_offset_comes_before_a_link() {
    let model = model();
    let hits = ClickHits {
        character: Some(15),
        link: link_hit(None, None),
        ..nothing()
    };
    assert_eq!(
        model.click_target(hits),
        ClickTarget::Highlight(placed("under", 10, 20))
    );
    let between_words = ClickHits {
        offset: Some(10),
        ..nothing()
    };
    assert_eq!(
        model.click_target(between_words),
        ClickTarget::Highlight(placed("under", 10, 20))
    );
    let character_first = ClickHits {
        character: Some(25),
        offset: Some(15),
        ..nothing()
    };
    assert_eq!(model.click_target(character_first), ClickTarget::Nothing);
}

#[test]
fn a_highlight_of_another_chapter_does_not_count() {
    let mut model = model();
    model.place.spread.chapter = 1;
    let hits = ClickHits {
        character: Some(15),
        ..nothing()
    };
    assert_eq!(model.click_target(hits), ClickTarget::Nothing);
}

#[test]
fn a_footnote_reference_opens_at_its_box_in_the_window() {
    let model = model();
    let hits = ClickHits {
        link: link_hit(Some("The note."), Some(reference())),
        ..nothing()
    };
    assert_eq!(
        model.click_target(hits),
        ClickTarget::Footnote {
            link: link(Some("The note.")),
            label: "1".into(),
            at: Rect {
                x: 130.0,
                y: 150.0,
                width: 8.0,
                height: 20.0,
            },
        }
    );
}

#[test]
fn another_link_is_followed() {
    let model = model();
    let plain = ClickHits {
        link: link_hit(None, Some(reference())),
        ..nothing()
    };
    assert_eq!(model.click_target(plain), ClickTarget::Link(link(None)));
    let no_reference = ClickHits {
        link: link_hit(Some("The note."), None),
        ..nothing()
    };
    assert_eq!(
        model.click_target(no_reference),
        ClickTarget::Link(link(Some("The note.")))
    );
}

#[test]
fn a_side_click_turns_the_page() {
    let mut model = model();
    let left = ClickHits {
        at: (100.0, 300.0),
        ..nothing()
    };
    let right = ClickHits {
        at: (900.0, 300.0),
        ..nothing()
    };
    assert_eq!(
        model.click_target(left.clone()),
        ClickTarget::Turn(Direction::Backward)
    );
    assert_eq!(
        model.click_target(right.clone()),
        ClickTarget::Turn(Direction::Forward)
    );
    assert_eq!(model.click_target(nothing()), ClickTarget::Nothing);
    model.doc.settings.turn_on_side_click = false;
    assert_eq!(model.click_target(left), ClickTarget::Nothing);
    model.doc.settings.turn_on_side_click = true;
    model.doc.settings.view = ReadingView::Scroll;
    assert_eq!(model.click_target(right), ClickTarget::Nothing);
}

#[test]
fn while_the_page_turns_only_a_side_click_counts() {
    let mut model = model();
    turning(&mut model);
    let hits = ClickHits {
        note_mark: Some(placed("mark", 60, 70)),
        character: Some(15),
        link: link_hit(Some("The note."), Some(reference())),
        picture: None,
        at: (900.0, 300.0),
        area_width: 1000.0,
        offset: None,
        click_count: 1,
    };
    assert_eq!(
        model.click_target(hits.clone()),
        ClickTarget::Turn(Direction::Forward)
    );
    let middle = ClickHits {
        at: (500.0, 300.0),
        ..hits
    };
    assert_eq!(model.click_target(middle), ClickTarget::Nothing);
}

#[test]
fn a_double_click_on_a_side_turns_one_page_at_most() {
    let mut model = model();
    let first = ClickHits {
        at: (900.0, 300.0),
        ..nothing()
    };
    assert_eq!(
        model.click_target(first.clone()),
        ClickTarget::Turn(Direction::Forward)
    );
    turning(&mut model);
    let second = ClickHits {
        click_count: 2,
        ..first.clone()
    };
    assert_eq!(model.click_target(second), ClickTarget::Nothing);
    model.place.turn = None;
    let third = ClickHits {
        click_count: 3,
        at: (100.0, 300.0),
        ..first
    };
    assert_eq!(model.click_target(third), ClickTarget::Nothing);
}

#[test]
fn the_second_click_of_a_double_click_still_opens_a_highlight() {
    let model = model();
    let hits = ClickHits {
        character: Some(15),
        click_count: 2,
        ..nothing()
    };
    assert_eq!(
        model.click_target(hits),
        ClickTarget::Highlight(placed("under", 10, 20))
    );
}

#[test]
fn a_click_on_a_picture_that_opens_wins_over_a_turn_but_not_over_a_link() {
    let mut model = model();
    let picture = LargePicture {
        path: "map.png".into(),
        alt: None,
        size: (1200.0, 900.0),
    };
    let hits = ClickHits {
        picture: Some(picture.clone()),
        at: (900.0, 300.0),
        ..nothing()
    };
    let opens = ClickTarget::Picture(picture);
    assert_eq!(model.click_target(hits.clone()), opens);
    let linked = ClickHits {
        link: link_hit(None, None),
        ..hits.clone()
    };
    assert!(matches!(model.click_target(linked), ClickTarget::Link(_)));
    let second = ClickHits {
        click_count: 2,
        ..hits.clone()
    };
    assert_eq!(model.click_target(second), ClickTarget::Nothing);
    turning(&mut model);
    assert_ne!(model.click_target(hits), opens);
}
