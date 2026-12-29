use super::*;
use crate::reader::layout::{ChapterLayout, FragmentFont, Measure, Page};
use crate::reader::model::Turn;
use crate::reader::turn::Direction;
use ryn_api::{FileId, ReaderBook};
use std::sync::Arc;
use std::time::{Duration, Instant};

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

fn spread(chapter: u32, page: usize) -> SpreadRef {
    SpreadRef { chapter, page }
}

#[test]
fn the_next_spread_stops_at_what_is_laid_out_and_at_the_end_of_the_book() {
    let mut model = model(2);
    assert_eq!(model.next_spread(), None);
    model.pages.layouts.insert(0, layout(2, false));
    assert_eq!(model.next_spread(), Some(spread(0, 1)));
    model.place.spread.page = 1;
    assert_eq!(model.next_spread(), None);
    model.pages.layouts.insert(0, layout(2, true));
    assert_eq!(model.next_spread(), Some(spread(1, 0)));
    model.pages.layouts.insert(1, layout(1, true));
    model.place.spread = spread(1, 0);
    assert_eq!(model.next_spread(), None);
}

#[test]
fn the_previous_spread_of_a_first_page_is_the_end_of_the_chapter_before() {
    let mut model = model(2);
    assert_eq!(model.previous_spread(), None);
    model.place.spread = spread(1, 0);
    assert_eq!(model.previous_spread(), Some(spread(0, usize::MAX)));
    model.place.spread = spread(1, 3);
    assert_eq!(model.previous_spread(), Some(spread(1, 2)));
}

#[test]
fn finish_turn_moves_to_the_spread_and_resolves_the_last_spread() {
    let mut model = model(1);
    assert!(!model.finish_turn());
    model.pages.layouts.insert(0, layout(3, true));
    model.place.turn = Some(Turn {
        from: spread(0, 0),
        to: spread(0, usize::MAX),
        direction: Direction::Backward,
        kind: PageTurn::None,
        started: Instant::now(),
        duration: Duration::ZERO,
    });
    assert!(model.place.is_turning());
    assert_eq!(model.place.turn_target(), Some(spread(0, usize::MAX)));
    assert_eq!(model.place.turning(), Some(PageTurn::None));
    assert!(model.finish_turn());
    assert_eq!(model.place.spread, spread(0, 2));
    assert!(!model.place.is_turning());
}

#[test]
fn a_position_is_stored_once_and_never_in_private_reading() {
    let mut model = model(1);
    model.pages.layouts.insert(0, layout(1, false));
    let first = model.save_position_request().expect("a new position");
    assert_eq!(first.book, BookId(7));
    assert_eq!(first.position.offset, 0);
    assert!(model.save_position_request().is_none());
    let mut private = self::model(1);
    private.pages.layouts.insert(0, layout(1, false));
    private.doc.private = true;
    assert!(private.save_position_request().is_none());
    assert_eq!(private.place.saved, None);
}

#[test]
fn a_place_whose_store_did_not_end_well_is_stored_again_at_the_close() {
    for is_stored in [false, true] {
        let mut model = model(1);
        model.pages.layouts.insert(0, layout(1, false));
        let asked = model.save_position_request().expect("a new position");
        if is_stored {
            model.position_stored(&asked.position);
        }
        let again = (!is_stored).then_some(asked.position);
        assert_eq!(model.close_request().position, again);
    }
}

#[test]
fn a_file_counts_its_place_as_stored_and_asks_for_no_call() {
    let mut model = model(1);
    model.doc.source = Source::File(FileId(1));
    model.pages.layouts.insert(0, layout(1, false));
    assert!(model.save_position_request().is_none());
    assert!(model.place.saved.is_some());
}

#[test]
fn the_kept_place_of_a_search_stays_the_stored_position() {
    let mut model = model(1);
    model.pages.layouts.insert(0, layout(1, false));
    model.place.back_to = Some((0, 5));
    assert!(model.save_position_request().is_none());
    assert_eq!(model.place.saved, None);
    model.place.kept_for = KeptFor::Jump;
    assert!(model.save_position_request().is_some());
}

#[test]
fn the_time_left_is_asked_once_and_an_old_answer_is_dropped() {
    let mut model = model(1);
    model.pages.layouts.insert(0, layout(2, false));
    let request = model.time_left_request().expect("a new spread");
    assert!(model.time_left_request().is_none());
    let other = ReadingPosition {
        chapter: "other".into(),
        offset: 9,
    };
    let left = TimeLeft {
        chapter_seconds: Some(60),
        ..TimeLeft::default()
    };
    model.place.apply_time_left(Some(left), &other);
    assert_eq!(model.place.time_left, None);
    model.place.apply_time_left(Some(left), &request.position);
    assert_eq!(model.place.time_left, Some(left));
}

#[test]
fn new_text_settings_keep_the_place_and_drop_the_layouts() {
    let mut model = model(1);
    model.pages.layouts.insert(0, layout(3, true));
    model.pages.counts.insert(0, 3);
    model.place.spread.page = 2;
    let wider = ReaderSettings {
        font_size: Some(30.0),
        ..ReaderSettings::default()
    };
    model.use_settings(wider);
    assert_eq!(model.place.target(), Some(20));
    assert!(model.pages.layouts.is_empty() && model.pages.counts.is_empty());
    assert_eq!(model.doc.settings.font_size, Some(30.0));
}

#[test]
fn a_setting_that_keeps_the_layout_ends_the_turn_only() {
    let mut model = model(1);
    model.pages.layouts.insert(0, layout(3, true));
    model.place.turn = Some(Turn {
        from: spread(0, 0),
        to: spread(0, 1),
        direction: Direction::Forward,
        kind: PageTurn::Slide,
        started: Instant::now(),
        duration: Duration::from_millis(1),
    });
    let turn = ReaderSettings {
        page_turn: PageTurn::Curl,
        ..ReaderSettings::default()
    };
    model.use_settings(turn);
    assert_eq!(model.pages.layouts.len(), 1);
    assert!(!model.place.is_turning());
    assert_eq!(model.doc.settings.page_turn, PageTurn::Curl);
}

#[test]
fn the_end_of_a_reading_stores_the_last_position_unless_it_is_private() {
    let mut model = model(1);
    model.pages.layouts.insert(0, layout(1, false));
    model.doc.spent_file = Some(FileId(2));
    let request = model.close_request();
    assert_eq!(request.spent, Some(FileId(2)));
    assert!(request.position.is_some());
    assert!(model.close_request().position.is_none());
    let mut private = self::model(1);
    private.doc.private = true;
    private.pages.layouts.insert(0, layout(1, false));
    assert!(private.close_request().position.is_none());
}

#[test]
fn a_quit_during_a_page_turn_stores_the_page_that_comes() {
    let mut model = model(1);
    model.pages.layouts.insert(0, layout(3, true));
    model.doc.settings.page_turn = PageTurn::Slide;
    assert!(!model.begin_turn(spread(0, 1), Direction::Forward, Instant::now()));
    let last = model.place_at_end().expect("a new place");
    assert_eq!(last.place.position.offset, 10);
}

#[test]
fn the_page_line_counts_from_the_book_and_the_percent_from_the_text() {
    let mut model = model(2);
    model.pages.layouts.insert(0, layout(4, false));
    model.pages.counts.insert(0, 4);
    model.place.spread.page = 1;
    assert_eq!(model.page_line().as_deref(), Some("p. 2 of …"));
    model.pages.counts.insert(1, 2);
    assert_eq!(model.page_line().as_deref(), Some("p. 2 of 6"));
    assert_eq!(model.percent_at(1, 0), 50);
    assert!(model.percent() < 50);
}

#[test]
fn the_spread_shows_only_when_no_place_waits() {
    let mut model = model(1);
    assert!(!model.shows_spread());
    model.pages.layouts.insert(0, layout(1, false));
    assert!(model.shows_spread());
    model.place.held.wait_for(Some(3));
    assert!(!model.shows_spread());
}

#[test]
fn a_footnote_reference_opens_the_footnote_and_another_link_goes_to_its_target() {
    let mut link = LinkTarget {
        chapter: 3,
        offset: 40,
        footnote: Some("A note.".into()),
        web: None,
        ..LinkTarget::default()
    };
    assert_eq!(LinkAction::of(&link), LinkAction::Footnote);
    link.footnote = None;
    assert_eq!(
        LinkAction::of(&link),
        LinkAction::GoTo {
            chapter: 3,
            offset: 40
        }
    );
}

#[test]
fn a_web_link_opens_its_address_and_a_bad_address_does_nothing() {
    let mut link = LinkTarget {
        chapter: 1,
        offset: 40,
        footnote: None,
        web: Some("https://example.com/tides".into()),
        ..LinkTarget::default()
    };
    assert_eq!(
        LinkAction::of(&link),
        LinkAction::Open("https://example.com/tides".into())
    );
    link.web = Some("javascript:alert(1)".into());
    assert_eq!(LinkAction::of(&link), LinkAction::Nothing);
}

#[test]
fn a_web_link_opens_with_each_character_that_an_address_cannot_hold_encoded() {
    for (web, opened) in [
        (
            "https://de.wikipedia.org/wiki/Müller",
            "https://de.wikipedia.org/wiki/M%C3%BCller",
        ),
        (
            "https://de.wikipedia.org/wiki/M%C3%BCller",
            "https://de.wikipedia.org/wiki/M%C3%BCller",
        ),
        (
            "https://ja.wikipedia.org/wiki/日本?a=本#見",
            "https://ja.wikipedia.org/wiki/%E6%97%A5%E6%9C%AC?a=%E6%9C%AC#%E8%A6%8B",
        ),
        (
            "https://münchen.example/",
            "https://xn--mnchen-3ya.example/",
        ),
        (
            "https://example.com/a|b?c=[1]&d=100%#e#f",
            "https://example.com/a%7Cb?c=%5B1%5D&d=100%25#e%23f",
        ),
        ("http://[::1]:8080/a", "http://[::1]:8080/a"),
        (
            "mailto:keeper@example.com?subject=Tides",
            "mailto:keeper@example.com?subject=Tides",
        ),
    ] {
        let link = LinkTarget {
            web: Some(web.into()),
            ..LinkTarget::default()
        };
        assert_eq!(LinkAction::of(&link), LinkAction::Open(opened.into()));
    }
}

#[test]
fn the_footnote_title_names_its_reference() {
    assert_eq!(footnote_title(Some("1")), "Note 1");
    assert_eq!(footnote_title(Some("*")), "Note *");
    assert_eq!(footnote_title(Some("")), "Note");
    assert_eq!(footnote_title(None), "Note");
}

#[test]
fn the_text_belongs_to_the_pressed_chapter_else_to_the_spread() {
    let mut model = model(3);
    model.place.spread.chapter = 2;
    assert_eq!(model.place.text_chapter(), 2);
    model.place.pressed_chapter = Some(1);
    assert_eq!(model.place.text_chapter(), 1);
}

#[test]
fn a_jump_waits_for_its_place_and_starts_the_column_again() {
    let mut model = model(3);
    model.place.spread = spread(0, 4);
    model.place.scroll_y = 30.0;
    model.place.held.reach(0, 5);
    model.place.pressed_chapter = Some(0);
    model.place.column_chapters = (0, 1);
    model.place.settled_page = Some((spread(0, 4), false));
    model.place.go_to(2, 70, None);
    assert_eq!(model.place.spread, spread(2, 0));
    assert_eq!(model.place.target(), Some(70));
    assert_eq!(model.place.scroll_y, 0.0);
    assert_eq!(model.place.held.anchor(), None);
    assert_eq!(model.place.pressed_chapter, None);
    assert_eq!(model.place.column_chapters, (2, 2));
    assert_eq!(model.place.settled_page, None);
}

#[test]
fn home_and_end_go_to_the_ends_of_the_text_in_both_views() {
    let mut model = model(3);
    model.doc.book.chapter_lengths = vec![100, 100, 80];
    for view in [ReadingView::Pages, ReadingView::Scroll] {
        model.doc.settings.view = view;
        for ends in [ReaderModel::end_of_book, ReaderModel::end_of_text] {
            assert_eq!(ends(&model, false), (0, 0), "{view:?}");
            assert_eq!(ends(&model, true), (2, 80), "{view:?}");
        }
    }
}

#[test]
fn a_turn_forward_goes_to_the_next_spread_and_ends_the_selection() {
    let mut model = model(2);
    model.pages.layouts.insert(0, layout(3, true));
    model.marks.selection = Some(1..4);
    model.place.held.wait_for(Some(2));
    let to = model.turn_destination(Direction::Forward, None);
    assert_eq!(to, Some(spread(0, 1)));
    assert_eq!(model.place.target(), None);
    assert_eq!(model.marks.selection, None);
    model.marks.selection = Some(1..4);
    assert_eq!(model.turn_destination(Direction::Backward, None), None);
    assert_eq!(model.marks.selection, Some(1..4));
}

#[test]
fn a_turn_starts_from_the_spread_in_the_kind_of_the_settings() {
    let mut model = model(2);
    let now = Instant::now();
    model.doc.settings.page_turn = PageTurn::Slide;
    assert!(!model.begin_turn(spread(0, 1), Direction::Forward, now));
    let turn = model.place.turn.expect("a turn");
    assert_eq!((turn.from, turn.to), (spread(0, 0), spread(0, 1)));
    assert_eq!(turn.kind, PageTurn::Slide);
    assert_eq!(turn.started, now);
    model.doc.settings.page_turn = PageTurn::None;
    assert!(model.begin_turn(spread(0, 1), Direction::Forward, now));
}

#[test]
fn a_turn_back_from_a_chapter_that_did_not_arrive_shows_the_end_of_the_chapter_before() {
    let settings = ReaderSettings {
        always_one_page: true,
        ..ReaderSettings::default()
    };
    let geometry = crate::reader::geometry::geometry(1280.0, 700.0, &settings, false);
    for offset in [0, 25] {
        let mut model = model(2);
        model.pages.geometry = Some(geometry);
        model.go_to(1, offset);
        model.update_spread_layouts(geometry, &NoMeasure);
        assert_eq!(model.place.target(), Some(offset), "the jump waits");
        let to = model
            .turn_destination(Direction::Backward, None)
            .expect("the chapter before");
        model.begin_turn(to, Direction::Backward, Instant::now());
        assert!(model.finish_turn());
        model.pages.layouts.insert(0, layout(6, true));
        model.update_spread_layouts(geometry, &NoMeasure);
        assert_eq!(
            model.place.spread,
            spread(0, 5),
            "after a jump to {offset}, the turn back shows the last page"
        );
        let stored = model.save_position_request().expect("a new place").position;
        assert_eq!((stored.chapter.as_str(), stored.offset), ("c0.xhtml", 50));
    }
}

#[test]
fn a_scroll_stores_its_place_when_another_page_is_at_the_top_and_not_for_each_line() {
    use super::jump_before_a_frame_tests::{geometry_of, place, reading};
    use super::jump_to_the_end_tests::frame;
    let mut model = reading(ReadingView::Scroll);
    let mut scrolled = |by| {
        assert!(model.scroll_by(by));
        let stored = frame(&mut model, geometry_of(ReadingView::Scroll));
        (model.current_offset(), place(stored))
    };
    assert_eq!(scrolled(100.0), (Some(25), None), "a line of the same page");
    let next = Some(("c0.xhtml".to_owned(), 30));
    assert_eq!(scrolled(200.0), (Some(30), next), "the next page");
}

#[test]
fn the_chapter_title_and_the_share_follow_the_place_that_waits() {
    let mut model = model(2);
    model.doc.book.toc = vec![
        ryn_api::TocEntry {
            title: "One".into(),
            depth: 0,
            chapter: 0,
            offset: 0,
        },
        ryn_api::TocEntry {
            title: "Two".into(),
            depth: 0,
            chapter: 0,
            offset: 50,
        },
    ];
    assert_eq!(model.chapter_title().as_deref(), Some("One"));
    assert_eq!(model.percent_share(), 0.0);
    model.place.held.wait_for(Some(50));
    assert_eq!(model.chapter_title().as_deref(), Some("Two"));
    assert_eq!(model.percent_share(), 0.25);
}

#[test]
fn a_jump_stops_the_turn_and_ends_the_selection() {
    let mut model = model(3);
    model.place.turn = Some(Turn {
        from: spread(0, 0),
        to: spread(0, 1),
        direction: Direction::Forward,
        kind: PageTurn::Slide,
        started: Instant::now(),
        duration: Duration::from_millis(1),
    });
    model.marks.selection = Some(2..5);
    model.go_to(2, 40);
    assert!(!model.place.is_turning());
    assert_eq!(model.marks.selection, None);
    assert_eq!(model.place.spread, spread(2, 0));
    assert_eq!(model.place.target(), Some(40));
}

#[test]
fn the_close_ends_the_turn_and_stores_its_position_first() {
    let mut model = model(1);
    model.pages.layouts.insert(0, layout(3, true));
    model.marks.selection = Some(2..5);
    model.marks.popover = Some(crate::reader::model::HighlightPopover {
        id: "h".into(),
        color: ryn_api::HighlightColor::Yellow,
        note: None,
        editing: false,
    });
    model.place.turn = Some(Turn {
        from: spread(0, 0),
        to: spread(0, 1),
        direction: Direction::Forward,
        kind: PageTurn::Slide,
        started: Instant::now(),
        duration: Duration::from_millis(1),
    });
    let close = model.begin_close("");
    assert!(model.pages.closed);
    assert_eq!(model.marks.selection, None);
    assert_eq!(model.marks.popover, None);
    assert_eq!(model.place.spread, spread(0, 1));
    assert!(close.save.is_some());
    assert!(close.close.position.is_none());

    let mut model = self::model(1);
    model.pages.layouts.insert(0, layout(3, true));
    let close = model.begin_close("");
    assert!(close.save.is_none());
    assert!(close.close.position.is_some());
}

#[test]
fn the_close_takes_the_typed_note() {
    let popover = |editing| crate::reader::model::HighlightPopover {
        id: "h".into(),
        color: ryn_api::HighlightColor::Yellow,
        note: None,
        editing,
    };
    let mut model = model(1);
    model.marks.popover = Some(popover(true));
    let target = model.highlight_target().expect("a book of a library");
    let edit = crate::book::NoteEdit::note("h".into(), "Read this again".into());
    let note = model.begin_close("Read this again").note.expect("a note");
    assert_eq!((note.target, note.edit), (target, edit));

    let mut model = self::model(1);
    model.marks.popover = Some(popover(false));
    assert!(model.begin_close("an earlier text").note.is_none());
}

#[test]
fn go_to_page_finds_the_start_of_a_kept_page_or_estimates_it() {
    let mut model = model(2);
    assert_eq!(model.page_total(), None);
    model.pages.layouts.insert(0, layout(4, true));
    model.pages.counts.insert(0, 4);
    model.pages.counts.insert(1, 5);
    assert_eq!(model.page_total(), Some(9));
    assert_eq!(model.current_page(), Some(1));
    assert_eq!(model.page_place(3), Some((0, 20)));
    assert_eq!(model.page_place(7), Some((1, 40)));
    assert_eq!(model.page_place(10), None);
}

#[test]
fn the_last_spread_of_the_book_is_at_100_percent() {
    let mut model = model(2);
    model.pages.layouts.insert(1, layout(4, true));
    model.place.spread = spread(1, 3);
    assert!(model.at_last_spread());
    assert_eq!(model.percent(), 100);
    assert_eq!(model.percent_share(), 1.0);
    model.place.spread = spread(1, 0);
    assert!(model.percent() < 100);
}

#[test]
fn the_place_where_the_book_opens_keeps_its_percent_until_a_turn_or_a_jump() {
    let mut opened = book(1);
    opened.position = Some(ReadingPosition {
        chapter: "c0.xhtml".into(),
        offset: 25,
    });
    type Move = fn(&mut ReaderModel);
    let turn: Move = |model| {
        model.begin_turn(spread(0, 3), Direction::Forward, Instant::now());
        model.finish_turn();
    };
    let jump: Move = |model| {
        model.go_to(0, 60);
        model.place.held.wait_for(None);
        model.place.spread.page = 6;
    };
    for (moves, percent) in [(turn, 30), (jump, 60)] {
        let mut model = ReaderModel::new(
            Source::Library(LibraryId("a".into())),
            opened.clone(),
            ReaderSettings::default(),
        );
        model.pages.layouts.insert(0, layout(10, true));
        model.place.held.wait_for(None);
        model.place.spread.page = 2;
        assert_eq!(model.percent(), 25);
        assert_eq!(model.percent_text(), "25%");
        moves(&mut model);
        assert_eq!(model.percent(), percent, "the start of the new spread");
    }
}

#[test]
fn a_turn_past_an_end_of_the_book_says_that_end() {
    let mut ends = model(1);
    ends.pages.layouts.insert(0, layout(2, true));
    assert_eq!(ends.turn_destination(Direction::Backward, None), None);
    ends.say_edge_of_book(Direction::Backward);
    assert_eq!(ends.said.words.as_deref(), Some("Start of the book"));
    ends.place.spread.page = 1;
    let said = ends.said.serial;
    ends.say_edge_of_book(Direction::Backward);
    assert_eq!(ends.said.serial, said, "a page comes before this one");
    assert_eq!(ends.turn_destination(Direction::Forward, None), None);
    ends.say_edge_of_book(Direction::Forward);
    assert_eq!(ends.said.words.as_deref(), Some("End of the book"));
    let mut waiting = model(1);
    waiting.pages.layouts.insert(0, layout(2, false));
    waiting.place.spread.page = 1;
    let before = waiting.said.words.clone();
    waiting.say_edge_of_book(Direction::Forward);
    assert_eq!(waiting.said.words, before);
}

struct NoMeasure;

impl Measure for NoMeasure {
    fn width(&self, _: &str, _: FragmentFont, _: f32) -> f32 {
        0.0
    }
    fn metrics(&self, _: FragmentFont, size: f32) -> (f32, f32) {
        (size, 0.0)
    }
    fn x_for_char(&self, _: &str, _: FragmentFont, _: f32, _: usize) -> f32 {
        0.0
    }
    fn char_at_x(&self, _: &str, _: FragmentFont, _: f32, _: f32) -> usize {
        0
    }
}

fn layout_at(starts: &[u32]) -> Arc<ChapterLayout> {
    let page = |(n, &start): (usize, &u32)| {
        Arc::new(Page {
            lines: vec![],
            images: vec![],
            rules: vec![],
            start,
            end: starts.get(n + 1).copied().unwrap_or(100),
            height: 100.0,
        })
    };
    Arc::new(ChapterLayout {
        pages: starts.iter().enumerate().map(page).collect(),
        complete: true,
    })
}

#[test]
fn a_new_layout_of_the_view_pages_keeps_the_offset_of_the_last_jump() {
    let mut model = model(1);
    let settings = ReaderSettings::default();
    let geometry = crate::reader::geometry::geometry(1280.0, 700.0, &settings, false);
    assert_eq!(geometry.pages, 2);
    let first = [0, 5, 10, 15, 20, 25, 30, 35];
    let second = [0, 12, 24, 36, 48, 60];
    model.pages.layouts.insert(0, layout_at(&first));
    model.go_to(0, 26);
    model.update_spread_layouts(geometry, &NoMeasure);
    assert_eq!(model.place.spread.page, 4, "pages 4 and 5 hold offset 26");
    let shows = |model: &ReaderModel| {
        let layout = model.pages.layouts.get(&0).cloned();
        let page = model.place.spread.page;
        layout.is_some_and(|l| {
            let end = l
                .pages
                .get(page + 1)
                .or(l.pages.get(page))
                .map_or(0, |p| p.end);
            l.pages[page].start <= 26 && 26 < end
        })
    };
    for (n, (size, starts)) in [(20.0, &second[..]), (19.0, &first[..]), (23.0, &second[..])]
        .into_iter()
        .enumerate()
    {
        let settings = ReaderSettings {
            font_size: Some(size),
            ..model.doc.settings
        };
        model.use_settings(settings);
        assert_eq!(model.place.target(), Some(26), "change {n}");
        model.pages.layouts.insert(0, layout_at(starts));
        model.update_spread_layouts(geometry, &NoMeasure);
        assert!(shows(&model), "change {n}: the spread holds offset 26");
    }
    model.place.turn = Some(Turn {
        from: model.place.spread,
        to: spread(0, 4),
        direction: Direction::Forward,
        kind: ryn_api::PageTurn::None,
        started: Instant::now(),
        duration: Duration::ZERO,
    });
    assert!(model.finish_turn());
    let settings = ReaderSettings {
        font_size: Some(19.0),
        ..model.doc.settings
    };
    model.use_settings(settings);
    assert_eq!(model.place.target(), Some(48));
}
