use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::{Layout, Screen};

fn books() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Klara and the Sun", &["Kazuo Ishiguro"])),
        detail(row(2, "The Remains of the Day", &["Kazuo Ishiguro"])),
    ]);
    fake.facets = Facets {
        total: 2,
        authors: vec![FacetValue {
            value: "Kazuo Ishiguro".into(),
            count: 2,
        }],
        ..Facets::default()
    };
    fake
}

fn import_job(library: &str) -> Job {
    Job {
        id: JobId(1),
        kind: JobKind::Import,
        library: LibraryId(library.into()),
        state: JobState::Running,
        done: 2,
        total: 1206,
        percent: 34,
        current: Some("Middlemarch".into()),
        step: Some(ImportStep::Converting(Format::Mobi)),
        seconds_left: Some(600),
        message: None,
        warnings: vec![],
        problem_books: 0,
        device: None,
    }
}

#[test]
fn an_empty_library_shows_the_welcome_column_in_the_middle_of_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(vec![]),
        Appearance::default(),
        1280.,
        800.,
    );
    let welcome = bounds(vcx, "welcome");
    assert_eq!(f(welcome.size.width), 560., "{welcome:?}");
    let middle = 236. + (1280. - 236.) / 2.;
    let centre = f(welcome.left()) + f(welcome.size.width) / 2.;
    assert!((centre - middle).abs() < 1., "{welcome:?}");
    assert!(vcx.debug_bounds("welcome-add").is_some());
    assert!(view.read_with(vcx, |v, _| v.state.shows_welcome()));
}

#[test]
fn the_search_results_open_under_the_search_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, window, cx| {
        v.focus_search(window, cx);
        v.state.library.set_search("ishi");
        v.state.library.extras.search_open = true;
        cx.notify();
    });
    let field = bounds(vcx, "library-search");
    let results = bounds(vcx, "search-results");
    assert_eq!(f(field.size.width), 360.);
    assert_eq!(f(results.size.width), 360.);
    assert!(
        results.top() >= field.bottom(),
        "{results:?} under {field:?}"
    );
    assert!(f(results.right()) <= 1280., "{results:?}");
}

#[test]
fn the_import_sheet_fits_the_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, books(), Appearance::default(), 960., 640.);
    update(&view, vcx, |v, _, cx| v.import_calibre(None, cx));
    let sheet = bounds(vcx, "import-sheet");
    assert_eq!(f(sheet.size.width), 600.);
    assert!(f(sheet.bottom()) <= 640., "{sheet:?}");
    let start = bounds(vcx, "import-start");
    assert!(start.bottom() <= sheet.bottom(), "{start:?} in {sheet:?}");
}

#[test]
fn an_import_shows_its_notice_its_empty_tiles_and_its_section() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.library.extras.jobs = vec![import_job("home")];
        cx.notify();
    });
    let notice = bounds(vcx, "import-notice");
    let section = bounds(vcx, "import-section");
    assert!(f(notice.left()) >= 236., "{notice:?}");
    assert!(f(section.right()) <= 236., "{section:?}");
    assert!(vcx.debug_bounds("placeholder-tile").is_some());
    let tile = f(bounds(vcx, "placeholder-tile").size.width);
    let first = bounds(vcx, "placeholder-bar 0");
    let second = bounds(vcx, "placeholder-bar 1");
    assert!((f(first.size.width) - 0.7 * tile).abs() <= 1., "{first:?}");
    assert!(
        (f(second.size.width) - 0.6 * tile).abs() <= 1.,
        "{second:?}"
    );
}

#[test]
fn the_dismiss_button_is_inside_the_toast() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        let message = "Added 2 books to Home library. 1 file skipped.".to_owned();
        v.state.library.extras.checked_message = Some(message.clone());
        v.state.notices.message = Some(message);
        cx.notify();
    });
    let toast = bounds(vcx, "toast");
    let text = bounds(vcx, "toast-text");
    let dismiss = bounds(vcx, "toast-dismiss");
    assert!(dismiss.right() <= toast.right(), "{dismiss:?} in {toast:?}");
    assert!(
        text.right() <= dismiss.left(),
        "{text:?} before {dismiss:?}"
    );
    assert!(f(toast.size.height) < 2. * 20. + 20., "one line: {toast:?}");
}

#[test]
fn an_away_device_shows_all_or_the_books_offline() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.server.connection = Connection {
            target: Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            state: LinkState::Unreachable,
            name: "Sid’s iMac".into(),
            level: Some(Level::Reading),
            message: None,
            asked_for: None,
            headless: false,
            pairing_number: None,
            sent_nothing: false,
            refused_pin: None,
            guest_sees: Default::default(),
        };
        v.state.library.extras.pending = PendingChanges {
            books: 1,
            highlights: 3,
            bookmarks: 0,
            words: 0,
        };
        v.state.library.extras.pending_waits = true;
        cx.notify();
    });
    assert!(vcx.debug_bounds("offline-tabs").is_some());
    let waiting = bounds(vcx, "waiting-section");
    assert!(f(waiting.right()) <= 236., "{waiting:?}");
    let tile = bounds(vcx, "tile 1");
    let wash = bounds(vcx, "away-wash");
    assert!(wash.size.width >= tile.size.width, "{wash:?} over {tile:?}");
    assert!(
        wash.size.height >= tile.size.height,
        "{wash:?} over {tile:?}"
    );
}

fn away_with_one_kept_book(
    cx: &mut TestAppContext,
    kept: u64,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.server.connection = Connection {
            target: Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            state: LinkState::Unreachable,
            level: Some(Level::Reading),
            ..Connection::this_mac("Sid’s iMac")
        };
        v.state.library.offline = [BookId(kept)].into();
        cx.notify();
    });
    (view, vcx)
}

#[test]
fn the_list_of_an_away_device_marks_the_kept_books_and_dims_the_others() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = away_with_one_kept_book(&mut cx, 1);
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));

    let kept = bounds(vcx, "list-title 1");
    let away = bounds(vcx, "list-title 2");
    let mark = bounds(vcx, "kept-mark 1");
    assert!(kept.contains(&mark.center()), "{mark:?} in {kept:?}");
    let wash = bounds(vcx, "away-wash");
    assert!(
        wash.top() <= away.top() && wash.bottom() >= away.bottom(),
        "{wash:?} over {away:?}"
    );
    let row = bounds(vcx, "library-body");
    assert!(
        wash.left() <= away.left() && f(wash.size.width) >= f(row.size.width) - 2. * 28.,
        "{wash:?} over the whole row"
    );
    assert!(
        wash.top() >= kept.bottom() || wash.bottom() <= kept.top(),
        "{wash:?} not over {kept:?}"
    );
    assert!(vcx.debug_bounds("kept-mark 2").is_none());
}

#[test]
fn the_title_column_has_room_for_the_mark_of_a_kept_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = away_with_one_kept_book(&mut cx, 2);
    vcx.simulate_resize(gpui::size(gpui::px(1040.), gpui::px(640.)));
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    let title = bounds(vcx, "list-title 2");
    let text = "The Remains of the Day".chars().count() as f32 * 0.6 * 13.;
    assert!(f(title.size.width) >= text + 16., "{title:?} for {text} px");
}

#[test]
fn a_search_result_that_is_not_available_offline_does_not_open() {
    for key in ["enter", "shift-f10"] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = away_with_one_kept_book(&mut cx, 2);
        update(&view, vcx, |v, window, cx| {
            v.focus_search(window, cx);
            v.state.library.set_search("Klara");
            v.state.library.rows_text = v.state.library.query.filter.text.clone();
            v.state.library.extras.search_open = true;
            cx.notify();
        });
        assert_eq!(
            view.read_with(vcx, |v, _| v.state.library.chosen_search_book()),
            Some(BookId(1))
        );
        press(vcx, key);
        settle(vcx);
        let (screen, message) = view.read_with(vcx, |v, _| {
            (v.state.screen, v.state.notices.message.clone())
        });
        assert_eq!(screen, Screen::Library, "{key}");
        assert_eq!(
            message.as_deref(),
            Some("Klara and the Sun is not available offline. It opens when its library is back."),
            "{key}"
        );
    }
}

#[test]
fn try_again_stands_at_the_top_of_the_notice_of_an_away_library() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.server.connection = Connection {
            target: Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            state: LinkState::Unreachable,
            name: "Sid’s iMac".into(),
            level: Some(Level::Reading),
            message: None,
            asked_for: None,
            headless: false,
            pairing_number: None,
            sent_nothing: false,
            refused_pin: None,
            guest_sees: Default::default(),
        };
        cx.notify();
    });
    settle(vcx);
    let notice = bounds(vcx, "offline-notice");
    let again = bounds(vcx, "try-again");
    assert_eq!(
        f(again.top() - notice.top()),
        13.,
        "{again:?} in {notice:?}"
    );
}

#[test]
fn a_kept_book_opens_offline_without_an_error() {
    let mut cx = TestAppContext::single();
    let mut fake = books();
    fake.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Unreachable,
        name: "Sid’s iMac".into(),
        level: Some(Level::Reading),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
        guest_sees: Default::default(),
    };
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert!(view.read_with(vcx, |v, _| v.state.unreachable()));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    let (detail, message) = view.read_with(vcx, |v, _| {
        (
            v.state.book.detail.as_ref().map(|d| d.row.id),
            v.state.notices.message.clone(),
        )
    });
    assert_eq!(detail, Some(BookId(1)));
    assert_eq!(message, None);
}

#[test]
fn all_books_show_when_the_other_computer_goes_away_under_a_status_tab() {
    let mut cx = TestAppContext::single();
    let mut fake = books();
    let connected = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        ..Connection::this_mac("Sid’s iMac")
    };
    fake.connection = Connection {
        state: LinkState::Unreachable,
        ..connected.clone()
    };
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.server.connection = connected;
        let reading = StatusFilter::Is(ReadingStatus::CurrentlyReading);
        v.state.library.set_status_tab(Some(reading));
        v.state.library.rows.truncate(1);
        v.load_server(cx);
    });
    settle(vcx);
    let (away, books) =
        view.read_with(vcx, |v, _| (v.state.unreachable(), v.state.visible_books()));
    assert!(away);
    assert_eq!(books, 2);
}

#[test]
fn a_reload_keeps_the_book_screen_and_a_gone_book_leaves_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.reload_libraries(cx));
    settle(vcx);
    let (screen, selected, detail) = view.read_with(vcx, |v, _| {
        (
            v.state.screen,
            v.state.book.selected,
            v.state.book.detail.as_ref().map(|d| d.row.id),
        )
    });
    assert_eq!(screen, ryn_view::state::Screen::Book);
    assert_eq!(selected, Some(BookId(1)));
    assert_eq!(detail, Some(BookId(1)));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(99), cx));
    settle(vcx);
    let (screen, selected, message) = view.read_with(vcx, |v, _| {
        (
            v.state.screen,
            v.state.book.selected,
            v.state.notices.message.clone(),
        )
    });
    assert_eq!(screen, ryn_view::state::Screen::Library);
    assert_eq!(selected, None);
    assert_eq!(message, None);
}

fn strips() -> Fake {
    let book = |id, title, status, percent| {
        let mut r = row(id, title, &["Kazuo Ishiguro"]);
        r.status = status;
        r.percent_read = percent;
        detail(r)
    };
    use ReadingStatus::*;
    Fake::new(vec![
        book(1, "One", Some(CurrentlyReading), Some(50.0)),
        book(2, "Two", Some(CurrentlyReading), None),
        book(3, "Three", Some(DidNotFinish), None),
        book(4, "Four", Some(NextUp), None),
        book(5, "Five", Some(Read), None),
        book(6, "Six", None, None),
        book(7, "Seven", Some(ToRead), None),
    ])
}

#[test]
fn every_book_of_the_grid_has_a_strip_and_the_titles_of_a_row_align() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(&mut cx, strips(), Appearance::default(), 1280., 800.);
    let first = bounds(vcx, "tile 1");
    let first_title = f(bounds(vcx, "tile-title 1").top()) - f(first.top());
    for id in 1..=7u64 {
        let tile: &'static str = Box::leak(format!("tile {id}").into_boxed_str());
        let strip: &'static str = Box::leak(format!("tile-strip {id}").into_boxed_str());
        let title: &'static str = Box::leak(format!("tile-title {id}").into_boxed_str());
        let tile = bounds(vcx, tile);
        let strip = bounds(vcx, strip);
        let title = bounds(vcx, title);
        assert_eq!(tile.size.height, first.size.height, "{id}: {tile:?}");
        assert_eq!(
            f(title.top()) - f(tile.top()),
            first_title,
            "{id}: {title:?}"
        );
        assert_eq!(f(strip.size.height), 4., "{id}: {strip:?}");
        assert_eq!(strip.left(), tile.left(), "{id}: {strip:?}");
        assert_eq!(
            f(title.top()),
            f(strip.bottom()) + 4. + 10.,
            "{id}: {strip:?}"
        );
    }
    let tile = bounds(vcx, "tile 6");
    let strip = bounds(vcx, "tile-strip 6");
    assert_eq!(strip.size.width, tile.size.width, "{strip:?}");
}

#[test]
fn a_book_with_a_status_shows_its_shape_after_the_strip_without_the_choice() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(&mut cx, strips(), Appearance::default(), 1280., 800.);
    let shapes = vcx.update(|_, cx| ryn_ui::a11y::shapes(cx));
    assert!(!shapes, "the choice is off in this test");
    for id in [1u64, 2, 3, 4, 5, 7] {
        let strip: &'static str = Box::leak(format!("tile-strip {id}").into_boxed_str());
        let shape: &'static str = Box::leak(format!("tile-shape {id}").into_boxed_str());
        let strip = bounds(vcx, strip);
        let shape = bounds(vcx, shape);
        assert_eq!(f(shape.size.width), 12., "{id}: {shape:?}");
        let gap = f(shape.left()) - f(strip.right());
        assert!((gap - 6.).abs() <= 1., "{id}: {shape:?} after {strip:?}");
    }
    assert!(vcx.debug_bounds("tile-shape 6").is_none());
}

#[test]
fn each_tile_of_a_row_is_as_high_as_the_row() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![
        detail(row(
            1,
            "Tomorrow, and Tomorrow, and Tomorrow",
            &["Gabrielle Zevin"],
        )),
        detail(row(2, "Piranesi", &["Susanna Clarke"])),
    ]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    let long = bounds(vcx, "tile 1");
    let short = bounds(vcx, "tile 2");
    assert_eq!(f(short.top()), f(long.top()), "{short:?} beside {long:?}");
    assert_eq!(
        f(short.size.height),
        f(long.size.height),
        "{short:?} beside {long:?}"
    );
}

#[test]
fn the_fill_of_a_strip_follows_the_progress_and_is_a_stub_without_it() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(&mut cx, strips(), Appearance::default(), 1280., 800.);
    let track = f(bounds(vcx, "tile-strip 1").size.width);
    let width = |vcx: &mut gpui::VisualTestContext, name| f(bounds(vcx, name).size.width);
    let half = width(vcx, "tile-strip-fill 1");
    assert!((half - track / 2.).abs() <= 1., "{half} of {track}");
    assert_eq!(width(vcx, "tile-strip-fill 2"), 8.);
    assert_eq!(width(vcx, "tile-strip-fill 3"), 8.);
    let track = f(bounds(vcx, "tile-strip 5").size.width);
    let full = width(vcx, "tile-strip-fill 5");
    assert!((full - track).abs() <= 1., "{full} of {track}");
}

#[test]
fn next_up_is_a_dot_at_the_start_of_the_track() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(&mut cx, strips(), Appearance::default(), 1280., 800.);
    let track = bounds(vcx, "tile-strip 4");
    let dot = bounds(vcx, "tile-strip-fill 4");
    assert_eq!(f(dot.size.width), 8., "{dot:?}");
    assert_eq!(f(dot.size.height), 8., "{dot:?}");
    assert_eq!(dot.left(), track.left(), "{dot:?} on {track:?}");
    assert_eq!(f(dot.top()), f(track.top()) - 2., "{dot:?} on {track:?}");
}

#[test]
fn a_book_without_a_status_or_progress_has_nothing_in_its_slot() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(&mut cx, strips(), Appearance::default(), 1280., 800.);
    assert!(vcx.debug_bounds("tile-strip 6").is_some());
    assert!(vcx.debug_bounds("tile-strip-fill 6").is_none());
    assert!(vcx.debug_bounds("tile-strip-fill 7").is_none());
}

#[test]
fn the_setting_for_progress_under_covers_takes_the_strip_away() {
    let mut cx = TestAppContext::single();
    let appearance = Appearance {
        progress_under_covers: false,
        ..Appearance::default()
    };
    let (_view, vcx) = open(&mut cx, strips(), appearance, 1280., 800.);
    assert!(vcx.debug_bounds("tile-strip 1").is_none());
    assert!(vcx.debug_bounds("tile-strip 6").is_none());
}

#[test]
fn the_grid_starts_16_px_under_the_line_of_a_search() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.library.set_search("ishi");
        cx.notify();
    });
    settle(vcx);
    let line = bounds(vcx, "search-line");
    assert_eq!(f(line.size.height), 17., "{line:?}");
    let body = bounds(vcx, "library-body");
    assert_eq!(f(line.top()), f(body.top()) + 12., "{line:?} in {body:?}");
    let tile = bounds(vcx, "tile 1");
    assert_eq!(
        f(tile.top()),
        f(line.bottom()) + 16.,
        "{tile:?} under {line:?}"
    );
}

#[test]
fn a_result_of_the_search_is_52_px_high() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, window, cx| {
        v.focus_search(window, cx);
        v.state.library.set_search("ishi");
        v.state.library.extras.search_open = true;
        cx.notify();
    });
    let first = bounds(vcx, "search-result 0");
    let second = bounds(vcx, "search-result 1");
    assert_eq!(f(first.size.height), 52., "{first:?}");
    assert_eq!(
        f(second.top()) - f(first.top()),
        52.,
        "{second:?} after {first:?}"
    );
}

#[test]
fn what_comes_over_has_two_columns_with_a_gap_of_20_px() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.import_calibre(None, cx));
    let first = bounds(vcx, "import-keep 0");
    let second = bounds(vcx, "import-keep 1");
    let third = bounds(vcx, "import-keep 2");
    assert_eq!(f(first.size.width), 266., "{first:?}");
    assert_eq!(
        f(second.left() - first.left()),
        286.,
        "{first:?} {second:?}"
    );
    assert_eq!(f(third.left()), f(first.left()), "{third:?}");
    assert_eq!(f(third.top() - first.bottom()), 6., "{first:?} {third:?}");
}
