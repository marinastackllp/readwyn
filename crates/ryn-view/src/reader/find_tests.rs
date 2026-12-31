use std::sync::Arc;

use ryn_api::{LibraryId, ListenState, ListenStatus, PartialBackend, ReaderBook, ReaderSettings};

use super::*;
use crate::reader::layout::tests::FakeMeasure;
use crate::reader::layout::{ChapterLayout, Page, PlacedImage, Rect};
use crate::reader::model::SpreadRef;

fn model() -> ReaderModel {
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: "Middlemarch".into(),
        chapters: vec!["a".into(), "b".into()],
        chapter_lengths: vec![100, 100],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    };
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    )
}

fn hit(chapter: u32, start: u32) -> BookMatch {
    BookMatch {
        chapter,
        start,
        end: start + 4,
    }
}

fn context(text: &str) -> MatchContext {
    MatchContext {
        before: String::new(),
        text: text.into(),
        after: String::new(),
        chapter_title: None,
        percent: 0.0,
    }
}

fn reply(matches: Vec<BookMatch>, current: Option<usize>, contexts: Vec<&str>) -> FindReply {
    FindReply {
        result: BookSearch {
            query: "tide".into(),
            matches,
        },
        chunk: current.map(|i| i / CHUNK),
        current,
        contexts: contexts.into_iter().map(context).collect(),
    }
}

fn request_of(start: FindStart) -> FindRequest {
    match start {
        FindStart::Search(request) => request,
        other => panic!("no search: {other:?}"),
    }
}

fn laid_out(pages: &[(u32, u32)]) -> Arc<ChapterLayout> {
    Arc::new(ChapterLayout {
        pages: pages
            .iter()
            .map(|&(start, end)| {
                Arc::new(Page {
                    start,
                    end,
                    ..Page::default()
                })
            })
            .collect(),
        complete: true,
    })
}

#[test]
fn a_new_bar_is_new_once_and_an_open_bar_keeps_its_matches() {
    let mut model = model();
    assert!(model.open_find());
    assert!(!model.find.as_ref().unwrap().list_open);
    model.find.as_mut().unwrap().matches = vec![hit(0, 1)];
    assert!(!model.open_find());
    assert!(model.find.as_ref().unwrap().list_open);
    assert_eq!(model.find.as_ref().unwrap().matches.len(), 1);
}

#[test]
fn start_find_replaces_the_bar_with_its_place_and_list() {
    let mut model = model();
    model.open_find();
    model.find.as_mut().unwrap().matches = vec![hit(0, 1)];
    model.start_find(Some((1, 20)), true);
    let find = model.find.as_ref().unwrap();
    assert_eq!(find.at, Some((1, 20)));
    assert!(find.list_open);
    assert!(find.matches.is_empty());
}

#[test]
fn an_empty_query_clears_the_matches_and_stops_the_search() {
    let mut model = model();
    model.open_find();
    {
        let find = model.find.as_mut().unwrap();
        find.query = "tide".into();
        find.matches = vec![hit(0, 1)];
        find.contexts.insert(0, context("tide"));
        find.asked.insert(0);
        find.current = Some(0);
        find.searching = true;
    }
    assert_eq!(model.begin_find("  ", (0, 0)), FindStart::Cleared);
    let find = model.find.as_ref().unwrap();
    assert_eq!(find.query, "");
    assert!(find.matches.is_empty() && find.contexts.is_empty() && find.asked.is_empty());
    assert_eq!(find.current, None);
    assert!(!find.searching);
}

#[test]
fn a_search_starts_at_the_waiting_place_once_and_then_at_here() {
    let mut model = model();
    model.start_find(Some((1, 20)), true);
    let first = request_of(model.begin_find("tide", (0, 5)));
    assert_eq!((first.chapter, first.offset), (1, 20));
    assert_eq!(first.query, "tide");
    assert_eq!(first.serial, 1);
    assert_eq!(first.book, BookId(1));
    assert!(model.find.as_ref().unwrap().searching);
    let second = request_of(model.begin_find("tide", (0, 5)));
    assert_eq!((second.chapter, second.offset), (0, 5));
    assert_eq!(second.serial, 2);
}

#[test]
fn an_answer_for_an_older_query_or_a_closed_bar_changes_nothing() {
    let mut model = model();
    assert_eq!(model.begin_find("tide", (0, 0)), FindStart::Closed);
    model.open_find();
    let old = request_of(model.begin_find("tid", (0, 0))).serial;
    let new = request_of(model.begin_find("tide", (0, 0))).serial;
    let answer = reply(vec![hit(0, 1)], Some(0), vec!["tide"]);
    assert_eq!(model.apply_find(answer, old), FindApplied::default());
    let find = model.find.as_ref().unwrap();
    assert!(find.matches.is_empty());
    assert!(find.searching);

    model.find = None;
    let answer = reply(vec![hit(0, 1)], Some(0), vec!["tide"]);
    assert_eq!(model.apply_find(answer, new), FindApplied::default());
    assert!(model.find.is_none());
}

#[test]
fn an_answer_with_the_list_open_scrolls_the_list_and_stays_on_the_page() {
    let mut model = model();
    model.start_find(None, true);
    let serial = request_of(model.begin_find("tide", (0, 0))).serial;
    let matches: Vec<BookMatch> = (0..40).map(|i| hit(0, i * 10)).collect();
    let applied = model.apply_find(reply(matches, Some(33), vec!["a", "b"]), serial);
    assert_eq!(
        applied,
        FindApplied {
            scroll_to: Some(33),
            show: None,
        }
    );
    let find = model.find.as_ref().unwrap();
    assert!(!find.searching);
    assert_eq!(find.query, "tide");
    assert_eq!(find.current, Some(33));
    assert!(!find.shown);
    assert!(find.asked.contains(&1));
    assert_eq!(find.contexts[&32].text, "a");
    assert_eq!(find.contexts[&33].text, "b");
}

#[test]
fn an_answer_without_the_list_shows_the_match_on_the_page() {
    let mut model = model();
    model.start_find(Some((1, 20)), false);
    let serial = request_of(model.begin_find("tide", (0, 0))).serial;
    let applied = model.apply_find(reply(vec![hit(1, 24)], Some(0), vec!["tide"]), serial);
    assert_eq!(
        applied,
        FindApplied {
            scroll_to: Some(0),
            show: Some((1, 24)),
        }
    );
    assert!(model.find.as_ref().unwrap().shown);

    let serial = typed(&mut model, "tides");
    let matches = vec![hit(0, 3), hit(0, 9)];
    model.apply_find(reply(matches, Some(1), vec![]), serial);
    let find = model.find.as_ref().unwrap();
    assert!(find.contexts.is_empty(), "the text of the old match");
    let first = model.step_match(true);
    assert_eq!(first, Some(1), "Return shows the current match first");
}

#[test]
fn an_answer_without_matches_shows_nothing() {
    let mut model = model();
    model.start_find(None, false);
    let serial = request_of(model.begin_find("xyzzy", (0, 0))).serial;
    let applied = model.apply_find(reply(vec![], None, vec![]), serial);
    assert_eq!(applied, FindApplied::default());
    let find = model.find.as_ref().unwrap();
    assert_eq!(find.current, None);
    assert!(find.asked.is_empty());
}

#[test]
fn a_shown_match_is_current_and_closes_the_list() {
    let mut model = model();
    assert_eq!(model.show_match(0), None);
    model.start_find(None, true);
    model.find.as_mut().unwrap().matches = vec![hit(0, 1), hit(1, 9)];
    assert_eq!(model.show_match(2), None);
    assert!(model.find.as_ref().unwrap().list_open);
    assert_eq!(model.show_match(1), Some((1, 9)));
    let find = model.find.as_ref().unwrap();
    assert_eq!(find.current, Some(1));
    assert!(find.shown);
    assert!(!find.list_open);
}

#[test]
fn the_first_step_shows_the_current_match_and_the_next_ones_wrap() {
    let mut find = Find::new();
    assert_eq!(find.next_match(true), None);
    find.matches = vec![hit(0, 1), hit(0, 9), hit(1, 3)];
    find.current = Some(2);
    assert_eq!(find.next_match(true), Some(2));
    assert_eq!(find.next_match(false), Some(2));
    find.shown = true;
    assert_eq!(find.next_match(true), Some(0));
    assert_eq!(find.next_match(false), Some(1));
    find.current = Some(0);
    assert_eq!(find.next_match(false), Some(2));
}

#[test]
fn escape_closes_the_list_then_the_bar_and_drops_the_answer_on_its_way() {
    let mut model = model();
    assert!(!model.escape_find());
    model.start_find(None, true);
    model.find.as_mut().unwrap().matches = vec![hit(0, 1)];
    assert!(model.escape_find());
    assert!(model.find.is_some());
    assert_eq!(model.finds_asked.last(), 0);
    assert!(model.escape_find());
    assert!(model.find.is_none());
    assert_eq!(model.finds_asked.last(), 1);
}

#[test]
fn a_changed_query_opens_the_list_of_an_open_bar_only() {
    let mut model = model();
    assert!(!model.find_changed());
    model.start_find(None, false);
    assert!(model.find_changed());
    assert!(model.find.as_ref().unwrap().list_open);
}

#[test]
fn find_is_done_when_the_query_answered() {
    let mut model = model();
    assert!(!model.find_done("tide"));
    model.start_find(None, true);
    let serial = request_of(model.begin_find("tide", (0, 0))).serial;
    assert!(!model.find_done("tide"));
    model.apply_find(reply(vec![], None, vec![]), serial);
    assert!(model.find_done("tide"));
    assert!(!model.find_done("sea"));
}

#[test]
fn the_context_of_a_chunk_is_asked_for_once() {
    let mut model = model();
    assert!(model.want_contexts(0..1).is_empty());
    model.start_find(None, true);
    let matches: Vec<BookMatch> = (0..40).map(|i| hit(0, i)).collect();
    model.find.as_mut().unwrap().matches = matches.clone();
    model.find.as_mut().unwrap().matches_serial = 7;
    assert!(model.want_contexts(0..0).is_empty(), "no row shows");
    let wanted = model.want_contexts(31..33);
    assert_eq!(wanted.len(), 2);
    assert_eq!(wanted[0].rows, 0..32);
    assert_eq!(wanted[0].matches, matches[0..32]);
    assert_eq!(wanted[1].rows, 32..40);
    assert_eq!(wanted[1].serial, 7);
    assert!(model.want_contexts(0..40).is_empty());

    model.find.as_mut().unwrap().asked.clear();
    let first = model.want_contexts(0..32);
    assert_eq!(first.len(), 1, "row 32 does not show");
}

#[test]
fn the_context_of_an_older_search_is_dropped() {
    let mut model = model();
    model.start_find(None, true);
    model.find.as_mut().unwrap().matches_serial = 3;
    model.apply_contexts(0..1, vec![context("old")], 2);
    assert!(model.find.as_ref().unwrap().contexts.is_empty());
    model.apply_contexts(4..6, vec![context("a"), context("b")], 3);
    let find = model.find.as_ref().unwrap();
    assert_eq!(find.contexts[&4].text, "a");
    assert_eq!(find.contexts[&5].text, "b");
}

#[test]
fn a_look_keeps_the_place_on_its_way_else_the_page_that_shows() {
    let layout = laid_out(&[(0, 10), (10, 20), (20, 30)]);
    let kept = |page: usize, layout: Option<&Arc<ChapterLayout>>, target: Option<u32>| {
        let mut model = model();
        model.place.spread = SpreadRef { chapter: 1, page };
        model
            .pages
            .layouts
            .extend(layout.map(|layout| (1, layout.clone())));
        model.place.held.wait_for(target);
        model.keep_place(KeptFor::Look, 0, 40);
        model.place.back_to
    };
    assert_eq!(
        kept(2, Some(&layout), None),
        Some((1, 20).into()),
        "the page"
    );
    assert_eq!(kept(2, None, Some(50)), Some((1, 50).into()), "a jump");
    assert_eq!(kept(0, None, None), Some((1, 0).into()), "no layout yet");
    assert_eq!(kept(2, None, None), None, "a page that is not known");
}

#[test]
fn a_jump_keeps_the_first_place_and_a_search_after_it_keeps_the_page_of_the_jump() {
    let mut model = model();
    model
        .pages
        .layouts
        .insert(0, laid_out(&[(0, 10), (10, 20), (20, 30)]));
    assert!(model.keep_place(KeptFor::Jump, 1, 40).back.is_some());
    assert_eq!(model.place.back_to, Some((0, 0).into()));
    model.place.spread.page = 1;
    assert!(model.keep_place(KeptFor::Jump, 1, 60).back.is_none());
    assert_eq!(model.place.back_to, Some((0, 0).into()));
    assert!(model.keep_place(KeptFor::Look, 1, 60).back.is_some());
    assert_eq!(model.place.back_to, Some((0, 10).into()));
    assert_eq!(model.place.kept_for, KeptFor::Look);
    model.place.spread.page = 2;
    assert!(model.keep_place(KeptFor::Jump, 1, 60).back.is_none());
    assert_eq!(model.place.back_to, Some((0, 10).into()));
    assert_eq!(model.place.kept_for, KeptFor::Look);
}

#[test]
fn a_spread_holds_the_offsets_of_its_pages() {
    let mut model = model();
    assert!(!model.spread_holds(0, 5, 2));
    model
        .pages
        .layouts
        .insert(0, laid_out(&[(0, 10), (10, 20), (20, 30)]));
    assert!(model.spread_holds(0, 5, 2));
    assert!(model.spread_holds(0, 19, 2));
    assert!(!model.spread_holds(0, 20, 2));
    assert!(!model.spread_holds(1, 5, 2));
    model.place.spread.page = 1;
    assert!(!model.spread_holds(0, 9, 2));
    assert!(model.spread_holds(0, 30, 2));
    model.place.spread.page = 9;
    assert!(!model.spread_holds(0, 5, 1));
}

#[test]
fn the_kept_place_ends_once_the_spread_shows_it() {
    let mut model = model();
    model.settle_back();
    assert_eq!(model.place.back_to, None);
    model
        .pages
        .layouts
        .insert(0, laid_out(&[(0, 10), (10, 20), (20, 30)]));
    let settled = Some((
        SpreadRef {
            chapter: 0,
            page: 0,
        },
        false,
    ));
    model.place.settled_page = settled;
    model.place.back_to = Some((0, 15).into());
    model.settle_back();
    assert_eq!(model.place.back_to, Some((0, 15).into()));
    assert_eq!(model.place.settled_page, settled);
    let mut geometry = crate::reader::geometry::geometry(1280.0, 694.0, &model.doc.settings, false);
    geometry.scroll = false;
    geometry.pages = 2;
    model.pages.geometry = Some(geometry);
    model.settle_back();
    assert_eq!(model.place.back_to, None);
    assert_eq!(model.place.settled_page, None);
}

#[test]
fn a_place_is_its_page_in_the_book_or_its_percent() {
    let mut model = model();
    let counts = [Some(10), Some(5)];
    assert_eq!(model.place_text(&counts, (1, 50).into(), 42.9), "p. 13");
    assert_eq!(model.place_text(&counts, (1, 5).into(), 42.9), "p. 11");
    assert_eq!(
        model.place_text(&[Some(10), None], (1, 50).into(), 42.9),
        "42%"
    );
    model
        .pages
        .layouts
        .insert(1, laid_out(&[(0, 10), (10, 20)]));
    assert_eq!(model.place_text(&counts, (1, 15).into(), 42.9), "p. 12");
    assert_eq!(
        model.place_text(&[None, Some(2)], (1, 15).into(), 42.9),
        "42%"
    );
}

#[test]
fn the_head_of_the_list_counts_the_matches() {
    let mut find = Find::new();
    find.matches = vec![hit(0, 1)];
    assert_eq!(
        find.count_text(),
        "1 match · in any case, also inside words"
    );
    find.matches = (0..1284).map(|i| hit(0, i)).collect();
    assert_eq!(
        find.count_text(),
        "1,284 matches · in any case, also inside words"
    );
    find.matches.clear();
    assert_eq!(
        find.count_text(),
        "0 matches · in any case, also inside words"
    );
}

#[test]
fn the_field_counts_the_matches_until_one_is_current() {
    let mut find = Find::new();
    find.query = "dorothea".into();
    assert_eq!(find.position_text().as_deref(), Some("No matches"));
    find.matches = vec![hit(0, 1)];
    assert_eq!(find.position_text().as_deref(), Some("1 match"));
    find.matches = (0..4912).map(|i| hit(0, i)).collect();
    assert_eq!(find.position_text().as_deref(), Some("4,912 matches"));
    find.current = Some(61);
    assert_eq!(find.position_text().as_deref(), Some("62 of 4,912"));
}

fn voice(previous: Option<u32>, start: u32) -> NewPlace {
    NewPlace {
        place: (0, start..start + 2),
        previous: previous.map(|start| (0, start..start + 2)),
    }
}

fn looks_from_the_second_page() -> ReaderModel {
    let mut model = model();
    model
        .pages
        .layouts
        .insert(0, laid_out(&[(0, 10), (10, 20), (20, 30)]));
    model.place.spread.page = 1;
    assert!(model.keep_place(KeptFor::Look, 1, 40).back.is_some());
    model
}

#[test]
fn a_kept_place_is_heard_once_the_voice_reads_over_it() {
    let mut model = looks_from_the_second_page();
    for elsewhere in [voice(None, 12), voice(Some(2), 6), voice(Some(14), 16)] {
        model.voice_read_on(&elsewhere);
        model.end_heard_place();
        assert_eq!(model.place.back_to, Some((0, 10).into()), "{elsewhere:?}");
    }
    model.voice_read_on(&voice(Some(8), 12));
    assert_eq!(
        model.place.back_to,
        Some((0, 10).into()),
        "the page is elsewhere"
    );
    model.end_heard_place();
    assert_eq!(model.place.back_to, None);
    assert!(!model.place.kept_heard);
    for at_the_place in [voice(Some(10), 12), voice(Some(8), 10)] {
        let mut model = looks_from_the_second_page();
        model.voice_read_on(&at_the_place);
        model.end_heard_place();
        assert_eq!(model.place.back_to, None, "{at_the_place:?}");
    }
}

#[test]
fn a_look_from_the_page_that_the_voice_reads_ends_when_the_voice_goes_on() {
    for (sentence, back) in [(12..18, None), (22..28, Some((0, 10)))] {
        let mut model = model();
        model
            .pages
            .layouts
            .insert(0, laid_out(&[(0, 10), (10, 20), (20, 30)]));
        let settings = &model.doc.settings;
        let mut geometry = crate::reader::geometry::geometry(800.0, 694.0, settings, false);
        geometry.pages = 1;
        model.pages.geometry = Some(geometry);
        model.place.spread.page = 1;
        model.listen.open = true;
        model.listen.state = ListenState {
            status: ListenStatus::Playing,
            chapter: 0,
            start: sentence.start,
            end: sentence.end,
            ..ListenState::default()
        };
        model.keep_place(KeptFor::Look, 1, 40);
        assert_eq!(model.place.back_to, Some((0, 10).into()));
        model.end_heard_place();
        assert_eq!(
            model.place.back_to,
            back.map(Spot::from),
            "the voice reads {sentence:?}"
        );
    }
}

#[test]
fn the_voice_turns_the_page_only_if_the_next_spread_has_its_word() {
    let mut model = model();
    model
        .pages
        .layouts
        .insert(0, laid_out(&[(0, 10), (10, 20), (20, 30)]));
    let holds = |model: &mut ReaderModel, chapter: u32, offset: u32| {
        model.next_spread_holds(chapter, offset, &FakeMeasure)
    };
    for (chapter, offset, turns) in [
        (0, 9, false),
        (0, 10, true),
        (0, 19, true),
        (0, 20, false),
        (1, 10, false),
    ] {
        let next = holds(&mut model, chapter, offset);
        assert_eq!(next, turns, "chapter {chapter}, offset {offset}");
    }
    model.doc.settings.view = ryn_api::ReadingView::Scroll;
    assert!(!holds(&mut model, 0, 10), "the view Scroll turns no page");
}

fn column_that_shows_a_page_and_a_half() -> ReaderModel {
    let mut model = model();
    model.doc.settings.view = ryn_api::ReadingView::Scroll;
    model.pages.chapter_heads = vec![0.0, 0.0];
    let item = |offset: u32, y: f32| PlacedImage {
        path: "a.png".into(),
        rect: Rect {
            x: 0.0,
            y,
            width: 10.0,
            height: 30.0,
        },
        offset,
        alt: None,
        link: None,
        in_line: false,
        natural: None,
    };
    let page = |start: u32, end: u32| {
        Arc::new(Page {
            images: vec![item(start, 0.0), item(start + 5, 60.0)],
            start,
            end,
            height: 100.0,
            ..Page::default()
        })
    };
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![page(0, 10), page(10, 20), page(20, 30)],
            complete: true,
        }),
    );
    let mut geometry = crate::reader::geometry::geometry(800.0, 694.0, &model.doc.settings, false);
    geometry.scroll = true;
    geometry.view_height = 150.0;
    model.pages.geometry = Some(geometry);
    model
}

#[test]
fn a_new_jump_ends_a_kept_place_that_shows_beside_the_jump_before() {
    let cases = [
        ((0, 5), (1, 0), None, "both lines show"),
        ((0, 5), (0, 14), Some((0, 5)), "the same jump"),
        (
            (0, 25),
            (1, 0),
            Some((0, 25)),
            "the kept line does not show",
        ),
    ];
    for (kept, to, back, way) in cases {
        let mut model = column_that_shows_a_page_and_a_half();
        model.place.back_to = Some(kept.into());
        model.place.kept_jump = Some((0, 14).into());
        model.go_to(to.0, to.1);
        assert_eq!(model.place.back_to, back.map(Spot::from), "{way}");
    }
}

#[test]
fn in_the_view_scroll_the_lines_in_the_view_hold_an_offset() {
    let mut model = column_that_shows_a_page_and_a_half();
    let geometry = model.pages.geometry.take();
    assert!(!model.spread_holds(0, 5, 1));
    model.pages.geometry = geometry;
    assert!(model.spread_holds(0, 5, 1));
    assert!(model.spread_holds(0, 14, 1));
    assert!(!model.spread_holds(0, 15, 1));
    assert!(!model.spread_holds(0, 20, 1));
    assert!(!model.spread_holds(0, 25, 1));
    assert!(!model.spread_holds(1, 5, 1));
}

#[test]
fn find_of_the_selection_ends_it_and_shows_its_text_first() {
    let mut model = model();
    model.marks.selection = Some(12..30);
    assert_eq!(
        model.find_from_selection(1, 12..30, "the  tide\nturned"),
        FindFromSelection {
            query: "the tide turned".into(),
            at: (1, 12),
        }
    );
    assert_eq!(model.marks.selection, None);
}

#[test]
fn the_status_says_a_match_once_and_waits_for_the_typing() {
    let mut find = Find::new();
    find.query = "parafin".into();
    find.matches = vec![hit(0, 10), hit(1, 20)];
    find.current = Some(0);
    find.contexts.insert(0, context("paraffin store"));
    find.update_status(false);
    assert_eq!(find.status_words(), Some("Match 1 of 2: paraffin store"));
    find.query = "paraffi".into();
    find.contexts.insert(0, context("paraffin store smelled"));
    find.update_status(false);
    assert_eq!(find.status_words(), Some("Match 1 of 2: paraffin store"));
    find.matches = vec![hit(0, 10)];
    find.update_status(true);
    assert_eq!(find.status_words(), Some("Match 1 of 2: paraffin store"));
    find.update_status(false);
    assert_eq!(
        find.status_words(),
        Some("Match 1 of 1: paraffin store smelled")
    );
    assert_eq!(find.spoken_current().as_deref(), Some("Match 1 of 1"));
}

#[test]
fn the_page_without_the_current_match_dims_while_the_list_is_open() {
    let mut find = Find::new();
    find.matches = vec![hit(0, 10), hit(0, 150), hit(1, 20)];
    find.current = Some(1);
    find.list_open = true;
    let spread = [0..100, 100..200];
    assert!(find.dims_page(0, &spread, 0));
    assert!(!find.dims_page(0, &spread, 1));
    assert!(!find.dims_page(1, &spread, 0));
    assert!(!find.dims_page(0, &[200..300, 300..400], 0));
    find.list_open = false;
    assert!(!find.dims_page(0, &spread, 0));
}

#[test]
fn a_text_ends_a_sentence_with_its_stop_before_its_closing_marks() {
    let ends = crate::reader::find::ends_sentence;
    for text in [
        "The end.",
        "Why?",
        "So it goes…",
        "He said “no.”",
        "(Seen.) ",
        "終わり。",
        "満杯です．",
        "「本当？」",
        "（終わり！）",
    ] {
        assert!(ends(text), "{text}");
    }
    for text in [
        "a Kindle does not read comics",
        "v. 2",
        "Note:",
        "one, two,",
    ] {
        assert!(!ends(text), "{text}");
    }
}

#[test]
fn the_context_of_the_matches_before_a_new_search_does_not_show_on_its_matches() {
    let mut model = model();
    model.start_find(None, true);
    let first = request_of(model.begin_find("a", (0, 0))).serial;
    let old: Vec<BookMatch> = (0..40).map(|i| hit(0, i)).collect();
    model.apply_find(reply(old, Some(35), vec![]), first);
    let second = request_of(model.begin_find("ab", (0, 0))).serial;
    let late = model.want_contexts(0..1).remove(0);
    let new: Vec<BookMatch> = (0..40).map(|i| hit(1, i)).collect();
    model.apply_find(reply(new, Some(3), vec!["new"; 32]), second);
    model.apply_contexts(late.rows, vec![context("old"); 32], late.serial);
    assert_eq!(model.find.as_ref().unwrap().contexts[&3].text, "new");
}

#[test]
fn the_list_of_the_search_before_gets_its_context_while_a_new_search_runs() {
    let mut model = model();
    model.start_find(None, true);
    let first = request_of(model.begin_find("a", (0, 0))).serial;
    let matches: Vec<BookMatch> = (0..40).map(|i| hit(0, i)).collect();
    model.apply_find(reply(matches, Some(35), vec![]), first);
    let asked = model.want_contexts(0..1).remove(0);
    model.begin_find("ab", (0, 0));
    model.apply_contexts(asked.rows, vec![context("a"); 32], asked.serial);
    assert_eq!(model.find.as_ref().unwrap().contexts[&3].text, "a");
}

fn typed(model: &mut ReaderModel, text: &str) -> u64 {
    assert!(model.find_changed());
    request_of(model.begin_find(text, (0, 0))).serial
}

#[test]
fn an_answer_after_the_user_closed_the_list_stays_on_the_page() {
    let closes: [fn(&mut ReaderModel); 2] = [
        |model| assert!(model.escape_find()),
        |model| model.find.as_mut().unwrap().list_open = false,
    ];
    for close in closes {
        let mut model = model();
        model.open_find();
        let first = typed(&mut model, "tid");
        model.apply_find(reply(vec![hit(1, 24)], Some(0), vec!["tid"]), first);
        let serial = typed(&mut model, "tide");
        close(&mut model);
        let applied = model.apply_find(reply(vec![hit(1, 24)], Some(0), vec!["tide"]), serial);
        assert_eq!(applied.show, None);
        let find = model.find.as_ref().unwrap();
        assert!(!find.shown);
        assert!(!find.list_open);
        assert_eq!(find.matches.len(), 1);
    }
}

#[test]
fn the_find_key_during_the_first_search_keeps_the_list_and_the_page() {
    let mut model = model();
    model.open_find();
    let serial = typed(&mut model, "tide");
    assert!(!model.open_find());
    let applied = model.apply_find(reply(vec![hit(1, 24)], Some(0), vec!["tide"]), serial);
    assert_eq!(applied.show, None);
    assert!(model.find.as_ref().unwrap().list_open);
}

fn found_then_typed(model: &mut ReaderModel) -> u64 {
    model.open_find();
    let first = typed(model, "tid");
    let matches = vec![hit(0, 4), hit(1, 9)];
    model.apply_find(reply(matches, Some(0), vec!["tid", "tid"]), first);
    typed(model, "tide")
}

#[test]
fn a_match_that_the_user_chose_stays_when_the_answer_of_a_newer_letter_comes() {
    let mut model = model();
    let serial = found_then_typed(&mut model);
    assert_eq!(model.show_match(1), Some((1, 9)));
    let applied = model.apply_find(reply(vec![hit(0, 4)], Some(0), vec!["tide"]), serial);
    assert_eq!(applied.show, None);
}

#[test]
fn return_before_the_answer_of_the_last_letter_shows_its_match() {
    let mut model = model();
    let serial = found_then_typed(&mut model);
    let next = model.step_match(true).unwrap();
    model.show_match(next);
    let applied = model.apply_find(reply(vec![hit(1, 24)], Some(0), vec!["tide"]), serial);
    assert_eq!(applied.show, Some((1, 24)));
    type Then = fn(&mut ReaderModel);
    let thens: [(Then, &str); 2] = [
        (|model| assert!(model.find_changed()), "another letter"),
        (|model| assert!(!model.open_find()), "the Find key"),
    ];
    for (then, way) in thens {
        let mut model = self::model();
        let serial = found_then_typed(&mut model);
        model.step_match(true);
        then(&mut model);
        let applied = model.apply_find(reply(vec![hit(1, 24)], Some(0), vec!["tide"]), serial);
        assert_eq!(applied.show, None, "{way}");
    }
}

#[test]
fn a_page_marks_the_matches_that_have_a_part_on_it() {
    let mut find = Find::new();
    find.matches = vec![hit(0, 6), hit(0, 8), hit(0, 12), hit(0, 20), hit(1, 12)];
    let marked: Vec<usize> = find.in_range(0, 10, 20).map(|(at, _)| at).collect();
    assert_eq!(marked, [1, 2], "a match has 4 characters");
}

#[test]
fn a_failure_of_the_texts_of_the_matches_is_said_once() {
    let mut model = model();
    model.start_find(None, true);
    let serial = request_of(model.begin_find("a", (0, 0))).serial;
    let matches: Vec<BookMatch> = (0..80).map(|i| hit(0, i)).collect();
    model.apply_find(reply(matches.clone(), None, vec![]), serial);
    assert!(model.contexts_failed(0..32, serial));
    assert!(!model.contexts_failed(32..64, serial), "the same fault");
    model.apply_contexts(64..80, vec![context("a"); 16], serial);
    assert!(model.contexts_failed(0..32, serial), "a new fault");

    let next = request_of(model.begin_find("ab", (0, 0))).serial;
    model.apply_find(reply(matches, None, vec![]), next);
    assert!(!model.contexts_failed(0..32, serial), "of the old search");
    assert!(model.find.as_ref().unwrap().failed.is_empty());
    assert!(model.contexts_failed(0..32, next), "a new search");
}

struct Library;

impl PartialBackend for Library {
    fn search_book(&self, _: &LibraryId, _: BookId, query: &str) -> ApiResult<BookSearch> {
        Ok(BookSearch {
            query: query.into(),
            matches: (0..80).map(|i| hit(0, i * 10)).collect(),
        })
    }

    fn match_contexts(
        &self,
        _: &LibraryId,
        _: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        let text = |m: &BookMatch| context(&format!("the words at {}", m.start));
        Ok(matches.iter().map(text).collect())
    }
}

#[test]
fn an_answer_brings_the_text_of_the_first_match_from_the_reading_place() {
    let mut model = model();
    model.start_find(None, true);
    let request = request_of(model.begin_find("tide", (0, 395)));
    let reply = run_find(&Library, &request).unwrap();
    model.apply_find(reply, request.serial);
    let find = model.find.as_ref().unwrap();
    assert_eq!(find.current, Some(40));
    assert_eq!(find.contexts[&40].text, "the words at 400");
}
