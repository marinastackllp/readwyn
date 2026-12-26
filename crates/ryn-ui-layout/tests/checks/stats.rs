use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::state::Screen;
use ryn_view::stats::TopOrder;

fn entry(name: &str, hours: u64, books: u32) -> TopEntry {
    TopEntry {
        key: name.into(),
        name: name.into(),
        seconds: hours * 3600,
        books,
        libraries: Vec::new(),
    }
}

fn stats() -> ReadingStats {
    let first = Day::new(2026, 10, 1);
    let row = row(
        1,
        &"A Long Title of a Finished Book ".repeat(3),
        &["George Eliot"],
    );
    ReadingStats {
        range: StatsRange::Month,
        first,
        last: Day::new(2026, 10, 31),
        previous: Some(Day::new(2026, 9, 30)),
        next: None,
        today: Day::new(2026, 10, 22),
        elapsed_days: 22,
        seconds: 21 * 3600,
        undated_seconds: 0,
        bars: (0..31)
            .map(|i| StatsBar {
                first: first.plus(i),
                seconds: (i as u64 % 5) * 900,
            })
            .collect(),
        finished: vec![FinishedBook {
            library: LibraryId("home".into()),
            row,
            finished: Day::new(2026, 10, 3),
            rating: Some(18),
            pages: None,
        }],
        finished_count: 1,
        finished_before: Some(0),
        pages: 880,
        paged_books: 1,
        words: 316_000,
        counted_books: 1,
        current_streak: 7,
        longest_streak: Some(Streak {
            days: 11,
            first,
            last: Day::new(2026, 10, 11),
        }),
        words_per_minute: Some(284),
        by_hour: (0..24).map(|h| h * 60).collect(),
        by_weekday: vec![1, 2, 3, 4, 5, 6, 7],
        total_seconds: 21 * 3600,
        average_seconds: Some(21 * 3600 / 22),
        busiest_hour: Some(23),
        busiest_weekday: Some(6),
        authors: TopLists {
            by_time: vec![entry(
                "An Author with a Name Much Too Long for Its Column of the Top List",
                9,
                1,
            )],
            by_books: vec![entry("George Eliot", 9, 1)],
        },
        genres: TopLists {
            by_time: vec![entry("Literary fiction", 9, 1)],
            by_books: vec![],
        },
        series: TopLists::default(),
        average_rating: Some(4.5),
        rated_books: 1,
        review_years: vec![2025],
        finished_libraries: Vec::new(),
    }
}

fn review() -> YearReview {
    YearReview {
        year: 2025,
        shelf: Vec::new(),
        authors: None,
        cards: vec![
            ReviewCard::Totals {
                seconds: 200 * 3600,
                finished: 30,
                pages: 9000,
                covers: Vec::new(),
            },
            ReviewCard::LongestStreak {
                streak: Streak {
                    days: 40,
                    first: Day::new(2025, 3, 1),
                    last: Day::new(2025, 4, 9),
                },
            },
            ReviewCard::Summary {
                seconds: 200 * 3600,
                finished: 30,
                pages: 9000,
                longest_streak: Some(40),
                top_author: Some("An Author with a Very Long Name Indeed".into()),
                top_genre: Some("Historical fiction".into()),
                covers: Vec::new(),
            },
        ],
    }
}

fn fake() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.libraries.push(library("kids", "Kids"));
    fake.stats = Some(stats());
    fake.review = Some(review());
    fake
}

#[test]
fn stats_is_a_place_of_the_sidebar_and_its_sections_stay_in_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake(), Appearance::default(), 960., 640.);
    let item = bounds(vcx, "nav-stats");
    let notebook = bounds(vcx, "nav-notebook");
    assert!(item.top() > notebook.top(), "after Notebook");
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    let page = bounds(vcx, "stats-page");
    for name in [
        "stats-nav",
        "stats-time",
        "stats-figures",
        "stats-finished",
        "stats-when",
        "stats-tops",
        "stats-years",
    ] {
        let part = bounds(vcx, name);
        assert!(
            part.right() <= page.right() + gpui::px(0.5),
            "{name}: {part:?} in {page:?}"
        );
        assert!(part.left() >= page.left(), "{name}: {part:?} in {page:?}");
    }
    let tops = bounds(vcx, "stats-tops");
    let three = f(tops.size.width);
    assert!(three > 0.);
}

#[test]
fn the_range_and_the_scope_change_the_query() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let queries = fake.stats_queries.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.step_stats(false, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.choose_stats_range(StatsRange::Week, cx)
    });
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.set_stats_scope(true, cx));
    settle(vcx);
    let queries = queries.lock().unwrap().clone();
    assert_eq!(
        queries[0].scope,
        StatsScope::Library(LibraryId("home".into()))
    );
    assert_eq!(
        (queries[0].range, queries[0].day),
        (StatsRange::Month, None)
    );
    assert_eq!(
        queries[1].day,
        Some(Day::new(2026, 9, 30)),
        "the month before"
    );
    assert_eq!(queries[2].range, StatsRange::Week);
    assert_eq!(queries.last().unwrap().scope, StatsScope::All);
}

#[test]
fn today_goes_back_to_the_range_of_today() {
    let mut cx = TestAppContext::single();
    let mut fake = fake();
    let mut past = stats();
    past.range = StatsRange::Week;
    past.first = Day::new(2024, 12, 30);
    past.last = Day::new(2025, 1, 5);
    fake.stats = Some(past);
    let queries = fake.stats_queries.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.stats.day = Some(Day::new(2024, 12, 30));
        v.go(Screen::Stats, cx)
    });
    settle(vcx);
    let nav = bounds(vcx, "stats-nav");
    let today = bounds(vcx, "stats-today");
    assert!(
        today.top() >= nav.top() && today.bottom() <= nav.bottom(),
        "{today:?} in {nav:?}"
    );
    update(&view, vcx, |v, _, cx| v.stats_today(cx));
    settle(vcx);
    let last = queries.lock().unwrap().last().cloned();
    assert_eq!(last.map(|q| q.day), Some(None), "the range of today");
}

#[test]
fn a_guest_device_has_no_stats() {
    let mut cx = TestAppContext::single();
    let mut fake = fake();
    fake.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Connected,
        name: "Sid’s iMac".into(),
        level: Some(Level::Guest),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
        guest_sees: Default::default(),
    };
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert!(view.update(vcx, |v, _| !v.state.shows_stats()));
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    assert!(view.update(vcx, |v, _| v.state.screen != Screen::Stats));
}

fn another_mac(level: Level) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Connected,
        name: "Sid’s iMac".into(),
        level: Some(level),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
        guest_sees: Default::default(),
    }
}

#[test]
fn stats_counts_again_for_another_library() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let queries = fake.stats_queries.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("kids".into()), cx)
    });
    settle(vcx);
    let last = queries.lock().unwrap().last().unwrap().clone();
    assert_eq!(last.scope, StatsScope::Library(LibraryId("kids".into())));
    assert!(view.update(vcx, |v, _| v.state.screen == Screen::Stats));
}

#[test]
fn a_failed_count_of_another_library_shows_no_figures() {
    let mut cx = TestAppContext::single();
    let fake = stats_fake();
    let fails = fake.stats_fail.clone();
    let (view, vcx) = open_stats_of(&mut cx, fake, 800.);
    let figures = |vcx: &mut VisualTestContext| said(vcx).iter().any(|s| s.contains("hours read"));
    assert!(figures(vcx));
    *fails.lock().unwrap() = true;
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("kids".into()), cx)
    });
    settle(vcx);
    assert!(!figures(vcx), "{:?}", said(vcx));
    assert!(view.read_with(vcx, |v, _| v.state.notices.message.is_some()));
}

#[test]
fn a_control_that_goes_with_the_figures_gives_the_focus_to_the_range() {
    for (start, after) in [
        ("Previous month", "Month"),
        ("1. Frank Herbert", "Month"),
        ("2025 in books", "Month"),
        ("Notebook", "Notebook"),
    ] {
        let mut cx = TestAppContext::single();
        let fake = stats_fake();
        let fails = fake.stats_fail.clone();
        let (view, vcx) = open_stats_of(&mut cx, fake, 800.);
        assert!(tab_to(vcx, start, 80), "Tab reaches {start}");
        *fails.lock().unwrap() = true;
        press(vcx, &shortcut("cmd-2"));
        settle(vcx);
        assert!(view.read_with(vcx, |v, _| v.state.stats.stats.is_none()));
        let now = focused(vcx).map(|(_, n)| n).unwrap_or_default();
        assert!(now.starts_with(after), "{start}: {now}");
    }
}

#[test]
fn a_click_on_a_blank_part_of_stats_leaves_the_focus_on_the_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    click_on(vcx, "stats-time");
    vcx.dispatch_action(ryn_ui::menus::GoHealth);
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.screen == Screen::Health));
    press(vcx, &shortcut("cmd-2"));
    let current = view.read_with(vcx, |v, _| v.state.library.current.clone());
    assert_eq!(current, Some(LibraryId("kids".into())));
}

#[test]
fn all_libraries_list_and_open_the_years_of_the_current_library() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let queries = fake.stats_queries.clone();
    let scopes = fake.story_scopes.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.set_stats_scope(true, cx));
    settle(vcx);
    let last = queries.lock().unwrap().last().unwrap().clone();
    assert_eq!(last.scope, StatsScope::All);
    assert_eq!(last.years_of, Some(LibraryId("home".into())));
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    assert_eq!(
        *scopes.lock().unwrap(),
        [StatsScope::Library(LibraryId("home".into()))]
    );
}

#[test]
fn the_card_of_the_year_follows_the_current_library() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    *fake.card.lock().unwrap() = Some(season_card(2026, false));
    let card = fake.card.clone();
    let asked = fake.card_libraries.clone();
    let closed = fake.closed_cards.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert_eq!(
        asked.lock().unwrap().last(),
        Some(&LibraryId("home".into()))
    );
    assert!(view.update(vcx, |v, _| v.state.stats.shown_card().is_some()));
    *card.lock().unwrap() = None;
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("kids".into()), cx)
    });
    settle(vcx);
    assert_eq!(
        asked.lock().unwrap().last(),
        Some(&LibraryId("kids".into()))
    );
    assert!(view.update(vcx, |v, _| v.state.stats.card.is_none()));
    *card.lock().unwrap() = Some(season_card(2026, false));
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("home".into()), cx)
    });
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.close_review_card(cx));
    settle(vcx);
    assert_eq!(*closed.lock().unwrap(), [(LibraryId("home".into()), 2026)]);
}

#[test]
fn stats_counts_again_for_another_mac_and_a_guest_mac_leaves_it() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let queries = fake.stats_queries.clone();
    let next = fake.next_connection.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    let before = queries.lock().unwrap().len();
    *next.lock().unwrap() = Some(another_mac(Level::Reading));
    update(&view, vcx, |v, _, cx| v.reload_libraries(cx));
    settle(vcx);
    assert!(queries.lock().unwrap().len() > before, "a new count");
    assert!(view.update(vcx, |v, _| v.state.screen == Screen::Stats));
    let before = queries.lock().unwrap().len();
    *next.lock().unwrap() = Some(another_mac(Level::Guest));
    update(&view, vcx, |v, _, cx| v.reload_libraries(cx));
    settle(vcx);
    assert!(view.update(vcx, |v, _| v.state.screen == Screen::Library));
    assert_eq!(
        queries.lock().unwrap().len(),
        before,
        "no count for a Guest"
    );
}

#[test]
fn the_story_moves_with_the_keys_and_escape_closes_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    let card = bounds(vcx, "story-card-body");
    assert_eq!((f(card.size.width), f(card.size.height)), (420., 640.));
    let index = |vcx: &mut gpui::VisualTestContext| {
        view.update(vcx, |v, _| v.state.stats.story.as_ref().map(|s| s.index))
    };
    vcx.simulate_keystrokes("right");
    settle(vcx);
    assert_eq!(index(vcx), Some(1));
    vcx.simulate_keystrokes("space");
    settle(vcx);
    assert_eq!(index(vcx), Some(1));
    assert!(!story_playing(&view, vcx), "Space pauses the story");
    vcx.simulate_keystrokes("space");
    settle(vcx);
    assert!(story_playing(&view, vcx), "Space plays the story");
    vcx.simulate_keystrokes("down");
    settle(vcx);
    assert_eq!(index(vcx), Some(2));
    to_last(&view, vcx);
    let last = view.update(vcx, |v, _| {
        v.state.stats.story.as_ref().map_or(0, |s| s.count() - 1)
    });
    assert_eq!(index(vcx), Some(last));
    assert!(vcx.debug_bounds("story-save").is_some(), "the last card");
    vcx.simulate_keystrokes("right");
    settle(vcx);
    assert_eq!(index(vcx), Some(last), "no card after the last");
    vcx.simulate_keystrokes("left");
    settle(vcx);
    assert_eq!(index(vcx), Some(last - 1));
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert_eq!(index(vcx), None);
    assert!(vcx.debug_bounds("sidebar").is_some());
}

#[test]
fn the_image_of_the_story_shows_an_error_if_its_save_chooser_does_not_open() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    to_last(&view, vcx);
    click_on(vcx, "story-save");
    vcx.simulate_new_path_failure("no portal");
    settle(vcx);
    let shown = view.read_with(vcx, |v, _| {
        let notices = &v.state.notices;
        (notices.message.clone(), notices.is_error)
    });
    let failed = ryn_text::text!("window-chooser-failed").to_owned();
    assert_eq!(shown, (Some(failed), true));
}

#[test]
fn a_low_window_keeps_the_last_card_its_button_and_its_keys_inside() {
    let mut cx = TestAppContext::single();
    let mut fake = fake();
    for card in fake.review.iter_mut().flat_map(|r| r.cards.iter_mut()) {
        if let ReviewCard::Summary {
            top_author,
            top_genre,
            ..
        } = card
        {
            *top_author = Some("Eliot".into());
            *top_genre = Some("Poetry".into());
        }
    }
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 720.);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    to_last(&view, vcx);
    let last = view.update(vcx, |v, _| {
        v.state.stats.story.as_ref().is_some_and(|s| s.is_last())
    });
    assert!(last, "the summary shows");
    let card = bounds(vcx, "story-card-body");
    assert!(f(card.size.height) < 640., "a lower card: {card:?}");
    assert_eq!(f(card.size.width), 420.);
    let keys = bounds(vcx, "story-keys");
    assert!(f(keys.bottom()) <= 720., "the line of keys shows: {keys:?}");
    for name in ["story-copy", "story-save"] {
        let button = bounds(vcx, name);
        assert!(
            f(button.bottom()) <= f(keys.top()),
            "{button:?} over {keys:?}"
        );
        assert!(
            f(button.top()) >= f(card.bottom()),
            "{button:?} under {card:?}"
        );
    }
}

fn review_books(count: u64) -> Vec<ReviewBook> {
    (1..=count)
        .map(|i| ReviewBook {
            library: LibraryId("home".into()),
            book: BookId(i),
            title: format!("Book {i}"),
            authors: vec!["An Author".into()],
            cover: None,
            finished: None,
        })
        .collect()
}

fn to_last(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let count = view.update(vcx, |v, _| {
        v.state.stats.story.as_ref().map_or(0, |s| s.count())
    });
    let index = view.update(vcx, |v, _| {
        v.state.stats.story.as_ref().map_or(0, |s| s.index)
    });
    for _ in index + 1..count {
        vcx.simulate_keystrokes("right");
        settle(vcx);
    }
}

fn show_card(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    is: fn(&ryn_view::stats::StoryCard<'_>) -> bool,
) {
    update(view, vcx, |v, _, cx| {
        if let Some(story) = v.state.stats.story.as_mut() {
            story.index = story.cards().iter().position(is).expect("the card");
        }
        cx.notify();
    });
    settle(vcx);
}

fn open_last_card(
    cx: &mut TestAppContext,
    fake: Fake,
    window_h: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., window_h);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    to_last(&view, vcx);
    (view, vcx)
}

const FIGURE_LABELS: [&str; 6] = [
    "story-figure-label-0",
    "story-figure-label-1",
    "story-figure-label-2",
    "story-figure-label-3",
    "story-figure-label-4",
    "story-figure-label-5",
];

fn space_over_and_under_the_summary_grid(vcx: &mut VisualTestContext) -> (f32, f32) {
    let grid = bounds(vcx, "story-summary-covers");
    let labels = FIGURE_LABELS
        .iter()
        .filter_map(|label| vcx.debug_bounds(label))
        .map(|b| f(b.bottom()))
        .fold(f32::MIN, f32::max);
    let mark = bounds(vcx, "story-mark");
    (f(grid.top()) - labels, f(mark.top()) - f(grid.bottom()))
}

/// The names are short, so that each figure has one line at 0.6 em a letter.
fn fake_summary(covers: u64) -> Fake {
    let mut fake = fake();
    if let Some(ReviewCard::Summary {
        covers: books,
        top_author,
        top_genre,
        ..
    }) = fake.review.as_mut().and_then(|r| r.cards.last_mut())
    {
        *top_author = Some("Ann Patchett".into());
        *top_genre = Some("Fantasy".into());
        *books = review_books(covers);
    }
    fake
}

#[test]
fn twenty_seven_covers_fit_the_summary_card_at_640_and_at_480() {
    for (window_h, card_h) in [(800., 640.), (600., 480.)] {
        let mut cx = TestAppContext::single();
        let (_view, vcx) = open_last_card(&mut cx, fake_summary(30), window_h);
        let card = bounds(vcx, "story-card-body");
        assert_eq!(
            (f(card.size.width), f(card.size.height)),
            (420., card_h),
            "the card does not grow in a window of {window_h}"
        );
        let grid = bounds(vcx, "story-summary-covers");
        assert!(f(grid.size.height) > 0., "{grid:?}");
        let under = f(card.bottom()) - f(grid.bottom());
        assert!(
            under >= 14. + 20. + 14. + 16. + 30. - 0.5,
            "{grid:?} in {card:?}"
        );
        let (over, under) = space_over_and_under_the_summary_grid(vcx);
        assert!((over - under).abs() <= 1., "{over} over, {under} under");
        assert!(f(grid.left()) >= f(card.left()) + 32., "{grid:?}");
        assert!(f(grid.right()) <= f(card.right()) - 32., "{grid:?}");
        let (left, right) = (
            f(grid.left()) - f(card.left()),
            f(card.right()) - f(grid.right()),
        );
        assert!((left - right).abs() <= 0.5, "centred: {grid:?} in {card:?}");
        let cover_w = f(grid.size.width) / (9. + 8. / 8.);
        let rows = 3. * 1.5 * cover_w + 2. * cover_w / 8.;
        assert!((f(grid.size.height) - rows).abs() <= 0.5, "{grid:?}");
    }
}

#[test]
fn the_summary_grid_is_centred_between_the_figures_and_the_mark() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_last_card(&mut cx, fake_summary(9), 800.);
    let (over, under) = space_over_and_under_the_summary_grid(vcx);
    assert!(over > 14., "the grid leaves its room at the bottom: {over}");
    assert!((over - under).abs() <= 1., "{over} over, {under} under");
    let card = bounds(vcx, "story-card-body");
    let grid = bounds(vcx, "story-summary-covers");
    let (left, right) = (
        f(grid.left()) - f(card.left()),
        f(card.right()) - f(grid.right()),
    );
    assert!((left - right).abs() <= 0.5, "centred: {grid:?} in {card:?}");
}

#[test]
fn the_grid_of_the_top_author_sits_at_the_left_and_at_the_bottom() {
    let mut cx = TestAppContext::single();
    let mut fake = fake();
    if let Some(review) = fake.review.as_mut() {
        review.cards.insert(
            0,
            ReviewCard::TopAuthor {
                name: "Ann Patchett".into(),
                seconds: 40 * 3600,
                books: 5,
                covers: review_books(5),
            },
        );
    }
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    show_card(&view, vcx, |c| {
        matches!(
            c,
            ryn_view::stats::StoryCard::Review(ReviewCard::TopAuthor { .. })
        )
    });
    let grid = bounds(vcx, "story-grid-covers");
    let place = bounds(vcx, "story-card-place");
    assert!(f(grid.size.height) > 0., "{grid:?}");
    assert_eq!(
        f(grid.left()),
        f(place.left()),
        "the left edge of the words"
    );
    assert!(
        (f(place.top()) - f(grid.bottom()) - 14.).abs() <= 0.5,
        "the bottom of the room: {grid:?} over {place:?}"
    );
}

#[test]
fn the_last_card_offers_copy_image_and_save_as_image() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    assert!(vcx.debug_bounds("story-copy").is_none(), "not on card 1");
    to_last(&view, vcx);
    let copy = bounds(vcx, "story-copy");
    let save = bounds(vcx, "story-save");
    let card = bounds(vcx, "story-card-body");
    let keys = bounds(vcx, "story-keys");
    assert_eq!(f(copy.top()), f(save.top()), "one row: {copy:?} {save:?}");
    assert_eq!(f(save.left()) - f(copy.right()), 8., "the gap of the row");
    assert_eq!(
        f(copy.top()) - f(card.bottom()),
        18.,
        "18 px under the card"
    );
    assert_eq!(f(keys.top()) - f(copy.bottom()), 18., "18 px over the keys");
    let middle = (f(copy.left()) + f(save.right())) / 2.;
    let card_middle = (f(card.left()) + f(card.right())) / 2.;
    assert!((middle - card_middle).abs() < 0.5, "the row is centred");
}

#[test]
fn a_long_top_genre_and_author_wrap_on_the_summary_card() {
    const VALUES: [&str; 6] = [
        "story-figure-0",
        "story-figure-1",
        "story-figure-2",
        "story-figure-3",
        "story-figure-4",
        "story-figure-5",
    ];
    const LABELS: [&str; 6] = FIGURE_LABELS;
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    to_last(&view, vcx);
    let short = bounds(vcx, VALUES[1]);
    assert_eq!(f(short.size.height), 28., "\"30\" is one line: {short:?}");
    for i in [4, 5] {
        let value = bounds(vcx, VALUES[i]);
        let label = bounds(vcx, LABELS[i]);
        let height = f(value.size.height);
        assert!(
            height >= 56. && height % 28. == 0.,
            "figure {i} wraps to whole lines: {value:?}"
        );
        assert_eq!(f(label.top()), f(value.bottom()), "label {i} under it");
    }
    let card = bounds(vcx, "story-card-body");
    let column = (420. - 2. * 32. - 18.) / 2.;
    for i in [4, 5] {
        let value = bounds(vcx, VALUES[i]);
        assert!(f(value.size.width) <= column + 0.5, "{value:?}");
        assert!(f(value.right()) <= f(card.right()) - 32. + 0.5, "{value:?}");
    }
}

#[test]
fn copy_image_puts_the_png_of_the_summary_on_the_clipboard() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    to_last(&view, vcx);
    let copy = bounds(vcx, "story-copy");
    vcx.simulate_click(copy.center(), gpui::Modifiers::none());
    settle(vcx);
    let item = vcx
        .read_from_clipboard()
        .expect("the clipboard holds an item");
    let image = item
        .entries()
        .iter()
        .find_map(|entry| match entry {
            gpui::ClipboardEntry::Image(image) => Some(image.clone()),
            _ => None,
        })
        .expect("the item is an image");
    assert_eq!(image.format, gpui::ImageFormat::Png);
    let png = image::load_from_memory(&image.bytes).expect("a PNG");
    assert_eq!((png.width(), png.height()), (840, 1280));
    let toast = view.update(vcx, |v, _| v.state.notices.message.clone());
    assert_eq!(toast.as_deref(), Some("Copied the image."));
}

fn story_index(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<usize> {
    view.update(vcx, |v, _| v.state.stats.story.as_ref().map(|s| s.index))
}

fn story_playing(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    view.update(vcx, |v, _| {
        v.state.stats.story.as_ref().is_some_and(|s| s.play.playing)
    })
}

fn wait(vcx: &mut VisualTestContext, ms: u64) {
    vcx.executor()
        .advance_clock(std::time::Duration::from_millis(ms));
    settle(vcx);
}

#[test]
fn the_story_plays_by_itself_and_a_pause_stops_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    wait(vcx, 5_900);
    assert_eq!(
        story_index(&view, vcx),
        Some(0),
        "a framing card shows for 6 seconds"
    );
    wait(vcx, 200);
    assert_eq!(
        story_index(&view, vcx),
        Some(1),
        "after 6 seconds, the next card shows"
    );
    wait(vcx, 9_700);
    assert_eq!(
        story_index(&view, vcx),
        Some(1),
        "a card of figures shows for 10 seconds"
    );

    vcx.simulate_keystrokes("p");
    settle(vcx);
    assert!(!story_playing(&view, vcx), "P pauses the story");
    wait(vcx, 30_000);
    assert_eq!(
        story_index(&view, vcx),
        Some(1),
        "a paused story stays on its card"
    );

    vcx.simulate_keystrokes("p");
    settle(vcx);
    wait(vcx, 400);
    assert_eq!(story_index(&view, vcx), Some(2));
    wait(vcx, 60_000);
    assert_eq!(story_index(&view, vcx), Some(6), "the last card stays");
}

#[test]
fn the_controls_of_the_story_sit_over_the_card_and_press_with_their_keys() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    let card = bounds(vcx, "story-card-body");
    let play = bounds(vcx, "story-play");
    let pill = bounds(vcx, "story-pill");
    assert_eq!((f(play.size.width), f(play.size.height)), (28., 28.));
    assert_eq!(f(play.top()) - f(card.top()), 45., "{play:?} in {card:?}");
    assert_eq!(
        f(card.right()) - f(pill.right()),
        26.,
        "{pill:?} in {card:?}"
    );
    assert_eq!(
        f(pill.left()) - f(play.right()),
        4.,
        "pause stands left of the pill"
    );
    assert_eq!(
        (f(pill.size.width), f(pill.size.height)),
        (36., 28.),
        "the pill is closed at first"
    );
    let song = node_named(vcx, Role::Group, "Music: Bluebonnet by Kistol");
    assert!(song.is_some(), "a screen reader hears the song");
    assert!(
        vcx.debug_bounds("story-pill-muted").is_none(),
        "the closed pill shows the bars while the music plays"
    );
    vcx.simulate_keystrokes("m");
    settle(vcx);
    assert!(
        vcx.debug_bounds("story-pill-muted").is_some(),
        "the closed pill shows the sound off while the music is muted"
    );
    vcx.simulate_keystrokes("m");
    settle(vcx);

    vcx.simulate_mouse_move(pill.center(), None, gpui::Modifiers::none());
    settle(vcx);
    wait(vcx, 400);
    let open = bounds(vcx, "story-pill");
    assert!(f(open.size.width) > 100., "the pill opens: {open:?}");
    assert_eq!(
        f(card.right()) - f(open.right()),
        26.,
        "it opens to the left"
    );
    let music = bounds(vcx, "story-music");
    assert!(
        f(music.right()) <= f(open.right()) && f(music.left()) >= f(open.left()),
        "the button of mute is in the open pill: {music:?} in {open:?}"
    );
    vcx.simulate_click(music.center(), gpui::Modifiers::none());
    settle(vcx);
    assert!(
        view.update(vcx, |_, cx| ryn_ui::theme::appearance(cx).story_muted),
        "the button of the pill mutes the music"
    );
    vcx.simulate_keystrokes("m");
    settle(vcx);
    vcx.simulate_mouse_move(card.center(), None, gpui::Modifiers::none());
    settle(vcx);
    wait(vcx, 400);
    assert_eq!(
        f(bounds(vcx, "story-pill").size.width),
        36.,
        "the pill closes"
    );

    let pause = node_named(vcx, Role::Button, "Pause").expect("a button Pause");
    assert_eq!(pause.keyboard_shortcut(), Some("P"));
    let mute = node_named(vcx, Role::Button, "Mute the music").expect("a button for the music");
    assert_eq!(mute.keyboard_shortcut(), Some("M"));

    vcx.simulate_click(play.center(), gpui::Modifiers::none());
    settle(vcx);
    assert!(
        !story_playing(&view, vcx),
        "a click on Pause pauses the story"
    );
    assert_eq!(
        story_index(&view, vcx),
        Some(0),
        "and does not turn the card"
    );
    assert!(
        view.update(vcx, |v, _| !v
            .state
            .stats
            .story
            .as_ref()
            .is_some_and(|s| s.play.held)),
        "and does not hold the story"
    );
    assert!(node_named(vcx, Role::Button, "Play").is_some());

    vcx.simulate_keystrokes("m");
    settle(vcx);
    assert!(
        view.update(vcx, |_, cx| ryn_ui::theme::appearance(cx).story_muted),
        "M mutes the music, and the app remembers it"
    );
    assert!(node_named(vcx, Role::Button, "Turn on the music").is_some());

    let count = view.update(vcx, |v, _| {
        v.state.stats.story.as_ref().map_or(0, |s| s.count())
    });
    for _ in 1..count {
        vcx.simulate_keystrokes("right");
        settle(vcx);
    }
    assert_eq!(story_index(&view, vcx), Some(count - 1), "the last card");
    assert!(
        node_named(vcx, Role::Button, "Play").is_none(),
        "no pause on the last card"
    );
    assert!(
        node_named(vcx, Role::Button, "Turn on the music").is_some(),
        "the pill on the last card"
    );
}

#[test]
fn a_press_on_the_card_holds_the_story() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    let card = bounds(vcx, "story-card-body");
    let at = card.center();
    vcx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(vcx);
    wait(vcx, 20_000);
    assert_eq!(
        story_index(&view, vcx),
        Some(0),
        "a held story does not move"
    );
    vcx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(
        story_index(&view, vcx),
        Some(0),
        "a long press only held the story"
    );
    vcx.simulate_click(at, gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(story_index(&view, vcx), Some(1), "a click turns the card");
}

#[test]
fn the_card_of_the_library_closes_for_the_season() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    *fake.card.lock().unwrap() = Some(ReviewTeaser {
        year: 2025,
        seconds: 214 * 3600,
        finished: 38,
        top_author: Some("Kazuo Ishiguro".into()),
        closed: false,
        covers: Vec::new(),
    });
    let closed = fake.closed_cards.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let card = bounds(vcx, "review-card");
    let body = bounds(vcx, "library-body");
    assert!(card.right() <= body.right());
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    assert_eq!(*closed.lock().unwrap(), [(LibraryId("home".into()), 2025)]);
    update(&view, vcx, |v, _, cx| v.close_story(cx));
    settle(vcx);
    assert!(view.update(vcx, |v, _| v.state.stats.shown_card().is_none()));
}

#[test]
fn the_card_of_the_library_follows_the_day() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let card = fake.card.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert!(view.update(vcx, |v, _| v.state.stats.card.is_none()));
    *card.lock().unwrap() = Some(ReviewTeaser {
        year: 2026,
        seconds: 3600,
        finished: 1,
        top_author: None,
        closed: false,
        covers: Vec::new(),
    });
    vcx.executor()
        .advance_clock(ryn_ui::window::REVIEW_CARD_CHECK);
    settle(vcx);
    assert!(view.update(vcx, |v, _| v.state.stats.card.is_some()));
    *card.lock().unwrap() = None;
    vcx.deactivate_window();
    settle(vcx);
    vcx.update(|window, _| window.activate_window());
    settle(vcx);
    assert!(view.update(vcx, |v, _| v.state.stats.card.is_none()));
}

pub fn season_card(year: i32, closed: bool) -> ReviewTeaser {
    ReviewTeaser {
        year,
        seconds: 214 * 3600,
        finished: 38,
        top_author: None,
        closed,
        covers: Vec::new(),
    }
}

#[test]
fn in_december_the_sidebar_has_the_row_of_the_year_over_the_device_card() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    *fake.card.lock().unwrap() = Some(season_card(2026, false));
    let closed = fake.closed_cards.clone();
    let scopes = fake.story_scopes.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let row = bounds(vcx, "nav-year-review");
    let stats = bounds(vcx, "nav-stats");
    let device = bounds(vcx, "no-device-card");
    assert!(row.top() > stats.bottom(), "{row:?} under {stats:?}");
    assert!(row.bottom() <= device.top(), "{row:?} over {device:?}");
    assert!(
        f(device.top() - row.bottom()) <= 12.,
        "{row:?} just over {device:?}"
    );
    assert!(f(row.size.height) >= 56.0, "{row:?}");
    let nodes = tree(vcx);
    let (_, button) = find_with_id(&nodes, Role::Button, "Your 2026 in books")
        .unwrap_or_else(|| panic!("no row in {:?}", names_of(&nodes, Role::Button)));
    assert!(
        button
            .description()
            .is_some_and(|d| d.starts_with("38 books finished.")),
        "{:?}",
        button.description()
    );
    assert!(tab_to(vcx, "Your 2026 in books", 80), "a Tab stop");

    click_on(vcx, "nav-year-review");
    settle(vcx);
    let story = view.read_with(vcx, |v, _| v.state.stats.story.as_ref().map(|s| s.year));
    assert_eq!(story, Some(2026));
    assert_eq!(
        *scopes.lock().unwrap(),
        [StatsScope::Library(LibraryId("home".into()))],
        "the story of the current library"
    );
    assert_eq!(
        *closed.lock().unwrap(),
        [(LibraryId("home".into()), 2026)],
        "the story closes the card"
    );
    update(&view, vcx, |v, _, cx| v.close_story(cx));
    settle(vcx);
    let nodes = tree(vcx);
    assert!(find_with_id(&nodes, Role::Button, "See your year").is_none());
    assert!(
        find_with_id(&nodes, Role::Button, "Your 2026 in books").is_some(),
        "the row stays for the season"
    );
}

#[test]
fn a_closed_card_keeps_the_row_of_the_season() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    *fake.card.lock().unwrap() = Some(season_card(2026, true));
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert!(vcx.debug_bounds("review-card").is_none());
    assert!(vcx.debug_bounds("nav-year-review").is_some());
}

#[test]
fn in_march_the_sidebar_has_no_row_of_the_year() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(&mut cx, fake(), Appearance::default(), 1280., 800.);
    assert!(vcx.debug_bounds("nav-stats").is_some());
    assert!(vcx.debug_bounds("nav-year-review").is_none());
}

#[test]
fn stats_shows_its_kept_figures_at_once_and_then_the_new_count() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let next = fake.next_stats.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    settle(vcx);
    let mut newer = stats();
    newer.seconds += 3600;
    *next.lock().unwrap() = Some(newer);
    let seconds = |vcx: &mut gpui::VisualTestContext| {
        view.update(vcx, |v, _| {
            (
                v.state.stats.stats.as_ref().map(|s| s.seconds),
                v.state.stats.stale,
            )
        })
    };
    view.update(vcx, |v, cx| v.go(Screen::Stats, cx));
    assert_eq!(seconds(vcx), (Some(21 * 3600), true));
    vcx.update(|window, _| window.refresh());
    assert!(vcx.debug_bounds("stats-time").is_some());
    assert_eq!(
        seconds(vcx),
        (Some(21 * 3600), true),
        "still the kept figures"
    );
    settle(vcx);
    assert_eq!(seconds(vcx), (Some(22 * 3600), false));
}

#[test]
fn all_time_with_one_month_draws_a_narrow_bar() {
    let mut cx = TestAppContext::single();
    let mut fake = fake();
    let mut all = stats();
    all.range = StatsRange::AllTime;
    all.first = Day::new(2022, 11, 1);
    all.previous = None;
    all.seconds = 12 * 3600 + 180;
    all.undated_seconds = 12 * 3600;
    all.bars = vec![StatsBar {
        first: Day::new(2026, 10, 1),
        seconds: 180,
    }];
    fake.stats = Some(all);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    let chart = bounds(vcx, "stats-chart");
    let bar = bounds(vcx, "stats-bar-0");
    assert_eq!(bar.left(), chart.left(), "the bar starts the chart");
    let year_bar = (f(chart.size.width) - 11. * 4.) / 12.;
    assert!(
        (f(bar.size.width) - year_bar).abs() < 1.,
        "{bar:?} in {chart:?}"
    );
}

#[test]
fn a_long_library_name_keeps_the_scope_in_the_toolbar() {
    let mut cx = TestAppContext::single();
    let mut fake = fake();
    fake.libraries[0].name =
        "Library 1 of the family, imported from the old Mac in October of 2026".into();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 960., 640.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    let header = bounds(vcx, "stats-header");
    let scope = bounds(vcx, "stats-scope");
    assert!(scope.right() <= header.right(), "{scope:?} in {header:?}");
    assert!(f(scope.size.height) <= 32., "one row: {scope:?}");
    let name = bounds(vcx, "stats-this");
    assert!(f(name.size.width) <= 220., "{name:?}");
}

#[test]
fn the_figure_of_pages_names_the_finished_books() {
    assert_eq!(
        ryn_text::text!("stats-rules-pages-read"),
        "Pages of finished books"
    );
}

fn review_2025() -> YearReview {
    YearReview {
        year: 2025,
        shelf: Vec::new(),
        authors: None,
        cards: vec![ReviewCard::Totals {
            seconds: 200 * 3600,
            finished: 30,
            pages: 9000,
            covers: Vec::new(),
        }],
    }
}

fn open_with_card(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.review = Some(review_2025());
    *fake.card.lock().unwrap() = Some(ReviewTeaser {
        year: 2025,
        seconds: 200 * 3600,
        finished: 30,
        top_author: None,
        closed: false,
        covers: Vec::new(),
    });
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_story_of_the_card_closes_to_the_search_without_the_name_of_the_screen() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with_card(&mut cx);
    let library = live_status(vcx, "Library");
    assert!(library.is_some(), "the status of the screen");
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.stats.story.is_some()));
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Dialog));
    assert_eq!(
        live_status(vcx, "Library"),
        library,
        "while the story shows"
    );
    key_in_one_frame(vcx, "escape");
    assert!(view.read_with(vcx, |v, _| v.state.stats.story.is_none()));
    assert_eq!(
        focused(vcx).map(|(role, _)| role),
        Some(Role::TextInput),
        "the frame of the close gives the focus to the search"
    );
    assert_eq!(live_status(vcx, "Library"), library, "after the story");
}

#[test]
fn see_your_year_says_where_the_other_years_are() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with_card(&mut cx);
    let nodes = tree(vcx);
    let (_, button) = find_with_id(&nodes, Role::Button, "See your year")
        .unwrap_or_else(|| panic!("no button in {:?}", names_of(&nodes, Role::Button)));
    let said = button.description().unwrap_or_default();
    assert!(said.contains("2025"), "{said:?}");
    assert!(said.contains("Stats"), "{said:?}");
}

fn open_with_totals_card(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.review = Some(YearReview {
        year: 2025,
        shelf: Vec::new(),
        authors: None,
        cards: vec![ReviewCard::Totals {
            seconds: 200 * 3600,
            finished: 30,
            pages: 9000,
            covers: Vec::new(),
        }],
    });
    *fake.card.lock().unwrap() = Some(ReviewTeaser {
        year: 2025,
        seconds: 200 * 3600,
        finished: 30,
        top_author: None,
        closed: false,
        covers: Vec::new(),
    });
    open_with(cx, fake)
}

#[test]
fn see_your_year_names_the_key_to_stats() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with_totals_card(&mut cx);
    let nodes = tree(vcx);
    let button = find_in(&nodes, Role::Button, "See your year")
        .unwrap_or_else(|| panic!("no button in {:?}", names_of(&nodes, Role::Button)));
    let said = button.description().unwrap_or_default();
    let back = ryn_ui::keys::label("⇧Tab");
    assert!(said.contains("Stats, in the sidebar"), "{said:?}");
    assert!(
        said.contains(&format!("{back} from the search")),
        "{said:?}"
    );
}

fn september() -> ReadingStats {
    ReadingStats {
        first: Day::new(2026, 9, 1),
        last: Day::new(2026, 9, 30),
        previous: None,
        next: Some(Day::new(2026, 10, 1)),
        ..october()
    }
}

fn open_stats_of(
    cx: &mut TestAppContext,
    books: Fake,
    height: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, books, Appearance::default(), 1280., height);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    (view, vcx)
}

fn said_anew(vcx: &mut VisualTestContext, before: &HashMap<NodeId, Node>) -> Vec<String> {
    live_names(&tree(vcx))
        .into_iter()
        .filter(|(id, words)| {
            before
                .get(id)
                .and_then(|n| n.label().or(n.value()))
                .is_none_or(|old| old != words)
        })
        .map(|(_, words)| words)
        .collect()
}

const RANGES: [&str; 4] = ["Week", "Month", "Year", "All time"];

fn year_2026() -> ReadingStats {
    ReadingStats {
        range: StatsRange::Year,
        first: Day::new(2026, 1, 1),
        last: Day::new(2026, 12, 31),
        previous: Some(Day::new(2025, 12, 31)),
        next: None,
        bars: (1..=12u8)
            .map(|m| StatsBar {
                first: Day::new(2026, m, 1),
                seconds: u64::from(m) * 3600,
            })
            .collect(),
        ..october()
    }
}

fn screen_status(vcx: &mut VisualTestContext) -> Option<NodeId> {
    tree(vcx)
        .into_iter()
        .find(|(_, n)| n.role() == Role::Status && n.label() == Some("Stats"))
        .map(|(id, _)| id)
}

fn finished_2025() -> ReadingStats {
    let book = |id, title: &str, author: &str, finished| FinishedBook {
        library: LibraryId("home".into()),
        row: row(id, title, &[author]),
        finished,
        rating: None,
        pages: None,
    };
    ReadingStats {
        range: StatsRange::Year,
        first: Day::new(2025, 1, 1),
        last: Day::new(2025, 12, 31),
        previous: None,
        next: Some(Day::new(2026, 1, 1)),
        finished: vec![
            book(11, "Walden", "Henry David Thoreau", Day::new(2025, 11, 30)),
            book(
                12,
                "Great Expectations",
                "Charles Dickens",
                Day::new(2025, 6, 21),
            ),
            book(
                13,
                "Grimm's Fairy Tales",
                "Jacob Grimm",
                Day::new(2025, 2, 9),
            ),
        ],
        finished_count: 3,
        ..year_2026()
    }
}

#[test]
fn the_period_tabs_are_one_tab_stop_that_the_arrows_move() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    assert!(tab_to(vcx, "Month", 40), "Tab reaches the tab Month");
    assert_eq!(focused(vcx).map(|(r, _)| r), Some(Role::Tab));
    press(vcx, "right");
    assert_eq!(focused(vcx), Some((Role::Tab, "Year".to_owned())));
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.stats.range),
        StatsRange::Year
    );
    let nodes = tree(vcx);
    let year = nodes
        .values()
        .find(|n| n.role() == Role::Tab && name(&nodes, n) == "Year")
        .expect("the tab Year");
    assert_eq!(year.is_selected(), Some(true));
    press(vcx, "tab");
    let next = focused(vcx).map(|(_, n)| n).unwrap_or_default();
    assert!(
        !RANGES.contains(&next.as_str()),
        "Tab leaves the period: {next}"
    );
    press(vcx, "shift-tab");
    assert_eq!(focused(vcx), Some((Role::Tab, "Year".to_owned())));
    press(vcx, "left");
    press(vcx, "left");
    assert_eq!(focused(vcx), Some((Role::Tab, "Week".to_owned())));
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.stats.range),
        StatsRange::Week
    );
}

#[test]
fn home_and_end_choose_the_first_and_the_last_tab_of_stats() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    assert!(tab_to(vcx, "Month", 40), "Tab reaches the tab Month");
    for (key, range) in [
        ("end", StatsRange::ALL[StatsRange::ALL.len() - 1]),
        ("home", StatsRange::ALL[0]),
    ] {
        press(vcx, key);
        assert_eq!(view.read_with(vcx, |v, _| v.state.stats.range), range);
        assert_eq!(
            focused(vcx),
            Some((Role::Tab, range.label().to_owned())),
            "{key}"
        );
    }
    assert!(tab_to(vcx, "By time read", 60), "Tab reaches By time read");
    for (key, order, name) in [
        ("end", TopOrder::ByBooks, "By books finished"),
        ("home", TopOrder::ByTime, "By time read"),
    ] {
        press(vcx, key);
        assert_eq!(view.read_with(vcx, |v, _| v.state.stats.order), order);
        assert_eq!(focused(vcx), Some((Role::Tab, name.to_owned())), "{key}");
    }
}

#[test]
fn the_period_is_said_when_it_changes() {
    let mut cx = TestAppContext::single();
    let fake = stats_fake();
    let next = fake.next_stats.clone();
    let (_view, vcx) = open_stats_of(&mut cx, fake, 800.);
    let said_now = said(vcx);
    assert!(
        said_now
            .iter()
            .any(|s| s.starts_with("October 2026, 1\u{2060}–31\u{a0}October")),
        "{said_now:?}"
    );
    *next.lock().unwrap() = Some(september());
    assert!(tab_to(vcx, "Previous", 40), "Tab reaches Previous");
    press(vcx, "enter");
    settle(vcx);
    let said_now = said(vcx);
    assert!(
        said_now
            .iter()
            .any(|s| s.starts_with("September 2026, 1\u{2060}–30\u{a0}September")),
        "{said_now:?}"
    );
    assert!(
        !said_now.iter().any(|s| s.starts_with("October 2026")),
        "{said_now:?}"
    );
}

#[test]
fn the_order_of_the_top_lists_moves_with_the_arrows() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    assert!(tab_to(vcx, "By time read", 60), "Tab reaches By time read");
    press(vcx, "right");
    assert_eq!(
        focused(vcx),
        Some((Role::Tab, "By books finished".to_owned()))
    );
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.stats.order),
        TopOrder::ByBooks
    );
    press(vcx, "tab");
    let next = focused(vcx).map(|(_, n)| n).unwrap_or_default();
    assert!(
        next.starts_with("1. Frank Herbert"),
        "Tab goes on to the first row: {next}"
    );
}

#[test]
fn a_top_list_is_a_group_and_its_rows_say_what_they_count() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    let nodes = tree(vcx);
    let (authors_id, _) = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Group && n.label() == Some("Top authors"))
        .expect("the group Top authors");
    let mut rows: Vec<String> = nodes_inside(&nodes, *authors_id)
        .into_iter()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .collect();
    rows.sort();
    assert_eq!(
        rows,
        [
            "1. Frank Herbert: 69 hours 23 minutes read, 1 book finished",
            "2. Wren Ashdown: 54 hours read, 0 books finished",
        ]
    );
    assert!(
        nodes
            .values()
            .any(|n| n.role() == Role::Group && n.label() == Some("Top genres")),
        "the group Top genres"
    );
}

#[test]
fn a_finished_book_says_its_title_once_and_its_rating_in_words() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    let nodes = tree(vcx);
    let tiles: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .filter(|n| n.starts_with("Dune"))
        .collect();
    assert_eq!(
        tiles,
        ["Dune, finished 3\u{a0}October\u{a0}2026, 4 and a half stars"]
    );
    let parts: Vec<&str> = nodes
        .values()
        .filter_map(|n| n.label())
        .filter(|l| *l == "Dune" || l.contains("★½"))
        .collect();
    assert!(parts.is_empty(), "the parts of the tile: {parts:?}");
}

#[test]
fn a_row_of_a_top_list_gives_the_focus_to_the_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    assert!(tab_to(vcx, "1. Frank Herbert", 80), "Tab reaches the row");
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    let books = focused(vcx);
    assert!(
        books
            .as_ref()
            .is_some_and(|(_, n)| n.starts_with("Middlemarch")),
        "{books:?}"
    );
}

#[test]
fn the_focus_scrolls_the_top_lists_into_the_window() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_stats_of(&mut cx, stats_fake(), 480.);
    let page = bounds(vcx, "stats-page");
    let tops = bounds(vcx, "stats-tops");
    assert!(
        f(tops.top()) >= f(page.bottom()),
        "the top lists start under the window: {tops:?} {page:?}"
    );
    assert!(tab_to(vcx, "1. Frank Herbert", 80), "Tab reaches the row");
    settle(vcx);
    let page = bounds(vcx, "stats-page");
    let tops = bounds(vcx, "stats-tops");
    assert!(
        f(tops.top()) >= f(page.top()) && f(tops.top()) < f(page.bottom()),
        "the top lists show: {tops:?} {page:?}"
    );
}

#[test]
fn the_story_is_a_dialog_that_says_its_card_and_gives_the_focus_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    assert!(tab_to(vcx, "2025 in books", 80), "Tab reaches the year");
    press(vcx, "enter");
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.stats.story.is_some()));
    assert_eq!(
        focused(vcx),
        Some((Role::Dialog, "Your 2025 in books".to_owned()))
    );
    let said_now = said(vcx);
    assert!(
        said_now
            .iter()
            .any(|s| s.starts_with("Let’s look back at your year in books.")
                && s.ends_with("1 of 7.")),
        "{said_now:?}"
    );
    press(vcx, "right");
    let said_now = said(vcx);
    assert!(
        said_now
            .iter()
            .any(|s| s.contains("hours of reading") && s.ends_with("2 of 7.")),
        "{said_now:?}"
    );
    let nodes = tree(vcx);
    let names: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .collect();
    for button in ["Close", "Previous card", "Next card"] {
        assert!(names.iter().any(|n| n == button), "{button}: {names:?}");
    }
    press(vcx, "escape");
    assert!(view.read_with(vcx, |v, _| v.state.stats.story.is_none()));
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "2025 in books".to_owned()))
    );
}

#[test]
fn escape_says_that_the_card_closed_and_the_next_escape_gives_the_focus_to_the_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake_3d(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, w, cx| v.enter_library_3d(w, cx));
    settle(vcx);
    let l3d = view
        .read_with(vcx, |v, _| v.library3d.clone())
        .expect("the 3D library is open");
    assert!(l3d.read_with(vcx, |l, _| l.card().is_some()), "the card");
    press(vcx, "escape");
    assert!(l3d.read_with(vcx, |l, _| l.card().is_none()));
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::Library3d
    );
    let said_now = said(vcx);
    assert!(
        said_now
            .iter()
            .any(|s| s.trim() == "The card is closed. Escape goes back to the library."),
        "{said_now:?}"
    );
    press(vcx, "escape");
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    let books = focused(vcx);
    assert!(
        books
            .as_ref()
            .is_some_and(|(_, n)| n.starts_with("A Winter in Ostrava Road")),
        "{books:?}"
    );
}

#[test]
fn the_status_says_the_figures_of_the_period() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    let said_now = said(vcx);
    assert!(
        said_now
            .iter()
            .any(|s| s
                == "October 2026, 1\u{2060}–31\u{a0}October. 21 hours read, 1 book finished, 880 pages of finished books"),
        "{said_now:?}"
    );
}

#[test]
fn the_name_of_the_screen_keeps_its_node_while_the_period_changes() {
    let mut cx = TestAppContext::single();
    let fake = stats_fake();
    let next = fake.next_stats.clone();
    let (view, vcx) = open_stats_of(&mut cx, fake, 800.);
    let before = screen_status(vcx);
    assert!(before.is_some(), "the status Stats");
    *next.lock().unwrap() = Some(year_2026());
    assert!(tab_to(vcx, "Month", 40), "Tab reaches the tab Month");
    press(vcx, "right");
    settle(vcx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.stats.stats.as_ref().map(|s| s.range)),
        Some(StatsRange::Year)
    );
    assert_eq!(screen_status(vcx), before);
}

#[test]
fn an_arrow_that_turns_off_gives_the_focus_to_the_other_arrow() {
    let mut cx = TestAppContext::single();
    let fake = stats_fake();
    let next = fake.next_stats.clone();
    let (_view, vcx) = open_stats_of(&mut cx, fake, 800.);
    *next.lock().unwrap() = Some(september());
    assert!(tab_to(vcx, "Previous", 40), "Tab reaches Previous");
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(focused(vcx), Some((Role::Button, "Next month".to_owned())));
    *next.lock().unwrap() = Some(october());
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Previous month".to_owned()))
    );
}

#[test]
fn the_arrow_keys_move_in_a_top_list() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    assert!(tab_to(vcx, "1. Frank Herbert", 80), "Tab reaches the row");
    press(vcx, "down");
    let row = focused(vcx).map(|(_, n)| n).unwrap_or_default();
    assert!(row.starts_with("2. Wren Ashdown"), "{row}");
    press(vcx, "down");
    let row = focused(vcx).map(|(_, n)| n).unwrap_or_default();
    assert!(
        row.starts_with("2. Wren Ashdown"),
        "the last row stays: {row}"
    );
    press(vcx, "up");
    let row = focused(vcx).map(|(_, n)| n).unwrap_or_default();
    assert!(row.starts_with("1. Frank Herbert"), "{row}");
    press(vcx, "down");
    press(vcx, "tab");
    let next = focused(vcx).map(|(_, n)| n).unwrap_or_default();
    assert!(
        next.starts_with("1. Science fiction"),
        "Tab goes on to the next list: {next}"
    );
    press(vcx, "shift-tab");
    let back = focused(vcx).map(|(_, n)| n).unwrap_or_default();
    assert!(
        back.starts_with("2. Wren Ashdown"),
        "the list keeps its row: {back}"
    );
    let nodes = tree(vcx);
    let first = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("1. Frank")))
        .expect("the first row");
    assert_eq!(
        first.description(),
        Some(ryn_text::text!("stats-top-keys-spoken"))
    );
}

#[test]
fn the_card_is_one_text_and_the_dialog_has_no_loose_texts() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_stats_of(&mut cx, stats_fake(), 800.);
    assert!(tab_to(vcx, "2025 in books", 80), "Tab reaches the year");
    let before = tree(vcx);
    press(vcx, "enter");
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.stats.story.is_some()));
    let said_now = said_anew(vcx, &before);
    assert_eq!(
        said_now,
        [
            "Let’s look back at your year in books. Every page you turned is in here somewhere. 1 \
             of 7."
        ],
        "{said_now:?}"
    );
    let nodes = tree(vcx);
    let dialog = nodes
        .values()
        .find(|n| n.role() == Role::Dialog)
        .expect("the dialog");
    assert_eq!(
        dialog.description(),
        Some(ryn_text::text!("stats-story-keys-space-pauses-spoken"))
    );
    let loose: Vec<&str> = nodes
        .values()
        .filter(|n| n.role() != Role::Dialog)
        .filter_map(|n| n.label())
        .filter(|l| l.contains("Your 2025 in books") || l.contains("Space to pause"))
        .collect();
    assert!(loose.is_empty(), "{loose:?}");
}

#[test]
fn the_books_finished_are_a_group_that_says_its_order_and_the_years() {
    let mut cx = TestAppContext::single();
    let mut books = stats_fake();
    books.stats = Some(finished_2025());
    let (_view, vcx) = open_stats_of(&mut cx, books, 800.);
    let nodes = tree(vcx);
    let (group, _) = nodes
        .iter()
        .find(|(_, n)| {
            n.role() == Role::Group && n.label() == Some("Books finished, the latest first")
        })
        .expect("the group of the books finished");
    let tiles: Vec<(String, Option<usize>, Option<usize>)> = nodes_inside(&nodes, *group)
        .into_iter()
        .filter(|n| n.role() == Role::Button)
        .map(|n| (name(&nodes, n), n.position_in_set(), n.size_of_set()))
        .collect();
    for tile in [
        (
            "Walden, finished 30\u{a0}November\u{a0}2025",
            Some(0),
            Some(3),
        ),
        (
            "Great Expectations, finished 21\u{a0}June\u{a0}2025",
            Some(1),
            Some(3),
        ),
        (
            "Grimm's Fairy Tales, finished 9\u{a0}February\u{a0}2025",
            Some(2),
            Some(3),
        ),
    ] {
        assert!(
            tiles.contains(&(tile.0.to_owned(), tile.1, tile.2)),
            "{tile:?} in {tiles:?}"
        );
    }
    assert!(tab_to(vcx, "Walden", 60), "Tab reaches the first book");
    press(vcx, "right");
    assert_eq!(
        focused(vcx),
        Some((
            Role::Button,
            "Great Expectations, finished 21\u{a0}June\u{a0}2025".to_owned()
        ))
    );
    press(vcx, "tab");
    let next = focused(vcx).map(|(_, n)| n).unwrap_or_default();
    assert!(
        !next.starts_with("Grimm") && !next.starts_with("Walden"),
        "Tab leaves the books finished: {next}"
    );
}

fn year_2025() -> ReadingStats {
    let book = |id, title: &str, author: &str, finished, pages| FinishedBook {
        library: LibraryId("home".into()),
        row: row(id, title, &[author]),
        finished,
        rating: None,
        pages,
    };
    ReadingStats {
        range: StatsRange::Year,
        first: Day::new(2025, 1, 1),
        last: Day::new(2025, 12, 31),
        previous: None,
        next: Some(Day::new(2026, 1, 1)),
        today: Day::new(2026, 10, 22),
        elapsed_days: 365,
        seconds: 40 * 3600,
        undated_seconds: 0,
        bars: (1..=12)
            .map(|m| StatsBar {
                first: Day::new(2025, m, 1),
                seconds: u64::from(m) * 600,
            })
            .collect(),
        finished: vec![
            book(
                2,
                "Walden",
                "Henry David Thoreau",
                Day::new(2025, 11, 30),
                Some(352),
            ),
            book(
                1,
                "Middlemarch",
                "George Eliot",
                Day::new(2025, 6, 21),
                None,
            ),
        ],
        finished_count: 2,
        finished_before: None,
        pages: 352,
        paged_books: 1,
        words: 0,
        counted_books: 0,
        current_streak: 0,
        longest_streak: None,
        words_per_minute: None,
        by_hour: vec![0; 24],
        by_weekday: vec![0; 7],
        total_seconds: 40 * 3600,
        average_seconds: Some(40 * 3600 / 12),
        busiest_hour: None,
        busiest_weekday: None,
        authors: TopLists::default(),
        genres: TopLists::default(),
        series: TopLists::default(),
        average_rating: None,
        rated_books: 0,
        review_years: vec![],
        finished_libraries: Vec::new(),
    }
}

fn year_2025_fake() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Walden", &["Henry David Thoreau"])),
    ]);
    fake.stats = Some(year_2025());
    fake
}

fn open_2025_stats(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, year_2025_fake(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    (view, vcx)
}

#[test]
fn a_book_finished_says_its_length() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_2025_stats(&mut cx);
    let nodes = tree(vcx);
    let tiles: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .filter(|n| n.starts_with("Walden") || n.starts_with("Middlemarch"))
        .collect();
    assert!(
        tiles.contains(&"Walden, finished 30\u{a0}November\u{a0}2025, 352 pages".to_owned()),
        "{tiles:?}"
    );
    assert!(
        tiles.contains(&"Middlemarch, finished 21\u{a0}June\u{a0}2025".to_owned()),
        "{tiles:?}"
    );
}

#[test]
fn escape_on_a_book_of_books_finished_goes_back_to_its_tile() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_2025_stats(&mut cx);
    assert!(tab_to(vcx, "Walden", 60), "Tab reaches the first book");
    press(vcx, "right");
    assert!(
        focused(vcx).is_some_and(|(_, n)| n.starts_with("Middlemarch")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    press(vcx, "escape");
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Stats);
    let back = focused(vcx);
    assert!(
        back.as_ref().is_some_and(|(r, n)| *r == Role::Button
            && n.starts_with("Middlemarch, finished 21\u{a0}June\u{a0}2025")),
        "{back:?}"
    );
}

fn october_with_top_lists() -> ReadingStats {
    let first = Day::new(2026, 10, 1);
    ReadingStats {
        range: StatsRange::Month,
        first,
        last: Day::new(2026, 10, 31),
        previous: Some(Day::new(2026, 9, 30)),
        next: Some(Day::new(2026, 11, 1)),
        today: Day::new(2026, 11, 22),
        elapsed_days: 31,
        seconds: 21 * 3600,
        undated_seconds: 0,
        bars: (0..31)
            .map(|i| StatsBar {
                first: first.plus(i),
                seconds: (i as u64 % 5) * 900,
            })
            .collect(),
        finished: vec![finished(1, "Middlemarch", 9), finished(2, "Persuasion", 3)],
        finished_count: 2,
        finished_before: Some(0),
        pages: 880,
        paged_books: 1,
        words: 316_000,
        counted_books: 1,
        current_streak: 7,
        longest_streak: None,
        words_per_minute: Some(284),
        by_hour: (0..24).map(|h| h * 60).collect(),
        by_weekday: vec![1, 2, 3, 4, 5, 6, 7],
        total_seconds: 21 * 3600,
        average_seconds: Some(21 * 3600 / 22),
        busiest_hour: Some(23),
        busiest_weekday: Some(6),
        authors: TopLists {
            by_time: vec![top_entry("George Eliot", 69 * 3600, 1)],
            by_books: vec![top_entry("George Eliot", 69 * 3600, 1)],
        },
        genres: TopLists {
            by_time: vec![top_entry("Novel", 66 * 3600, 1)],
            by_books: vec![],
        },
        series: TopLists::default(),
        average_rating: None,
        rated_books: 0,
        review_years: vec![2025],
        finished_libraries: Vec::new(),
    }
}

fn year_review() -> YearReview {
    YearReview {
        year: 2025,
        shelf: Vec::new(),
        authors: None,
        cards: vec![
            ReviewCard::Totals {
                seconds: 200 * 3600,
                finished: 30,
                pages: 9000,
                covers: Vec::new(),
            },
            ReviewCard::LongestStreak {
                streak: Streak {
                    days: 40,
                    first: Day::new(2025, 3, 1),
                    last: Day::new(2025, 4, 9),
                },
            },
        ],
    }
}

fn open_october_stats(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut books = two_books_counted();
    books.stats = Some(october_with_top_lists());
    books.review = Some(year_review());
    let (view, vcx) = open(cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    (view, vcx)
}

#[test]
fn return_on_stats_of_the_sidebar_gives_the_focus_to_the_range() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    press_place(&view, vcx, "Stats");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Stats);
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(role, n)| *role == Role::Tab && n.starts_with("Month")),
        "the focus is on {now:?}"
    );
}

#[test]
fn escape_on_stats_shows_the_library() {
    escape_on_place_shows_the_library("Stats");
}

#[test]
fn the_arrows_of_stats_name_the_period_that_they_go_to() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_october_stats(&mut cx);
    let nodes = tree(vcx);
    let buttons: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .map(|n| name(&nodes, n))
        .collect();
    for arrow in ["Previous month", "Next month"] {
        assert!(buttons.iter().any(|b| b == arrow), "{arrow}: {buttons:?}");
    }
    assert!(
        !buttons.iter().any(|b| b == "Previous" || b == "Next"),
        "{buttons:?}"
    );
}

#[test]
fn the_order_tabs_of_stats_say_what_they_order() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_october_stats(&mut cx);
    let nodes = tree(vcx);
    for label in ["By time read", "By books finished"] {
        let tab = nodes
            .values()
            .find(|n| n.role() == Role::Tab && n.label() == Some(label))
            .unwrap_or_else(|| panic!("the tab {label}"));
        let said = tab.description().unwrap_or_default();
        assert!(said.contains("top authors"), "{label}: {said:?}");
    }
}

#[test]
fn a_finished_book_of_stats_says_its_keys_and_the_menu_key_opens_its_actions() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_october_stats(&mut cx);
    assert!(
        move_to(vcx, "tab", 80, |role, n| role == Role::Button
            && n.starts_with("Middlemarch, finished")),
        "Tab reaches Middlemarch: {:?}",
        focused(vcx)
    );
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focus");
    let tile = nodes.get(&focus).expect("the tile");
    let said = tile.description().unwrap_or_default();
    assert!(said.contains("arrow keys"), "{said:?}");
    assert!(said.contains("Return"), "{said:?}");
    press(vcx, "shift-f10");
    let mut menu = None;
    for _ in 0..4 {
        settle(vcx);
        menu = view.read_with(vcx, |v, _| v.desk.menu);
        if menu.is_some() {
            break;
        }
    }
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Stats);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.book.selected),
        Some(BookId(1))
    );
    assert_eq!(menu, Some(Menu::More));
}

#[test]
fn the_card_of_the_story_is_no_tab_stop_and_no_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_october_stats(&mut cx);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.stats.story.is_some()));
    let nodes = tree(vcx);
    let unnamed = nodes
        .values()
        .filter(|n| n.role() == Role::Button && name(&nodes, n).is_empty())
        .count();
    assert_eq!(unnamed, 0, "a button without a name");
    assert!(
        move_to(vcx, "tab", 6, |role, n| role == Role::Button
            && n == "Close"),
        "Tab reaches Close: {:?}",
        focused(vcx)
    );
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Pause".to_owned())));
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Mute the music".to_owned()))
    );
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Next card".to_owned())));
}

#[test]
fn a_full_card_of_the_story_has_no_room_of_its_own() {
    let mut cx = TestAppContext::single();
    let mut fake = fake();
    fake.review = Some(YearReview {
        cards: vec![
            ReviewCard::FastestFinish {
                book: review_books(1).remove(0),
                days: 4,
                started: Day::new(2025, 9, 11),
                pages: Some(476),
            },
            ReviewCard::WordsSaved {
                count: 2,
                first: "forlorn".into(),
                first_book: None,
                sample: vec!["forlorn".into(), "liminal".into()],
            },
        ],
        ..review()
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 660.);
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    show_card(&view, vcx, |card| {
        matches!(
            card,
            ryn_view::stats::StoryCard::Review(ReviewCard::FastestFinish { .. })
        )
    });
    let card = bounds(vcx, "story-card-body");
    let spacer = bounds(vcx, "story-card-room");
    assert!(f(card.size.height) > 480., "{card:?}");
    assert_eq!(f(spacer.size.height), 0., "{spacer:?} in {card:?}");
    let place = bounds(vcx, "story-card-place");
    assert_eq!(f(card.bottom()) - f(place.bottom()), 30., "{place:?}");
    show_card(&view, vcx, |card| {
        matches!(
            card,
            ryn_view::stats::StoryCard::Review(ReviewCard::WordsSaved { .. })
        )
    });
    let word = bounds(vcx, "story-word");
    assert_eq!(f(word.size.height), 38., "{word:?}");
}

fn less_motion() -> Appearance {
    Appearance {
        accessibility: Accessibility {
            less_motion: Some(true),
            ..Accessibility::default()
        },
        ..Appearance::default()
    }
}

#[test]
fn with_less_motion_the_shelf_card_holds_each_cover_and_the_name_of_the_month() {
    for (count, height) in [(1, 660.), (5, 660.), (6, 660.), (10, 660.), (10, 800.)] {
        let mut cx = TestAppContext::single();
        let mut fake = fake();
        fake.review = Some(YearReview {
            shelf: vec![ShelfMonth {
                month: 3,
                books: review_books(count),
                more: 0,
            }],
            ..review()
        });
        let (view, vcx) = open(&mut cx, fake, less_motion(), 1280., height);
        update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
        show_card(&view, vcx, |card| {
            matches!(card, ryn_view::stats::StoryCard::Shelf(_))
        });
        update(&view, vcx, |v, _, cx| {
            let story = v.state.stats.story.as_mut().expect("the story");
            story.play.playing = false;
            story.play.shown = std::time::Duration::from_secs(5);
            cx.notify();
        });
        settle(vcx);
        let card = bounds(vcx, "story-card-body");
        let shelf = bounds(vcx, "story-shelf");
        let month = vcx
            .debug_bounds("story-shelf-month")
            .unwrap_or_else(|| panic!("{count} books: the name of the month shows"));
        assert!(
            month.left() >= shelf.left()
                && month.right() <= shelf.right()
                && month.bottom() <= shelf.bottom(),
            "{count} books: {month:?} in {shelf:?}"
        );
        let covers: Vec<_> = (0..count)
            .map(|i| {
                vcx.debug_bounds(leak(format!("story-shelf-cover-{i}")))
                    .unwrap_or_else(|| panic!("{count} books: cover {i} shows"))
            })
            .collect();
        for (i, cover) in covers.iter().enumerate() {
            assert!(
                cover.left() >= shelf.left()
                    && cover.right() <= shelf.right()
                    && cover.top() >= shelf.top()
                    && cover.bottom() <= month.top(),
                "{count} books: cover {i} {cover:?} in {shelf:?} over {month:?}"
            );
            assert!(
                covers[..i].iter().all(|other| !other.intersects(cover)),
                "{count} books: cover {i} lies on another cover"
            );
        }
        assert!(f(card.size.height) <= height, "{card:?}");
    }
}

#[test]
fn a_book_file_that_opens_over_the_story_ends_the_story_and_its_music() {
    let book = crate::reader_opened_file::fake(&[("home", "Home library")]);
    let comic = Fake::new(Vec::new());
    *comic.opening.lock().unwrap() = Some(Ok(FileOpening::Outside(Box::new(OpenFile {
        id: FileId(7),
        copy: "/cache/opened-files/1/The Lantern Keeper.cbz".into(),
        content: FileContent::Comic(ComicBook {
            book: BookId(0),
            ..crate::comic::comic(ReadingDirection::LeftToRight)
        }),
    }))));
    for (mut fake, file) in [
        (book, "/Downloads/Frankenstein.epub"),
        (comic, "/Downloads/The Lantern Keeper.cbz"),
    ] {
        let mut cx = TestAppContext::single();
        fake.libraries = vec![library("home", "Home library")];
        fake.review = Some(review());
        let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
        update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
        settle(vcx);
        assert!(story_playing(&view, vcx));
        update(&view, vcx, |v, _, cx| {
            v.open_book_files(vec![file.into()], cx)
        });
        settle(vcx);
        view.read_with(vcx, |v, _| {
            assert!(v.reader.is_some() || v.comic.is_some(), "{file} opens");
            assert!(
                v.state.stats.story.is_none(),
                "{file}: the story and its music go on under the book"
            );
        });
    }
}

#[test]
fn a_screen_reader_and_the_keyboard_reach_the_button_in_the_closed_music_pill() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, fake(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
    settle(vcx);
    let muted = |vcx: &mut VisualTestContext| {
        view.update(vcx, |_, cx| ryn_ui::theme::appearance(cx).story_muted)
    };
    assert_eq!(f(bounds(vcx, "story-pill").size.width), 36., "closed");
    press_button(vcx, "Mute the music");
    assert!(muted(vcx), "a press of the screen reader mutes the music");

    let card = bounds(vcx, "story-card-body");
    vcx.simulate_mouse_move(card.center(), None, gpui::Modifiers::none());
    settle(vcx);
    wait(vcx, 400);
    assert_eq!(f(bounds(vcx, "story-pill").size.width), 36., "closed again");
    press_button(vcx, "Turn on the music");
    assert!(!muted(vcx), "a press of the screen reader turns it on");

    vcx.simulate_mouse_move(card.center(), None, gpui::Modifiers::none());
    settle(vcx);
    wait(vcx, 400);
    assert!(
        move_to(vcx, "tab", 12, |role, n| role == Role::Button
            && n == "Mute the music"),
        "Tab reaches the button: {:?}",
        focused(vcx)
    );
    wait(vcx, 400);
    let pill = bounds(vcx, "story-pill");
    let music = bounds(vcx, "story-music");
    assert!(
        f(pill.size.width) > 100.,
        "the focus opens the pill: {pill:?}"
    );
    assert!(
        music.left() >= pill.left() && music.right() <= pill.right(),
        "{music:?} in {pill:?}"
    );
    press(vcx, "tab");
    wait(vcx, 400);
    assert_eq!(
        f(bounds(vcx, "story-pill").size.width),
        36.,
        "the pill closes as the focus leaves it"
    );
}

#[test]
fn with_less_motion_the_bars_of_the_music_pill_lie_flat() {
    for (appearance, flat) in [(less_motion(), true), (Appearance::default(), false)] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open(&mut cx, fake(), appearance, 1280., 800.);
        update(&view, vcx, |v, _, cx| v.open_story(2025, cx));
        settle(vcx);
        wait(vcx, 400);
        assert!(story_playing(&view, vcx), "the music plays");
        let bars = [
            "story-pill-bar-0",
            "story-pill-bar-1",
            "story-pill-bar-2",
            "story-pill-bar-3",
        ]
        .map(|bar| f(bounds(vcx, bar).size.height));
        assert_eq!(bars == [3.; 4], flat, "less motion {flat}: {bars:?}");
    }
}

#[test]
fn a_full_row_of_finished_books_ends_at_the_edge() {
    for width in [1280., 1281., 1300., 1337.] {
        let mut cx = TestAppContext::single();
        let mut fake = fake();
        let mut stats = finished_2025();
        let first = stats.finished[0].clone();
        stats.finished = (1..=20)
            .map(|id| FinishedBook {
                row: row(id, "Walden", &["Henry David Thoreau"]),
                ..first.clone()
            })
            .collect();
        stats.finished_count = 20;
        fake.stats = Some(stats);
        let (view, vcx) = open(&mut cx, fake, Appearance::default(), width, 1600.);
        update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
        settle(vcx);
        let pane = bounds(vcx, "stats-finished");
        let tile = |vcx: &mut VisualTestContext, i: usize| {
            bounds(vcx, Box::leak(format!("stats-tile {i}").into_boxed_str()))
        };
        let top = tile(vcx, 0).top();
        let count = (0..20).take_while(|&i| tile(vcx, i).top() == top).count();
        assert!((2..20).contains(&count), "{count} covers in the first row");
        let last = tile(vcx, count - 1);
        assert!(
            (f(pane.right()) - f(last.right()) - 19.).abs() < 0.6,
            "{width} px: {last:?} in {pane:?}"
        );
    }
}

#[test]
fn stats_counts_again_when_the_window_comes_back_on_another_day() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let next = fake.next_stats.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.stats.day = Some(Day::new(2026, 10, 1));
        v.go(Screen::Stats, cx)
    });
    settle(vcx);
    assert!(vcx.debug_bounds("stats-today").is_none());
    *next.lock().unwrap() = Some(ReadingStats {
        next: Some(Day::new(2026, 11, 1)),
        today: Day::new(2026, 11, 1),
        ..stats()
    });
    vcx.deactivate_window();
    settle(vcx);
    vcx.update(|window, _| window.activate_window());
    settle(vcx);
    assert!(vcx.debug_bounds("stats-today").is_some(), "no Today");
    let shown = view.read_with(vcx, |v, _| v.state.stats.stats.clone().unwrap());
    assert_eq!(shown.next, Some(Day::new(2026, 11, 1)), "Next is off");
}

#[test]
fn stats_that_stays_open_goes_on_to_the_range_of_the_new_day() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let next = fake.next_stats.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    let november = Day::new(2026, 11, 1);
    *next.lock().unwrap() = Some(ReadingStats {
        first: november,
        last: Day::new(2026, 11, 30),
        today: november,
        ..stats()
    });
    vcx.executor()
        .advance_clock(ryn_ui::window::REVIEW_CARD_CHECK);
    settle(vcx);
    let shown = view.read_with(vcx, |v, _| v.state.stats.stats.clone().unwrap());
    assert_eq!((shown.first, shown.today), (november, november));
}

#[test]
fn a_failed_count_of_the_new_day_says_nothing() {
    let mut cx = TestAppContext::single();
    let fake = fake();
    let next = fake.next_stats.clone();
    let fails = fake.stats_fail.clone();
    let queries = fake.stats_queries.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    let before = queries.lock().unwrap().len();
    *fails.lock().unwrap() = true;
    let check = |vcx: &mut VisualTestContext| {
        vcx.executor()
            .advance_clock(ryn_ui::window::REVIEW_CARD_CHECK);
        settle(vcx);
        view.read_with(vcx, |v, _| {
            let today = v.state.stats.stats.as_ref().map(|s| s.today);
            (v.state.notices.message.clone(), today)
        })
    };
    assert_eq!(check(vcx), (None, Some(stats().today)));
    assert!(queries.lock().unwrap().len() > before, "no count");
    let november = Day::new(2026, 11, 1);
    *next.lock().unwrap() = Some(ReadingStats {
        today: november,
        ..stats()
    });
    *fails.lock().unwrap() = false;
    assert_eq!(check(vcx), (None, Some(november)));
}

#[test]
fn a_new_rating_from_the_menu_over_stats_changes_the_average_rating() {
    let mut cx = TestAppContext::single();
    let mut fake = year_2025_fake();
    let mut before = year_2025();
    before.finished[0].rating = Some(20);
    before.average_rating = Some(5.0);
    before.rated_books = 1;
    fake.stats = Some(before.clone());
    let next = fake.next_stats.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    let book = before.finished[0].row.id;
    let title = before.finished[0].row.title.clone();
    let shown = |vcx: &mut VisualTestContext| {
        let average = view.read_with(vcx, |v, _| {
            v.state.stats.stats.as_ref().and_then(|s| s.average_rating)
        });
        let tile = names_of_role(vcx, Role::Button)
            .into_iter()
            .find(|n| n.starts_with(&title));
        (average, tile.unwrap_or_default())
    };
    let (average, tile) = shown(vcx);
    assert_eq!(average, Some(5.0));
    assert!(tile.contains("5 stars"), "{tile}");
    update(&view, vcx, |v, _, cx| {
        v.open_book_menu_over_stats(book, 0, cx)
    });
    settle(vcx);
    let mut after = before;
    after.finished[0].rating = Some(4);
    after.average_rating = Some(1.0);
    *next.lock().unwrap() = Some(after);
    update(&view, vcx, |v, _, cx| v.set_rating(Some(4), cx));
    settle(vcx);
    let (average, tile) = shown(vcx);
    assert_eq!(average, Some(1.0));
    assert!(
        tile.contains("1 star") && !tile.contains("5 stars"),
        "{tile}"
    );
}

fn search_then_stats(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 2000.);
    update(&view, vcx, |v, _, cx| v.type_search("dune", cx));
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    (view, vcx)
}

fn shows_no_search(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    view.read_with(vcx, |v, cx| {
        assert_eq!(v.state.screen, Screen::Library);
        assert_eq!(v.state.library.query.filter.text, None);
        assert_eq!(v.search_text(cx), "", "the field says a search that is off");
    });
}

#[test]
fn a_row_of_a_top_list_empties_the_search_field_with_the_search() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = search_then_stats(&mut cx, fake());
    click_on(vcx, "stats-top-name 0-0");
    shows_no_search(&view, vcx);
}

#[test]
fn all_finished_books_empties_the_search_field_with_the_search() {
    let mut cx = TestAppContext::single();
    let mut fake = fake();
    if let Some(stats) = &mut fake.stats {
        stats.finished_count = 30;
    }
    let (view, vcx) = search_then_stats(&mut cx, fake);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    press_button(vcx, "All finished books");
    settle(vcx);
    shows_no_search(&view, vcx);
}

#[test]
fn a_top_author_of_another_library_opens_the_library_that_holds_it() {
    let shown_after_a_click = |libraries: &[&str]| {
        let mut cx = TestAppContext::single();
        let mut fake = fake();
        let top = &mut fake.stats.as_mut().unwrap().authors.by_time[0];
        top.name = "Beverly Cleary".into();
        top.key = top.name.clone();
        top.libraries = libraries.iter().map(|l| LibraryId((*l).into())).collect();
        let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
        update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
        update(&view, vcx, |v, _, cx| v.set_stats_scope(true, cx));
        update(&view, vcx, |v, _, _| v.scroll_stats_to_end());
        let row = bounds(vcx, "stats-top-name 0-0");
        vcx.simulate_click(row.center(), gpui::Modifiers::none());
        settle(vcx);
        view.read_with(vcx, |v, _| {
            assert_eq!(v.state.screen, Screen::Library);
            assert_eq!(v.state.library.query.filter.authors, ["Beverly Cleary"]);
            v.state.library.current.clone().unwrap().0
        })
    };
    assert_eq!(shown_after_a_click(&["kids"]), "kids");
    assert_eq!(
        shown_after_a_click(&["kids", "home"]),
        "home",
        "the library that shows holds the author too"
    );
}

#[test]
fn all_finished_books_opens_a_library_that_has_one() {
    let shown_after_a_click = |libraries: &[&str]| {
        let mut cx = TestAppContext::single();
        let mut fake = fake();
        let stats = fake.stats.as_mut().unwrap();
        stats.finished_count = 30;
        stats.finished_libraries = libraries.iter().map(|l| LibraryId((*l).into())).collect();
        let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
        vcx.update(|window, _| window.set_a11y_forced(true));
        update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
        update(&view, vcx, |v, _, cx| v.set_stats_scope(true, cx));
        settle(vcx);
        press_button(vcx, "All finished books");
        settle(vcx);
        view.read_with(vcx, |v, _| {
            assert_eq!(v.state.screen, Screen::Library);
            assert_eq!(
                v.state.library.query.filter.status,
                Some(StatusFilter::Is(ReadingStatus::Read))
            );
            v.state.library.current.clone().unwrap().0
        })
    };
    assert_eq!(shown_after_a_click(&["kids"]), "kids");
    assert_eq!(
        shown_after_a_click(&["kids", "home"]),
        "home",
        "the open library has a finished book too"
    );
}

#[test]
fn each_tile_of_a_book_that_was_finished_twice_opens_the_book() {
    for tile in ["stats-tile 0", "stats-tile 1"] {
        let mut cx = TestAppContext::single();
        let mut fake = fake();
        fake.stats.as_mut().unwrap().finished = vec![
            finished(1, "Middlemarch", 20),
            finished(1, "Middlemarch", 3),
        ];
        let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
        update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
        let at = bounds(vcx, tile).center();
        vcx.simulate_click(at, gpui::Modifiers::none());
        settle(vcx);
        view.read_with(vcx, |v, _| {
            assert_eq!(v.state.screen, Screen::Book, "{tile}");
            assert_eq!(v.state.book.selected, Some(BookId(1)));
        });
    }
}
