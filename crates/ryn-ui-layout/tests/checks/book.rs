use crate::book_remove_device::on_the_kobo;
use crate::common;

use std::time::Duration;

use common::*;
use gpui::accesskit::{Node, Role, Toggled};
use gpui::{Bounds, Focusable, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::window::Menu;
use ryn_view::state::{BookTab, Screen};

const PAD: f32 = 48.0;
const WELL_PAD_X: f32 = 20.;
const RATING_GAP: f32 = 16.;

fn book_screen(
    cx: &mut TestAppContext,
    fake: Fake,
    tab: BookTab,
    width: f32,
    height: f32,
) -> (
    gpui::Entity<ryn_ui::LibraryWindow>,
    &mut gpui::VisualTestContext,
) {
    let (view, vcx) = open(cx, fake, Appearance::default(), width, height);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.set_book_tab(tab, w, cx));
    (view, vcx)
}

#[test]
fn many_long_shelves_wrap_in_the_column() {
    let mut cx = TestAppContext::single();
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.row.shelves = (1..=8)
        .map(|n| format!("A long shelf name number {n}"))
        .collect();
    let (_view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![detail]),
        BookTab::Overview,
        960.,
        800.,
    );
    let main = bounds(vcx, "book-main");
    let shelves = bounds(vcx, "book-shelves");
    assert!(
        shelves.right() <= main.right(),
        "the shelves end at {:?}, the column at {:?}",
        shelves.right(),
        main.right()
    );
    assert!(f(shelves.size.height) > 20. + 10. + 28. + 8., "{shelves:?}");
}

#[test]
fn the_reading_well_keeps_its_figures_and_the_rating_in_the_column() {
    for width in [960., 1280.] {
        let mut cx = TestAppContext::single();
        let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
        detail.row.percent_read = Some(22.0);
        detail.row.rating = Some(16);
        let (_view, vcx) = book_screen(
            &mut cx,
            Fake::new(vec![detail]),
            BookTab::Overview,
            width,
            800.,
        );
        let main = bounds(vcx, "book-main");
        let well = bounds(vcx, "book-well");
        let rating = bounds(vcx, "book-rating");
        assert_eq!(well.right(), main.right(), "at {width} px");
        assert!(
            f(well.right() - rating.right()) >= 19.5,
            "at {width} px: {rating:?} in {well:?}"
        );
    }
}

#[test]
fn a_long_figure_never_goes_under_the_rating() {
    for width in [960., 1100., 1280.] {
        let mut cx = TestAppContext::single();
        let mut detail = detail(row(1, "Great Expectations", &["Charles Dickens"]));
        detail.row.percent_read = Some(0.0);
        detail.page_count = Some(751);
        detail.rest_of_book_estimate_seconds = Some(13 * 3600 + 20 * 60);
        let (_view, vcx) = book_screen(
            &mut cx,
            Fake::new(vec![detail]),
            BookTab::Overview,
            width,
            800.,
        );
        let well = bounds(vcx, "book-well");
        let rating = bounds(vcx, "book-rating");
        let last = bounds(vcx, "book-stat-value-3");
        let beside = f(last.right()) + 8. <= f(rating.left());
        let under = f(rating.top()) >= f(last.bottom());
        assert!(
            beside || under,
            "at {width} px: {last:?} reaches {rating:?}"
        );
        assert!(f(rating.right()) <= f(well.right()), "at {width} px");
        for index in 0..4 {
            let value = bounds(
                vcx,
                Box::leak(format!("book-stat-value-{index}").into_boxed_str()),
            );
            assert!(
                f(value.right()) <= f(well.right()) - 19.5,
                "at {width} px: value {index} {value:?} in {well:?}"
            );
        }
        if width >= 1280. {
            assert!(beside, "at {width} px the rating stays beside the figures");
        }
    }
}

#[test]
fn every_star_of_the_review_tab_has_a_box_of_32_at_the_same_place_for_a_part_of_a_star() {
    let places = |rating: u8| {
        let mut cx = TestAppContext::single();
        let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
        detail.row.rating = Some(rating);
        let (_view, vcx) = book_screen(
            &mut cx,
            Fake::new(vec![detail]),
            BookTab::Review,
            1280.,
            800.,
        );
        [
            "review-star-1",
            "review-star-2",
            "review-star-3",
            "review-star-4",
            "review-star-5",
        ]
        .map(|name| bounds(vcx, name))
    };
    let part = places(15);
    let full = places(16);
    for (a, b) in part.iter().zip(&full) {
        assert_eq!(a.origin, b.origin);
        assert_eq!(a.size, b.size);
        assert_eq!((f(a.size.width), f(a.size.height)), (32., 32.), "{a:?}");
    }
    for pair in full.windows(2) {
        assert_eq!(f(pair[1].left() - pair[0].right()), 2.);
    }
}

#[test]
fn the_pointer_over_a_part_of_a_star_shows_its_fill() {
    let mut cx = TestAppContext::single();
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.row.rating = Some(16);
    let (_view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![detail]),
        BookTab::Review,
        1280.,
        800.,
    );
    assert_eq!(vcx.debug_bounds("big-star-part"), None, "4 whole stars");
    let words = bounds(vcx, "review-rating-text");
    let star = bounds(vcx, "review-star-4");
    let part = bounds(vcx, "review-star-part-15");
    assert!(star.contains(&part.origin), "{part:?} in {star:?}");
    assert!(
        (f(part.size.width) * 4. - f(star.size.width)).abs() < 0.5,
        "a quarter of the star: {part:?} of {star:?}"
    );
    vcx.simulate_mouse_move(part.center(), None, gpui::Modifiers::none());
    settle(vcx);
    let fill = vcx
        .debug_bounds("big-star-part")
        .expect("the pointer shows 3¾ stars");
    assert_eq!(fill.origin, star.origin, "{fill:?} in {star:?}");
    assert_eq!(f(fill.size.width), 22.);
    let hovered = bounds(vcx, "review-rating-text");
    assert!(
        hovered.size.width > words.size.width,
        "3¾ of 5: {hovered:?}, 4 of 5: {words:?}"
    );
    let away = gpui::point(star.left(), star.top() - gpui::px(80.));
    vcx.simulate_mouse_move(away, None, gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(bounds(vcx, "review-rating-text"), words, "4 of 5 again");
}

type Step = fn(&gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext);

fn over_the_stars_of_an_unrated_book(
    cx: &mut TestAppContext,
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 4, Vec::new());
    let mut fake = two_books();
    for book in fake.details.lock().unwrap().iter_mut() {
        book.row.rating = None;
    }
    fake.reader = Some((reader_book("Middlemarch", &chapter, 0), chapter));
    let (view, vcx) = book_screen(cx, fake, BookTab::Review, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    assert_eq!(ratings_shown(vcx), [""; 0], "no rating");
    let part = bounds(vcx, "review-star-part-18").center();
    vcx.simulate_mouse_move(part, None, gpui::Modifiers::none());
    assert_eq!(
        ratings_shown(vcx),
        ["4½ of 5"],
        "the stars under the pointer"
    );
    (view, vcx)
}

fn ratings_shown(vcx: &mut VisualTestContext) -> Vec<String> {
    settle(vcx);
    read_texts(&tree(vcx), " of 5")
}

fn pointer_to_the_corner(vcx: &mut VisualTestContext) {
    let corner = gpui::point(gpui::px(1.), gpui::px(799.));
    vcx.simulate_mouse_move(corner, None, gpui::Modifiers::none());
    settle(vcx);
}

#[test]
fn the_review_does_not_show_the_stars_under_the_pointer_after_the_user_left_it() {
    let show_review: Step = |view, vcx| {
        update(view, vcx, |v, w, cx| v.set_book_tab(BookTab::Review, w, cx));
    };
    let ways: [(&str, Step, Step); 3] = [
        (
            "the next book",
            |_, vcx| press(vcx, &shortcut("cmd-[")),
            |view, vcx| update(view, vcx, |v, _, cx| v.select_book(BookId(2), cx)),
        ),
        (
            "another tab",
            |view, vcx| {
                update(view, vcx, |v, w, cx| {
                    v.set_book_tab(BookTab::Details, w, cx)
                })
            },
            |_, _| {},
        ),
        (
            "the reader",
            |view, vcx| update(view, vcx, |v, w, cx| v.open_reader(w, cx)),
            |view, vcx| {
                update_reader(view, vcx, |r, _, cx| r.close_book(cx));
                let tab = view.read_with(vcx, |v, _| v.state.shown_book_tab());
                assert_eq!(tab, BookTab::Review);
            },
        ),
    ];
    for (way, leave, come_back) in ways {
        let mut cx = TestAppContext::single();
        let (view, vcx) = over_the_stars_of_an_unrated_book(&mut cx);
        leave(&view, vcx);
        pointer_to_the_corner(vcx);
        come_back(&view, vcx);
        show_review(&view, vcx);
        assert_eq!(ratings_shown(vcx), [""; 0], "{way}");
    }
}

#[test]
fn the_device_row_keeps_its_remove_button_in_the_column() {
    for width in [960., 1600.] {
        let mut cx = TestAppContext::single();
        let mut fake = Fake::new(vec![long_detail(row(1, "Middlemarch", &["George Eliot"]))]);
        fake = on_the_kobo(fake);
        let (_view, vcx) = book_screen(&mut cx, fake, BookTab::Details, width, 800.);
        let main = bounds(vcx, "book-main");
        let device = bounds(vcx, "book-device-row 0");
        assert!(device.right() <= main.right(), "at {width} px: {device:?}");
        // At 960 px, the text of these tests (0.6 em a letter) leaves no room for the name of the
        // device, and the button goes under the value.
        if width > 960. {
            assert_eq!(f(device.size.height), 50., "at {width} px: {device:?}");
        }
    }
}

#[test]
fn the_language_row_names_the_downloaded_voice_of_the_book() {
    let mut cx = TestAppContext::single();
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.row.languages = vec!["eng".into()];
    book.voice.chosen = Some("natural-emma".into());
    let mut fake = Fake::new(vec![book]);
    let emma = VoiceOption {
        id: "natural-emma".into(),
        name: "Emma".into(),
        tag: "en-GB".into(),
        accent: "British".into(),
        quality: VoiceQuality::Natural,
        pack: "natural".into(),
        ready: false,
        prepares_ahead: false,
        min_words: 0,
    };
    let english = SpeakLanguage {
        language: "en".into(),
        voice: None,
        chosen: false,
        voices: vec![emma],
        offer: None,
    };
    fake.speak_languages = [("eng".to_owned(), english)].into();
    let (_view, vcx) = book_screen(&mut cx, fake, BookTab::Details, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let rows: Vec<String> = nodes
        .values()
        .map(|n| name(&nodes, n))
        .filter(|n| n.contains("voice:"))
        .collect();
    assert!(
        rows.iter()
            .any(|r| r.contains("voice: Emma, chosen by you")),
        "{rows:?}"
    );
}

fn literary() -> BookDetail {
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.section = BookSection {
        automatic: Genre::LiteraryFiction,
        chosen: None,
    };
    detail
}

#[test]
fn change_in_the_details_tab_opens_the_section_menu_under_its_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![literary()]),
        BookTab::Details,
        1280.,
        880.,
    );
    let row = bounds(vcx, "book-section-row");
    let change = bounds(vcx, "book-section-change");
    assert!(change.right() <= row.right(), "{change:?} in {row:?}");
    update(&view, vcx, |v, window, cx| v.change_section(window, cx));
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open());
        assert_eq!(v.desk.menu, Some(Menu::Section));
    });
    let body = bounds(vcx, "edit-body");
    let choice = bounds(vcx, "edit-section-choice");
    let menu = bounds(vcx, "section-menu");
    assert!(
        choice.top() >= body.top() && choice.bottom() <= body.bottom(),
        "{choice:?} in {body:?}"
    );
    assert_eq!(f(menu.size.width), f(choice.size.width), "{menu:?}");
    assert_eq!(f(menu.left()), f(choice.left()), "{menu:?}");
    assert_eq!(
        f(menu.top()) - f(choice.bottom()),
        3.,
        "{menu:?} {choice:?}"
    );
    assert!(f(menu.bottom()) <= 872., "{menu:?}");
}

#[test]
fn a_guest_sees_the_section_without_change() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![literary()]);
    fake.connection = Connection {
        level: Some(Level::Guest),
        ..another_mac()
    };
    let (view, vcx) = book_screen(&mut cx, fake, BookTab::Details, 1280., 800.);
    view.read_with(vcx, |v, _| assert_eq!(v.state.level(), Level::Guest));
    bounds(vcx, "book-section-row");
    assert!(vcx.debug_bounds("book-section-change").is_none());
    update(&view, vcx, |v, window, cx| v.change_section(window, cx));
    view.read_with(vcx, |v, _| assert!(!v.edit_open()));
}

#[test]
fn the_remove_alert_is_300_px_wide_in_the_middle_of_the_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
        BookTab::Overview,
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| {
        v.state.book.confirm_remove = true;
        cx.notify();
    });
    let alert = bounds(vcx, "remove-alert");
    assert_eq!(f(alert.size.width), 300.);
    let middle = f(alert.left()) + 150.;
    assert!((middle - 640.).abs() < 0.5, "{alert:?}");
    let middle = f(alert.top()) + f(alert.size.height) / 2.;
    assert!((middle - 400.).abs() < 0.5, "{alert:?}");
}

pub const LONG_TEXT: &str = "A provincial town, a young idealist who marries the wrong scholar, and a doctor who means to reform medicine. Eliot follows a whole community through the years before the Reform Act, and asks how much one ordinary life can change. ";

fn sweep_detail() -> BookDetail {
    let title =
        "Middlemarch: A Study of Provincial Life, in Eight Books, with an Introduction and Notes";
    let mut row = row(1, title, &["George Eliot", "Rosemary Ashton"]);
    row.highlights = 3;
    row.shelves = vec!["Victorian".into(), "Book club 2026".into()];
    let chapter = "Book II · Chapter 20 · In which Dorothea, newly married, finds Rome a city of visible history and weeps in her rooms on the Via Sistina";
    let mut annotations = vec![
        highlight("a", chapter),
        highlight("b", chapter),
        highlight(
            "c",
            "Book III · Chapter 21 · Waiting for Death, and a long talk about it",
        ),
    ];
    annotations[1].note = Some(LONG_TEXT.repeat(2));
    annotations[2].note = Some(LONG_TEXT.into());
    BookDetail {
        description: Some(LONG_TEXT.repeat(3)),
        review: Some(LONG_TEXT.repeat(2)),
        annotations,
        ..long_detail(row)
    }
}

struct Tab {
    tab: BookTab,
    detail: fn() -> BookDetail,
    height: f32,
    content: &'static str,
    last: &'static str,
}

const OVERVIEW: Tab = Tab {
    tab: BookTab::Overview,
    detail: sweep_detail,
    height: 800.,
    content: "book-overview",
    last: "book-history",
};
const OVERVIEW_SHORT_TEXT: Tab = Tab {
    detail: || BookDetail {
        description: Some("A short description, one line, about four hundred.".into()),
        ..sweep_detail()
    },
    height: 500.,
    ..OVERVIEW
};
const REVIEW: Tab = Tab {
    tab: BookTab::Review,
    detail: sweep_detail,
    height: 500.,
    content: "book-review-tab",
    last: "book-review-tab",
};
const DETAILS: Tab = Tab {
    tab: BookTab::Details,
    detail: sweep_detail,
    height: 800.,
    content: "book-details",
    last: "book-details-end",
};
const HIGHLIGHTS: Tab = Tab {
    tab: BookTab::Highlights,
    detail: sweep_detail,
    height: 800.,
    content: "annotations-list",
    last: "highlight 2",
};

/// One window serves all the widths: the opening of the book takes most of the time of a width.
fn assert_ends_at_its_last_child(tab: &Tab, widths: impl IntoIterator<Item = u32>) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![(tab.detail)()]),
        tab.tab,
        960.,
        tab.height,
    );
    let mut errors = Vec::new();
    for width in widths {
        resize_to_end(&view, vcx, width as f32, tab.height);
        let [page, main, content, last] = bottoms(vcx, tab);
        if main != last || content != last || (last + PAD - page).abs() >= 0.5 {
            errors.push(format!(
                "{width} px: last child {last}, content {content}, column {main}, page {page}"
            ));
        }
    }
    assert!(
        errors.is_empty(),
        "{:?}: {} widths do not end at the last child, for example:\n{}",
        tab.tab,
        errors.len(),
        errors[..errors.len().min(12)].join("\n")
    );
}

/// The three tests of a tab try each width up to 1320 px, where the column has its largest width
/// (`ryn_ui::book::screen::book_columns`).
macro_rules! ends_at_its_last_child {
    ($($name:ident $tab:ident,)*) => {
        $(mod $name {
            use super::*;

            #[test]
            fn at_each_narrow_width() {
                assert_ends_at_its_last_child(&$tab, 960..=1080);
            }

            #[test]
            fn at_each_middle_width() {
                assert_ends_at_its_last_child(&$tab, 1081..=1200);
            }

            #[test]
            fn at_each_wide_width() {
                assert_ends_at_its_last_child(&$tab, (1201..=1320).chain([1600]));
            }
        })*
    };
}

ends_at_its_last_child! {
    the_overview_tab_ends_at_its_last_child OVERVIEW,
    the_overview_tab_with_a_short_text_ends_at_its_last_child OVERVIEW_SHORT_TEXT,
    the_review_tab_ends_at_its_last_child REVIEW,
    the_details_tab_ends_at_its_last_child DETAILS,
    the_highlights_tab_ends_at_its_last_child HIGHLIGHTS,
}

#[test]
fn a_long_description_ends_above_the_shelves() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![sweep_detail()]),
        BookTab::Overview,
        960.,
        800.,
    );
    for width in [960_u32, 1100, 1280, 1600] {
        resize_to_end(&view, vcx, width as f32, 800.);
        let description = bounds(vcx, "book-description");
        let shelves = bounds(vcx, "book-shelves");
        assert!(
            description.bottom() <= shelves.top(),
            "{width} px: {description:?} over {shelves:?}"
        );
    }
}

#[test]
fn the_rating_of_the_well_draws_a_part_of_a_star_as_the_left_part_of_a_star() {
    let mut cx = TestAppContext::single();
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.row.rating = Some(16);
    let (view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![book]),
        BookTab::Overview,
        1280.,
        800.,
    );
    assert_eq!(vcx.debug_bounds("star-part"), None, "4 whole stars");
    for (rating, share) in [(13, 0.25), (14, 0.5), (15, 0.75)] {
        update(&view, vcx, |v, _, cx| v.set_rating(Some(rating), cx));
        let well = bounds(vcx, "book-rating");
        let part = bounds(vcx, "star-part");
        let star = bounds(vcx, "star-part-of");
        assert!(well.contains(&part.origin), "{part:?} in {well:?}");
        assert_eq!(part.origin, star.origin, "{rating} quarters");
        assert_eq!(part.size.height, star.size.height, "{rating} quarters");
        assert!(
            (f(part.size.width) - share * f(star.size.width)).abs() <= 0.5,
            "{rating} quarters: {part:?} of {star:?}"
        );
    }
}

#[test]
fn the_underline_of_the_shown_tab_ends_on_the_rule_of_the_tabs() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
        BookTab::Overview,
        1280.,
        800.,
    );
    let bar = bounds(vcx, "book-tabs");
    let rule = bounds(vcx, "tab-bar-rule");
    let shown = bounds(vcx, "book-tab-0");
    assert_eq!(f(rule.size.height), 1., "{rule:?}");
    assert_eq!(
        (f(rule.left()), f(rule.right()), f(rule.bottom())),
        (f(bar.left()), f(bar.right()), f(bar.bottom())),
        "{rule:?} in {bar:?}"
    );
    assert_eq!(f(shown.bottom()), f(rule.bottom()), "{shown:?}");
}

#[test]
fn the_colour_chips_start_18_px_under_the_tabs() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![sweep_detail()]),
        BookTab::Highlights,
        1280.,
        800.,
    );
    let tabs = bounds(vcx, "book-tabs");
    let chips = bounds(vcx, "highlight-chips");
    assert_eq!(
        f(chips.top()) - f(tabs.bottom()),
        18.,
        "{chips:?} under {tabs:?}"
    );
}

#[test]
fn with_larger_text_the_figures_of_the_well_pack_at_the_left_28_px_apart() {
    let mut cx = TestAppContext::single();
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.row.percent_read = Some(22.0);
    detail.row.rating = Some(16);
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = LargerText::Percent125;
    let (view, vcx) = open(&mut cx, Fake::new(vec![detail]), appearance, 1600., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    let well = bounds(vcx, "book-well");
    let stats =
        ["book-stat-0", "book-stat-1", "book-stat-2", "book-stat-3"].map(|name| bounds(vcx, name));
    assert_eq!(
        f(stats[0].left()),
        f(well.left()) + 20.,
        "{:?} in {well:?}",
        stats[0]
    );
    for pair in stats.windows(2) {
        assert_eq!(f(pair[0].top()), f(pair[1].top()), "one row: {pair:?}");
        assert_eq!(
            f(pair[1].left()) - f(pair[0].right()),
            28.,
            "28 px apart: {pair:?}"
        );
    }
}

#[test]
fn with_larger_text_the_rating_stays_beside_the_figures_that_leave_room() {
    let mut cx = TestAppContext::single();
    let mut detail = detail(row(1, "Middlemarch", &["George Eliot"]));
    detail.row.percent_read = Some(22.0);
    detail.row.rating = Some(16);
    let mut appearance = Appearance::default();
    appearance.accessibility.larger_text = LargerText::Percent125;
    let (view, vcx) = open(&mut cx, Fake::new(vec![detail]), appearance, 2400., 1200.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    let mut beside_at = |width: i32| -> Option<bool> {
        vcx.simulate_resize(gpui::size(gpui::px(width as f32), gpui::px(1200.)));
        let (first, last) = (bounds(vcx, "book-stat-0"), bounds(vcx, "book-stat-3"));
        let (well, rating) = (bounds(vcx, "book-well"), bounds(vcx, "book-rating"));
        if last.top() > first.top() {
            return None;
        }
        let beside = rating.top() < last.bottom();
        let room = f(well.right()) - WELL_PAD_X - f(last.right());
        let fits = room >= RATING_GAP + f(rating.size.width);
        assert_eq!(beside, fits, "{width}: {room} px of room, {rating:?}");
        Some(beside)
    };
    let widths: Vec<i32> = (1100..=2400).step_by(100).collect();
    let places: Vec<Option<bool>> = widths.iter().map(|w| beside_at(*w)).collect();
    let change = places
        .windows(2)
        .position(|pair| pair == [Some(false), Some(true)])
        .expect("the rating goes from under the figures to beside them");
    let (mut under, mut beside) = (widths[change], widths[change + 1]);
    while beside - under > 1 {
        let middle = (under + beside) / 2;
        if beside_at(middle) == Some(true) {
            beside = middle;
        } else {
            under = middle;
        }
    }
}

#[test]
fn the_comma_between_two_authors_is_its_own_text_between_the_links() {
    let mut cx = TestAppContext::single();
    let authors = detail(row(
        1,
        "The Lantern Keeper",
        &["Mira Okafor", "Tomas Lindqvist"],
    ));
    let (_view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![authors]),
        BookTab::Overview,
        1280.,
        800.,
    );
    let first = bounds(vcx, "book-author-0");
    let comma = bounds(vcx, "book-author-comma-0");
    let second = bounds(vcx, "book-author-1");
    assert_eq!(f(comma.left()), f(first.right()), "{comma:?}");
    assert_eq!(f(second.left()), f(comma.right()), "{second:?}");
    assert!(
        (f(first.size.width) - 11. * 0.6 * 16.).abs() < 0.5,
        "{first:?}"
    );
    assert!(vcx.debug_bounds("book-author-comma-1").is_none());
}

#[test]
fn the_note_editor_of_a_short_note_is_76_px_high() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = book_screen(
        &mut cx,
        Fake::new(vec![sweep_detail()]),
        BookTab::Highlights,
        1280.,
        800.,
    );
    update(&view, vcx, |v, w, cx| v.edit_annotation(0, w, cx));
    let editor = bounds(vcx, "note-editor 0");
    assert_eq!(f(editor.size.height), 76., "{editor:?}");
}

fn resize_to_end(
    view: &gpui::Entity<ryn_ui::LibraryWindow>,
    vcx: &mut gpui::VisualTestContext,
    width: f32,
    height: f32,
) {
    view.update(vcx, |v, _| v.scroll_book_to_end());
    vcx.simulate_resize(gpui::size(gpui::px(width), gpui::px(height)));
}

fn bottoms(vcx: &mut VisualTestContext, tab: &Tab) -> [f32; 4] {
    ["book-page", "book-main", tab.content, tab.last].map(|name| f(bounds(vcx, name).bottom()))
}

/// Not `bottoms`: after a scroll to the end, they are the same for each height of the content.
fn boxes(vcx: &mut VisualTestContext, tab: &Tab) -> [(&'static str, Bounds<Pixels>); 6] {
    [
        "book-page",
        "book-main",
        tab.content,
        tab.last,
        "book-well",
        "book-rating",
    ]
    .map(|name| (name, bounds(vcx, name)))
}

/// `assert_ends_at_its_last_child` resizes one window: this test proves that it has the layout of a
/// new window of that width.
#[test]
fn a_resized_book_screen_has_the_layout_of_a_new_one() {
    for tab in [&OVERVIEW, &REVIEW, &DETAILS, &HIGHLIGHTS] {
        let mut cx = TestAppContext::single();
        let books = || Fake::new(vec![(tab.detail)()]);
        let (view, vcx) = book_screen(&mut cx, books(), tab.tab, 1900., 800.);
        for width in [961., 1900., 1023., 1417.] {
            resize_to_end(&view, vcx, width, 800.);
            let resized = boxes(vcx, tab);
            let mut new_cx = TestAppContext::single();
            let (new_view, new_vcx) = book_screen(&mut new_cx, books(), tab.tab, width, 800.);
            update(&new_view, new_vcx, |v, _, _| v.scroll_book_to_end());
            redraw(new_vcx);
            let new = boxes(new_vcx, tab);
            assert_eq!(resized, new, "{:?} at {width} px: resized, new", tab.tab);
        }
    }
}

fn another_mac() -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7461".into(),
        },
        level: Some(Level::Admin),
        ..Connection::this_mac("Mac A")
    }
}

#[test]
fn the_rating_of_the_well_gives_the_focus_to_the_slider_after_the_tab_shows() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, middlemarch_on_shelves());
    assert!(tab_to(vcx, "Your rating:", 20), "Tab reaches the rating");
    let rating = focused_node(vcx).expect("the focus");
    assert_eq!(
        (rating.role(), rating.label()),
        (Role::Button, Some("Your rating: 4 of 5 stars"))
    );
    assert!(rating.description().is_some(), "{rating:?}");
    press(vcx, "enter");
    let nodes = tree(vcx);
    let review = with_role(&nodes, Role::Tab)
        .into_iter()
        .find(|(_, n)| n.starts_with("Review"))
        .map(|(tab, _)| tab.is_selected());
    assert_eq!(review, Some(Some(true)), "the Review tab shows");
    let now = focused(vcx);
    assert!(
        now.as_ref().is_some_and(|(r, _)| *r != Role::Slider),
        "the slider took the focus with the new tab: {now:?}"
    );
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    assert_eq!(focused(vcx), Some((Role::Slider, "Your rating".to_owned())));
}

#[test]
fn the_bar_of_the_well_is_hidden_and_each_figure_is_one_text() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, middlemarch_on_shelves());
    let nodes = tree(vcx);
    let bars: Vec<&Node> = nodes
        .values()
        .filter(|n| n.role() == Role::ProgressIndicator && n.label().is_none())
        .collect();
    assert!(bars.is_empty(), "a bar without a name: {bars:?}");
    let labels: Vec<String> = nodes
        .values()
        .filter(|n| matches!(n.role(), Role::Label | Role::Button))
        .filter_map(|n| n.label().map(str::to_owned))
        .collect();
    assert!(labels.iter().any(|l| l == "22% read"), "{labels:?}");
    assert!(labels.iter().any(|l| l.ends_with(" of 880")), "{labels:?}");
    assert!(
        labels.iter().any(|l| l.ends_with(" time read")),
        "{labels:?}"
    );
    assert!(labels.iter().any(|l| l.ends_with(" left")), "{labels:?}");
    let loose: Vec<String> = nodes
        .values()
        .filter_map(|n| n.label().or(n.value()))
        .filter(|w| ["read", "time read", "left", "22%"].contains(&w.trim()))
        .map(str::to_owned)
        .collect();
    assert!(loose.is_empty(), "loose texts of the figures: {loose:?}");
}

#[test]
fn the_status_button_says_that_the_book_has_no_status() {
    let mut cx = TestAppContext::single();
    let mut iliad = row(1, "The Iliad", &["Homer"]);
    iliad.status = None;
    let (_view, vcx) = open_page(&mut cx, Fake::new(vec![detail(iliad)]));
    let nodes = tree(vcx);
    let buttons = with_role(&nodes, Role::Button);
    assert!(
        buttons.iter().any(|(_, n)| n == "Set status, No status"),
        "{:?}",
        buttons.iter().map(|(_, n)| n).collect::<Vec<_>>()
    );
}

#[test]
fn available_offline_is_a_check_box_of_the_menu() {
    let mut cx = TestAppContext::single();
    let mut books = middlemarch_on_shelves();
    books.connection = another_mac();
    let stored = books.stored_changes.clone();
    let (view, vcx) = open_page(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    let nodes = tree(vcx);
    let (id, item) = nodes
        .iter()
        .find(|(_, n)| n.label() == Some(ryn_text::text!("book-available-offline")))
        .expect("the item Available offline");
    assert_eq!(item.role(), Role::MenuItemCheckBox);
    assert_eq!(item.toggled(), Some(Toggled::False));
    assert_eq!(
        item.description(),
        Some(ryn_text::text!("book-offline-keeps"))
    );
    a11y_press(vcx, *id);
    assert_eq!(*stored.lock().unwrap(), ["offline 1: true"]);
}

#[test]
fn the_end_of_available_offline_is_said() {
    let mut cx = TestAppContext::single();
    let mut books = middlemarch_on_shelves();
    books.connection = another_mac();
    let (view, vcx) = open_page(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.set_available_offline(true, cx));
    let heard = said(vcx);
    assert!(
        heard
            .iter()
            .any(|s| s == ryn_text::text!("book-offline-kept")),
        "{heard:?}"
    );
}

#[test]
fn send_to_device_names_the_format_of_the_copy() {
    let mut cx = TestAppContext::single();
    let mut books = middlemarch_on_shelves();
    books.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: "/Volumes/KOBOeReader".into(),
        model: Some("Kobo Libra Colour".into()),
        kind: DeviceKind::Kobo,
        ..Default::default()
    }];
    let (view, vcx) = open_page(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    let nodes = tree(vcx);
    let item = nodes
        .values()
        .find(|n| n.role() == Role::MenuItem && n.label() == Some(ryn_text::text!("book-send")))
        .expect("the item Send to device");
    let description = item.description().unwrap_or_default();
    assert!(
        description.starts_with("Kobo Libra Colour")
            && description.contains("KEPUB")
            && description.contains("Options for this device"),
        "{description:?}"
    );
}

#[test]
fn only_the_first_shelf_says_the_key_to_the_field_of_a_new_shelf() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, middlemarch_on_shelves());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Shelves, cx));
    let (role, name, hint) = focused_described(vcx).expect("the focus");
    assert_eq!((role, name.as_str()), (Role::MenuItemCheckBox, "Book club"));
    let hint = hint.unwrap_or_default();
    assert!(hint.contains("Down after the last shelf"), "{hint:?}");
    press(vcx, "down");
    assert_eq!(
        focused_described(vcx),
        Some((Role::MenuItemCheckBox, "favorites".into(), None))
    );
    press(vcx, "down");
    assert_eq!(focused(vcx).map(|(r, _)| r), Some(Role::TextInput));
}

#[test]
fn remove_from_device_gives_the_focus_to_the_details_tab() {
    let mut cx = TestAppContext::single();
    let mut books = middlemarch_on_shelves();
    books = on_the_kobo(books);
    let (view, vcx) = open_page(&mut cx, books);
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Details, window, cx)
    });
    assert!(
        tab_to(vcx, "Remove Middlemarch from Kobo Clara 2E (KEPUB)", 40),
        "Tab reaches Remove from device"
    );
    press(vcx, "enter");
    assert!(
        press_to(vcx, "tab", 4, Role::Button, "Remove without syncing"),
        "Tab reaches the danger button of the alert: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::Tab && n.starts_with("Details")),
        "{now:?}"
    );
}

#[test]
fn a_page_that_only_holds_its_menu_says_nothing_and_leaves_with_the_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch_on_shelves());
    let speaks = |vcx: &mut VisualTestContext| {
        let heard = said(vcx);
        heard.iter().any(|s| s.starts_with("The page of"))
    };
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("Middle");
    settle(vcx);
    press(vcx, "shift-f10");
    let shown =
        |vcx: &mut VisualTestContext| view.read_with(vcx, |v, _| (v.state.screen, v.desk.menu));
    assert_eq!(shown(vcx), (Screen::Book, Some(Menu::More)));
    assert!(!speaks(vcx), "with the menu: {:?}", said(vcx));
    press(vcx, "escape");
    assert_eq!(shown(vcx), (Screen::Library, None), "Escape");
    assert!(!speaks(vcx), "after the menu: {:?}", said(vcx));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    assert!(speaks(vcx), "a page that opened: {:?}", said(vcx));
}

#[test]
fn the_buttons_of_the_files_name_their_file() {
    let mut cx = TestAppContext::single();
    let mut middlemarch = detail(row(1, "Middlemarch", &["George Eliot"]));
    middlemarch.files = vec![FileInfo {
        format: Format::Epub,
        path: "/books/Middlemarch.epub".into(),
        content_hash: "0".repeat(64),
        size: 1_200_000,
        original_name: Some("Middlemarch.epub".into()),
        converted_from: None,
        added: None,
    }];
    let mut books = Fake::new(vec![middlemarch]);
    books = on_the_kobo(books);
    let (view, vcx) = open_page(&mut cx, books);
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Details, window, cx)
    });
    let nodes = tree(vcx);
    let buttons: Vec<String> = with_role(&nodes, Role::Button)
        .into_iter()
        .map(|(_, n)| n)
        .collect();
    let show = format!(
        "{}: File, EPUB",
        ryn_text::text!("book-file-show-in-finder")
    );
    assert!(buttons.contains(&show), "{show:?} in {buttons:?}");
    assert!(
        buttons.contains(&"Remove Middlemarch from Kobo Clara 2E (KEPUB)".to_owned()),
        "{buttons:?}"
    );
}

fn key_onto(vcx: &mut VisualTestContext, key: &str, wanted: &(Role, String), most: usize) -> bool {
    for _ in 0..most {
        press(vcx, key);
        if focused(vcx).as_ref() == Some(wanted) {
            return true;
        }
    }
    false
}

#[test]
fn the_menu_key_opens_the_menu_of_the_book_only_in_the_body_of_its_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, middlemarch(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    let read = focused(vcx).expect("the first action of the page has the focus");
    assert!(read.1.contains("Middlemarch"), "{read:?}");

    let back = (Role::Button, "Back to the library".to_owned());
    assert!(
        key_onto(vcx, "shift-tab", &back, 20),
        "Shift-Tab reaches Back to the library"
    );
    press(vcx, "shift-f10");
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), None);
    assert_eq!(focused(vcx), Some(back));

    assert!(key_onto(vcx, "tab", &read, 20), "Tab reaches {read:?}");
    press(vcx, "shift-f10");
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), Some(Menu::More));
}

#[test]
fn escape_and_the_key_back_on_the_page_of_a_book_give_the_focus_back_to_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches Middlemarch");
    for key in ["escape", &shortcut("cmd-[")] {
        press(vcx, "enter");
        assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
        press(vcx, key);
        let back = focused(vcx);
        assert!(
            back.as_ref()
                .is_some_and(|(_, n)| n.starts_with("Middlemarch, by George Eliot")),
            "{key}: {back:?}"
        );
    }
}

#[test]
fn the_author_and_the_shelves_of_a_page_say_what_they_do() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, victorian_library());
    let nodes = tree(vcx);
    let buttons = with_role(&nodes, Role::Button);
    let author = buttons
        .iter()
        .find(|(_, n)| n == "George Eliot")
        .expect("the author");
    assert!(author.0.description().is_some());
    let shelf = buttons
        .iter()
        .find(|(_, n)| n == "Victorian")
        .expect("the shelf");
    assert_eq!(shelf.0.toggled(), None, "the chip is no toggle");
    assert!(shelf.0.description().is_some());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Shelves, cx));
    let nodes = tree(vcx);
    let victorian = with_role(&nodes, Role::MenuItemCheckBox)
        .into_iter()
        .find(|(_, n)| n == "Victorian")
        .expect("the shelf in the menu");
    assert_eq!(victorian.0.toggled(), Some(Toggled::True));
    assert!(with_role(&nodes, Role::MenuItemRadio).is_empty());
}

#[test]
fn the_author_of_a_page_gives_the_focus_to_the_books() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, victorian_library());
    assert!(tab_to(vcx, "George Eliot", 80), "Tab reaches the author");
    press(vcx, "enter");
    let books = focused(vcx);
    assert!(
        books
            .as_ref()
            .is_some_and(|(_, n)| n.starts_with("Middlemarch, by George Eliot")),
        "{books:?}"
    );
    assert!(
        said(vcx).iter().any(|s| s.starts_with("Showing")),
        "the line of the filter is spoken: {:?}",
        said(vcx)
    );
}

#[test]
fn the_tabs_of_the_page_of_a_book_are_one_stop_and_the_arrows_show_the_next() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, victorian_library());
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::TabList)
            .iter()
            .any(|(n, _)| n.label() == Some("Sections of the book")),
        "the row of tabs has a name"
    );
    assert!(tab_to(vcx, "Overview", 40), "Tab reaches the shown tab");
    press(vcx, "right");
    let tab = focused(vcx);
    assert!(
        tab.as_ref()
            .is_some_and(|(r, n)| *r == Role::Tab && n.starts_with("Highlights")),
        "{tab:?}"
    );
    let nodes = tree(vcx);
    let highlights = with_role(&nodes, Role::Tab)
        .into_iter()
        .find(|(_, n)| n.starts_with("Highlights"))
        .expect("the tab Highlights");
    assert_eq!(highlights.0.is_selected(), Some(true));
    press(vcx, "tab");
    let next = focused(vcx);
    assert!(
        next.as_ref().is_some_and(|(r, _)| *r != Role::Tab),
        "Tab leaves the row: {next:?}"
    );
}

#[test]
fn a_new_status_is_said_once_by_the_status_button() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, victorian_library());
    assert!(tab_to(vcx, "Status:", 20), "Tab reaches the status");
    press(vcx, "enter");
    assert!(tab_to(vcx, "Next up", 10), "the menu has Next up");
    press(vcx, "enter");
    assert!(
        !said(vcx).iter().any(|s| s == "Status: Next up"),
        "the page says the status too: {:?}",
        said(vcx)
    );
    let back = focused(vcx);
    assert!(
        back.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Status:")),
        "{back:?}"
    );
}

#[test]
fn the_page_says_its_book_once_and_not_again_after_a_change() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, victorian_library());
    let opened = "The page of Middlemarch, by George Eliot, status Reading, 22 %";
    assert!(said(vcx).iter().any(|s| s == opened), "{:?}", said(vcx));
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Continue reading Middlemarch".to_owned()))
    );
    update(&view, vcx, |v, _, cx| {
        if let Some(detail) = v.state.book.detail.as_mut() {
            detail.row.status = Some(ReadingStatus::Read);
            detail.row.percent_read = Some(100.0);
        }
        cx.notify();
    });
    let now = said(vcx);
    assert!(now.iter().any(|s| s == opened), "{now:?}");
    assert!(
        !now.iter().any(
            |s| s.starts_with("The page of Middlemarch, by George Eliot, status Read")
                && s != opened
        ),
        "{now:?}"
    );
}

fn next_up_books_with_a_reader() -> Fake {
    let chapter = chapter(PROSE, 4, Vec::new());
    let mut fake = two_books();
    for book in fake.details.lock().unwrap().iter_mut() {
        book.row.status = Some(ReadingStatus::NextUp);
        book.row.percent_read = None;
    }
    fake.reader = Some((reader_book("Middlemarch", &chapter, 0), chapter));
    fake
}

fn said_of_the_page(vcx: &mut VisualTestContext) -> Vec<String> {
    let mut heard = said(vcx);
    heard.retain(|s| s.starts_with("The page of"));
    heard
}

#[test]
fn the_page_says_the_status_and_the_progress_after_the_reading() {
    let mut cx = TestAppContext::single();
    let fake = next_up_books_with_a_reader();
    let (details, on_close) = (fake.details.clone(), fake.on_close.clone());
    let (view, vcx) = open_page(&mut cx, fake);
    assert_eq!(
        said_of_the_page(vcx),
        ["The page of Middlemarch, by George Eliot, status Next up"]
    );
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    let others = vcx.executor();
    *on_close.lock().unwrap() = Some(Box::new(move || {
        others.run_until_parked();
        for book in details.lock().unwrap().iter_mut() {
            book.row.status = Some(ReadingStatus::CurrentlyReading);
            book.row.percent_read = Some(40.0);
        }
    }));
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    assert_eq!(
        said_of_the_page(vcx),
        ["The page of Middlemarch, by George Eliot, status Reading, 40 %"]
    );
}

#[test]
fn the_page_says_its_book_after_the_reader_if_the_book_does_not_load() {
    let mut cx = TestAppContext::single();
    let fake = next_up_books_with_a_reader();
    let book_fails = fake.book_fails.clone();
    let (view, vcx) = open_page(&mut cx, fake);
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    *book_fails.lock().unwrap() = true;
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    assert_eq!(
        said_of_the_page(vcx),
        ["The page of Middlemarch, by George Eliot, status Next up"]
    );
}

fn choose_did_not_finish(vcx: &mut VisualTestContext) {
    assert!(
        press_to(vcx, "down", 30, Role::MenuItem, "Status"),
        "Down reaches Status: {:?}",
        focused(vcx)
    );
    press(vcx, "right");
    assert!(
        press_to(vcx, "down", 10, Role::MenuItemRadio, "Did not finish"),
        "Down reaches Did not finish: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
}

fn says_did_not_finish(vcx: &mut VisualTestContext) -> bool {
    said(vcx).iter().any(|s| s == "Status: Did not finish")
}

#[test]
fn a_change_that_the_page_said_is_not_said_again_after_the_reader() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, next_up_books_with_a_reader());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    choose_did_not_finish(vcx);
    assert!(says_did_not_finish(vcx), "{:?}", said(vcx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    assert!(!says_did_not_finish(vcx), "{:?}", said(vcx));
}

#[test]
fn a_change_that_the_library_said_is_not_said_again_when_the_library_shows_again() {
    let ways: [(&str, Step); 3] = [
        ("another screen", |view, vcx| {
            update(view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
            update(view, vcx, |v, _, cx| v.go(Screen::Library, cx));
        }),
        ("the year in review", |view, vcx| {
            update(view, vcx, |v, _, cx| v.open_story(2025, cx));
            assert!(view.read_with(vcx, |v, _| v.state.stats.story.is_some()));
            update(view, vcx, |v, _, cx| v.close_story(cx));
        }),
        ("a search without a match", |view, vcx| {
            let books = update(view, vcx, |v, _, cx| {
                let library = &mut v.state.library;
                library.query.filter.text = Some("Meditations".into());
                library.rows_version += 1;
                cx.notify();
                std::mem::take(&mut library.rows)
            });
            update(view, vcx, |v, _, cx| {
                let library = &mut v.state.library;
                library.query.filter.text = None;
                library.rows = books;
                library.rows_version += 1;
                cx.notify();
            });
            let buttons = names_of(&tree(vcx), Role::Button);
            assert!(buttons.iter().any(|n| n.contains("Middlemarch")));
        }),
    ];
    for (way, leave) in ways {
        let mut cx = TestAppContext::single();
        let mut fake = two_books();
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
        let (view, vcx) = open_with(&mut cx, fake);
        update(&view, vcx, |v, _, cx| {
            v.open_book_menu_over_library(BookId(1), cx)
        });
        choose_did_not_finish(vcx);
        assert!(says_did_not_finish(vcx), "{way}: {:?}", said(vcx));
        leave(&view, vcx);
        assert!(!says_did_not_finish(vcx), "{way}: {:?}", said(vcx));
    }
}

#[test]
fn set_says_the_stored_progress() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, victorian_library());
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(ryn_view::state::BookTab::Details, window, cx)
    });
    assert!(tab_to_named(vcx, "Set", 60), "Tab reaches Set");
    press(vcx, "enter");
    assert!(
        said(vcx).iter().any(|s| s == "Progress: 22 %"),
        "{:?}",
        said(vcx)
    );
}

#[test]
fn the_shelf_menu_opens_on_its_shelves_and_a_change_is_said() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, victorian_library());
    assert!(tab_to(vcx, "Add to shelf", 40), "Tab reaches Add to shelf");
    press(vcx, "enter");
    assert_eq!(
        focused(vcx),
        Some((Role::MenuItemCheckBox, "Victorian".to_owned()))
    );
    press(vcx, "enter");
    assert!(
        said(vcx).iter().any(|s| s == "Removed from Victorian"),
        "{:?}",
        said(vcx)
    );
}

#[test]
fn the_saved_review_is_said_after_a_save_only() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, victorian_library());
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(ryn_view::state::BookTab::Review, window, cx)
    });
    assert!(
        !said(vcx).iter().any(|s| s == "Saved as you type"),
        "the tab alone says the save: {:?}",
        said(vcx)
    );
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    vcx.simulate_input("A calm book.");
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.save_review(cx));
    assert!(
        said(vcx).iter().any(|s| s == "Saved as you type"),
        "{:?}",
        said(vcx)
    );
}

#[test]
fn the_stars_of_the_rating_are_in_its_slider() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, victorian_library());
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(ryn_view::state::BookTab::Review, window, cx)
    });
    let nodes = tree(vcx);
    let stars: Vec<_> = with_role(&nodes, Role::Button)
        .into_iter()
        .filter(|(_, n)| n.contains('★'))
        .map(|(_, n)| n)
        .collect();
    assert!(stars.is_empty(), "a star is a button of its own: {stars:?}");
    assert!(
        with_role(&nodes, Role::Slider)
            .iter()
            .any(|(n, _)| n.label() == Some("Your rating"))
    );
}

#[test]
fn a_new_shelf_closes_its_menu_and_gives_the_focus_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, victorian_library());
    assert!(tab_to(vcx, "Add to shelf", 40), "Tab reaches Add to shelf");
    press(vcx, "enter");
    press(vcx, "tab");
    let field = focused(vcx);
    assert!(
        field.as_ref().is_some_and(|(r, _)| *r == Role::TextInput),
        "Tab reaches the field of a new shelf: {field:?}"
    );
    vcx.simulate_input("Comics");
    press(vcx, "enter");
    assert!(
        said(vcx).iter().any(|s| s == "Added to Comics"),
        "{:?}",
        said(vcx)
    );
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), None);
    let back = focused(vcx);
    assert!(
        back.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Add to shelf")),
        "{back:?}"
    );
}

#[test]
fn a_press_of_the_screen_reader_on_a_control_out_of_sight_presses_it() {
    let mut cx = TestAppContext::single();
    let text = "An overview of all the features of the reader and how to use them. ".repeat(12);
    let detail = BookDetail {
        description: Some(text),
        ..long_detail(row(1, "Middlemarch", &["George Eliot"]))
    };
    let (view, vcx) = open(
        &mut cx,
        Fake::new(vec![detail]),
        Appearance::default(),
        974.,
        680.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.select_book(BookId(1), cx);
        v.state.notices.message = Some("Applied 2 changes from Kindle.".to_owned());
    });
    let nodes = tree(vcx);
    let add = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Button && name(&nodes, n).starts_with("Add to shelf"))
        .map(|(id, _)| *id)
        .expect("the button Add to shelf");
    let (_, top) = placed(&nodes, add).expect("the place of Add to shelf");
    assert!(
        top > 680.,
        "Add to shelf is under the window: its top is at {top}"
    );
    a11y_press(vcx, add);
    assert_eq!(
        view.read_with(vcx, |v, _| v.desk.menu),
        Some(Menu::Shelves),
        "the press opens the menu of the shelves"
    );
    assert!(on_a_field(vcx), "{:?}", focused(vcx));
    let nodes = tree(vcx);
    let (left, top) = placed(&nodes, add).expect("the place of Add to shelf");
    let size = nodes[&add]
        .bounds()
        .expect("the box of Add to shelf")
        .size();
    let middle = gpui::point(
        gpui::px((left + size.width / 2.) as f32),
        gpui::px((top + size.height / 2.) as f32),
    );
    let toast = vcx.debug_bounds("toast").expect("the toast");
    assert!(
        toast.contains(&middle),
        "the toast {toast:?} is over the middle {middle:?} of Add to shelf"
    );
}

#[test]
fn a_press_of_the_screen_reader_on_a_control_out_of_sight_behind_a_sheet_does_nothing() {
    let mut cx = TestAppContext::single();
    let text = "An overview of all the features of the reader and how to use them. ".repeat(12);
    let detail = BookDetail {
        description: Some(text),
        ..long_detail(row(1, "Middlemarch", &["George Eliot"]))
    };
    let (view, vcx) = open(
        &mut cx,
        Fake::new(vec![detail]),
        Appearance::default(),
        974.,
        680.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    assert!(
        view.read_with(vcx, |v, _| v.edit_open()),
        "the sheet is open"
    );
    let nodes = tree(vcx);
    let add = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Button && name(&nodes, n).starts_with("Add to shelf"))
        .map(|(id, _)| *id)
        .expect("the button Add to shelf behind the sheet");
    let before = placed(&nodes, add).expect("the place of Add to shelf");
    assert!(
        before.1 > 680.,
        "Add to shelf is under the window: {before:?}"
    );
    a11y_press(vcx, add);
    let nodes = tree(vcx);
    assert_eq!(
        placed(&nodes, add),
        Some(before),
        "the page behind the sheet does not scroll"
    );
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open(), "the sheet stays open");
        assert_eq!(v.desk.menu, None, "the menu of the shelves does not open");
    });
}

#[test]
fn clear_rating_is_a_tab_stop_only_with_a_rating() {
    for (rating, after_the_stars) in [
        (Some(16), (Role::Button, "Clear rating")),
        (
            None,
            (Role::MultilineTextInput, "What did you think of the book?"),
        ),
    ] {
        let mut cx = TestAppContext::single();
        let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
        book.row.rating = rating;
        let (_view, vcx) = open_page_on(&mut cx, Fake::new(vec![book]), BookTab::Review);
        assert!(
            tab_until(vcx, 20, |role, _| role == Role::Slider),
            "Tab reaches the stars"
        );
        press(vcx, "tab");
        let (role, name) = focused(vcx).expect("the next stop");
        assert_eq!((role, name.as_str()), after_the_stars, "rating {rating:?}");
        press(vcx, "shift-tab");
        assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Slider));
    }
}

#[test]
fn the_shelves_of_a_page_are_a_group_with_a_name() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, victorian_library());
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Group)
            .iter()
            .any(|(n, _)| n.label() == Some("The shelves of this book")),
        "{:?}",
        with_role(&nodes, Role::Group)
    );
}

#[test]
fn tab_reaches_the_genres_and_the_tags_of_the_details_tab() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page_on(
        &mut cx,
        Fake::new(vec![middlemarch_with_genres()]),
        BookTab::Details,
    );
    assert!(key_to(vcx, "tab", "Genres:", 80), "Tab reaches the genres");
    let node = focused_node(vcx).expect("the focus");
    assert_eq!(node.role(), Role::ListItem);
    assert_eq!(node.label(), Some("Genres: Classics, Ciencia ficción"));
    assert!(node.size_of_set().is_some_and(|n| n >= 8), "{node:?}");
    press(vcx, "tab");
    assert_eq!(
        focused(vcx),
        Some((Role::ListItem, "Tags: book club".to_owned()))
    );
    assert!(key_to(vcx, "shift-tab", "Publisher:", 20));
    let nodes = tree(vcx);
    let list = nodes
        .values()
        .find(|n| n.role() == Role::List && n.label() == Some("About this edition"));
    assert!(list.is_some(), "the rows are a list");
}

#[test]
fn change_says_that_it_changes_the_section_and_the_section_now() {
    let mut cx = TestAppContext::single();
    let mut book = middlemarch_with_genres();
    book.section = BookSection {
        automatic: Genre::LiteraryFiction,
        chosen: None,
    };
    let (_view, vcx) = open_page_on(&mut cx, Fake::new(vec![book]), BookTab::Details);
    assert!(
        key_to(vcx, "tab", "Change the section in the 3D library…", 80),
        "Tab reaches Change…"
    );
    let node = focused_node(vcx).expect("the focus");
    assert_eq!(node.role(), Role::Button);
    assert_eq!(
        node.description(),
        Some("In the 3D library: Fiction › Literary fiction, automatic")
    );
}

#[test]
fn escape_on_the_section_menu_of_change_closes_the_sheet_and_goes_back_to_change() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page_on(
        &mut cx,
        Fake::new(vec![middlemarch_with_genres()]),
        BookTab::Details,
    );
    assert!(key_to(vcx, "tab", "Change the section", 80));
    press(vcx, "enter");
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open());
        assert_eq!(v.desk.menu, Some(Menu::Section));
    });
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        assert!(!v.edit_open(), "the sheet closes with the menu");
        assert_eq!(v.desk.menu, None);
    });
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Change the section")),
        "{now:?}"
    );
}

#[test]
fn escape_on_the_section_menu_of_the_sheet_closes_only_the_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page_on(
        &mut cx,
        Fake::new(vec![middlemarch_with_genres()]),
        BookTab::Details,
    );
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    update(&view, vcx, |v, _, cx| v.show_section_menu(cx));
    view.read_with(vcx, |v, _| assert_eq!(v.desk.menu, Some(Menu::Section)));
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open(), "the sheet stays");
        assert_eq!(v.desk.menu, None);
    });
}

#[test]
fn home_and_end_show_the_first_and_the_last_tab_of_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page_on(
        &mut cx,
        Fake::new(vec![middlemarch_with_genres()]),
        BookTab::Overview,
    );
    assert!(key_to(vcx, "tab", "Overview", 40), "Tab reaches the tabs");
    press(vcx, "end");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.shown_book_tab()),
        BookTab::Accessibility
    );
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::Tab && n.starts_with("Accessibility")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "home");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.shown_book_tab()),
        BookTab::Overview
    );
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::Tab && n.starts_with("Overview")),
        "{:?}",
        focused(vcx)
    );
}

#[test]
fn tab_reaches_the_statements_of_the_accessibility_tab() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page_on(
        &mut cx,
        Fake::new(vec![middlemarch_with_genres()]),
        BookTab::Overview,
    );
    assert!(key_to(vcx, "tab", "Overview", 40), "Tab reaches the tabs");
    press(vcx, "left");
    assert!(focused(vcx).is_some_and(|(r, n)| r == Role::Tab && n.starts_with("Accessibility")));
    press(vcx, "tab");
    let node = focused_node(vcx).expect("the focus");
    assert_eq!(node.role(), Role::ListItem, "{node:?}");
    assert!(node.label().is_some_and(|l| !l.is_empty()), "{node:?}");
    assert_eq!(
        node.description(),
        Some(ryn_text::text!("book-accessibility-lead"))
    );
    press(vcx, "tab");
    let next = focused_node(vcx).expect("the focus");
    assert_eq!(next.role(), Role::ListItem, "{next:?}");
    assert_eq!(
        next.description(),
        None,
        "only the first line says the lead"
    );
}

#[test]
fn the_share_read_of_the_well_opens_the_progress_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, middlemarch_on_shelves());
    assert!(
        key_to(vcx, "tab", "22% read", 20),
        "Tab reaches the share read"
    );
    let node = focused_node(vcx).expect("the focus");
    assert_eq!(node.role(), Role::Button);
    assert_eq!(
        node.description(),
        Some(ryn_text::text!("book-well-progress-description"))
    );
    press(vcx, "enter");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.shown_book_tab()),
        BookTab::Details
    );
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Progress, in percent".to_owned()))
    );
}

/// No `settle` here: the button must have the new status before the reply of the backend.
#[test]
fn the_status_button_has_the_new_status_in_the_frame_of_the_choice() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, middlemarch_on_shelves());
    vcx.update(|window, cx| {
        view.update(cx, |v, cx| v.set_status(Some(ReadingStatus::NextUp), cx));
        window.refresh();
        let _ = window.draw(cx);
    });
    let nodes = tree(vcx);
    let status: Vec<String> = with_role(&nodes, Role::Button)
        .into_iter()
        .map(|(_, n)| n)
        .filter(|n| n.starts_with("Status:"))
        .collect();
    assert_eq!(status, ["Status: Next up"]);
}

#[test]
fn the_words_of_a_blank_cover_are_hidden() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_page(&mut cx, middlemarch_on_shelves());
    let nodes = tree(vcx);
    let titles: Vec<&Node> = nodes
        .values()
        .filter(|n| n.role() != Role::Window)
        .filter(|n| {
            n.label().or(n.value()).map(str::trim) == Some("Middlemarch") && n.children().is_empty()
        })
        .collect();
    assert_eq!(titles.len(), 1, "{titles:?}");
}

#[test]
fn the_controls_of_the_page_say_the_title_without_its_subtitle() {
    let mut cx = TestAppContext::single();
    let title = "The Odyssey / Rendered into English prose for the use of those who cannot read the original";
    let books = Fake::new(vec![detail(row(1, title, &["Homer"]))]);
    let (view, vcx) = open_page(&mut cx, books);
    let nodes = tree(vcx);
    let long: Vec<String> = with_role(&nodes, Role::Button)
        .into_iter()
        .map(|(_, n)| n)
        .filter(|n| n.contains("Rendered into English prose"))
        .collect();
    assert!(long.is_empty(), "{long:?}");
    assert!(
        with_role(&nodes, Role::Button)
            .iter()
            .any(|(_, n)| n.ends_with(" The Odyssey")),
        "the action names the short title"
    );
    assert!(
        said(vcx)
            .iter()
            .any(|s| s.starts_with(&format!("The page of {title}"))),
        "{:?}",
        said(vcx)
    );
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    let nodes = tree(vcx);
    let menus: Vec<Option<&str>> = nodes
        .values()
        .filter(|n| n.role() == Role::Menu)
        .map(Node::label)
        .collect();
    assert_eq!(menus, [Some("More actions for The Odyssey")]);
}

#[test]
fn edit_details_says_that_it_holds_the_voice_of_the_book() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch_page(&mut cx);
    let nodes = tree(vcx);
    let edit = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some("Edit details"))
        .expect("the button Edit details");
    assert_eq!(
        edit.description(),
        Some(ryn_text::text!("book-edit-details-spoken-tip"))
    );
    assert!(
        edit.description().is_some_and(|d| d.contains("voice")),
        "{:?}",
        edit.description()
    );
}

#[test]
fn f1_on_the_page_of_a_book_says_the_keys_of_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, eliot_books());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    update(&view, vcx, |v, window, cx| {
        window.focus(&v.focus_handle(cx))
    });
    let said = f1_words(vcx);
    assert!(said.contains("Overview holds the shelves"), "{said:?}");
    assert!(!said.contains("opens the page of a book"), "{said:?}");
}

fn progress_shown(vcx: &mut VisualTestContext) -> Option<String> {
    node_named(
        vcx,
        Role::TextInput,
        ryn_text::text!("book-progress-spoken"),
    )
    .and_then(|n| n.value().map(str::to_owned))
}

#[test]
fn a_progress_that_is_not_set_stays_while_the_book_loads_again() {
    let mut cx = TestAppContext::single();
    let fake = middlemarch_on_shelves();
    let details = fake.details.clone();
    let set = fake.progress_set.clone();
    let (view, vcx) = open_page(&mut cx, fake);
    assert!(key_to(vcx, "tab", "22% read", 20));
    press(vcx, "enter");
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    assert_eq!(progress_shown(vcx).as_deref(), Some("22"));

    press(vcx, &shortcut("cmd-a"));
    vcx.simulate_input("4");
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    vcx.simulate_input("5");
    press(vcx, "enter");
    assert_eq!(*set.lock().unwrap(), [(BookId(1), 45.)]);

    details.lock().unwrap()[0].row.percent_read = Some(45.);
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    press(vcx, &shortcut("cmd-a"));
    vcx.simulate_input("60");
    update(&view, vcx, |v, _, cx| v.set_rating(Some(8), cx));
    assert_eq!(progress_shown(vcx).as_deref(), Some("60"));
    press(vcx, "enter");
    assert_eq!(set.lock().unwrap().last(), Some(&(BookId(1), 60.)));

    details.lock().unwrap()[0].row.percent_read = Some(70.);
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    assert_eq!(
        progress_shown(vcx).as_deref(),
        Some("70"),
        "a field that nobody edits"
    );

    press(vcx, &shortcut("cmd-a"));
    vcx.simulate_input("9");
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Details, window, cx)
    });
    assert_eq!(
        progress_shown(vcx).as_deref(),
        Some("70"),
        "a new visit of the page"
    );
}

#[test]
fn a_guest_sees_the_values_that_the_host_shows_and_changes_none() {
    let shown = |sees: GuestSees| {
        let mut cx = TestAppContext::single();
        let mut read = row(1, "Middlemarch", &["George Eliot"]);
        read.status = Some(ReadingStatus::CurrentlyReading);
        read.percent_read = Some(22.);
        read.rating = Some(16);
        let mut fake = Fake::new(vec![detail(read)]);
        fake.connection = Connection {
            level: Some(Level::Guest),
            guest_sees: sees,
            ..another_mac()
        };
        let (_view, vcx) = book_screen(&mut cx, fake, BookTab::Overview, 1280., 800.);
        vcx.update(|window, _| window.set_a11y_forced(true));
        settle(vcx);
        let well = vcx.debug_bounds("book-well").is_some();
        let nodes = tree(vcx);
        let buttons = with_role(&nodes, Role::Button);
        assert!(
            !buttons.iter().any(|(_, name)| name.contains("22%")),
            "{buttons:?}"
        );
        let said: Vec<&str> = ["Reading status", "22% read", "4 of 5 stars"]
            .into_iter()
            .filter(|text| nodes.values().any(|n| name(&nodes, n) == *text))
            .collect();
        (well, said)
    };
    let none = GuestSees::default();
    assert_eq!(shown(none), (false, vec![]));
    let rating = GuestSees {
        rating: true,
        ..none
    };
    assert_eq!(shown(rating), (true, vec!["4 of 5 stars"]));
    let all = vec!["Reading status", "22% read", "4 of 5 stars"];
    assert_eq!(shown(GuestSees::ALL), (true, all));
}
