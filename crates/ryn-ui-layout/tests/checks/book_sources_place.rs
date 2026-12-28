use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;

const NAME: &str = "Readwyn Classics";
const FIRST_BOOK: &str = "The Harbour at Wexley, by Edith Marlowe";

fn sample() -> Fake {
    with_source(two_books(), source_entries())
}

fn library_at(
    cx: &mut TestAppContext,
    fake: Fake,
    larger: LargerText,
    (width, height): (f32, f32),
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, source_appearance(larger), width, height);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

fn library(cx: &mut TestAppContext, fake: Fake) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    library_at(cx, fake, LargerText::Off, (1280., 800.))
}

fn on_another_computer(level: Level, state: LinkState) -> Fake {
    let mut fake = sample();
    fake.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state,
        level: Some(level),
        ..Connection::this_mac("Sid’s iMac")
    };
    fake
}

fn screen(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Screen {
    view.read_with(vcx, |v, _| v.state.screen)
}

fn focus_name(vcx: &mut VisualTestContext) -> String {
    focused(vcx).map(|(_, name)| name).unwrap_or_default()
}

fn current_places(vcx: &mut VisualTestContext) -> Vec<String> {
    const PLACES: [&str; 6] = ["Library", "Notebook", "Stats", "Clean up", "Sync", NAME];
    let nodes = tree(vcx);
    with_role(&nodes, Role::Button)
        .into_iter()
        .filter(|(node, _)| node.is_selected() == Some(true))
        .map(|(_, name)| name.split(',').next().unwrap_or_default().to_owned())
        .filter(|name| PLACES.contains(&name.as_str()))
        .collect()
}

#[test]
fn the_source_is_the_last_place_of_the_sidebar_and_a_click_opens_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = library(&mut cx, sample());
    let (sync, row) = (bounds(vcx, "nav-sync"), bounds(vcx, "nav-book-source"));
    assert_eq!(row.size, sync.size);
    assert_eq!(f(row.top()) - f(sync.bottom()), 2.);
    assert!(row.bottom() < bounds(vcx, "no-device-card").top());
    assert!(buttons(vcx).contains(&NAME.to_owned()), "no count");
    assert_eq!(current_places(vcx), ["Library"]);
    click_on(vcx, "nav-book-source");
    settle(vcx);
    assert_eq!(screen(&view, vcx), Screen::BookSources);
    assert_eq!(current_places(vcx), [NAME]);
    assert_eq!(focus_name(vcx), FIRST_BOOK);
}

#[test]
fn a_click_on_the_place_goes_from_the_page_of_a_book_to_the_covers() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = library(&mut cx, sample());
    click_on(vcx, "nav-book-source");
    click_on(vcx, "source-cover b6");
    assert_eq!(current_places(vcx), [NAME]);
    click_on(vcx, "nav-book-source");
    assert_eq!(screen(&view, vcx), Screen::BookSources);
    let open = view.read_with(vcx, |v, _| v.state.book_sources.open.is_some());
    assert!(!open, "the page of the book is closed");
    let book = "The Clocks of Lindau, by Konrad Weissmann";
    assert_eq!(focus_name(vcx), book);
    click_on(vcx, "nav-book-source");
    assert_eq!(focus_name(vcx), book);
    click_on(vcx, "nav-library");
    assert_eq!(screen(&view, vcx), Screen::Library);
    assert_eq!(current_places(vcx), ["Library"]);
}

#[test]
fn the_keys_reach_the_place_after_sync_and_open_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = library(&mut cx, sample());
    assert!(press_to(vcx, "shift-tab", 80, Role::Button, NAME));
    press(vcx, "shift-tab");
    assert_eq!(focus_name(vcx), "Sync");
    press(vcx, "tab");
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(screen(&view, vcx), Screen::BookSources);
    assert_eq!(focus_name(vcx), FIRST_BOOK);
}

#[test]
fn the_action_of_the_go_menu_opens_the_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = library(&mut cx, sample());
    vcx.dispatch_action(ryn_ui::menus::GoBookSource);
    settle(vcx);
    assert_eq!(screen(&view, vcx), Screen::BookSources);
    assert_eq!(focus_name(vcx), FIRST_BOOK);
}

#[test]
fn the_go_menu_leaves_the_question_of_the_page_its_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_source(&mut cx, sample(), LargerText::Off, 1280., 800.);
    click_on(vcx, "source-download");
    assert_eq!(focus_name(vcx), "Download 11 books");
    vcx.dispatch_action(ryn_ui::menus::GoBookSource);
    settle(vcx);
    assert_eq!(focus_name(vcx), "Download 11 books");
    press(vcx, "escape");
    assert!(!buttons(vcx).contains(&"Download 11 books".to_owned()));
    assert_eq!(screen(&view, vcx), Screen::BookSources);
}

#[test]
fn the_go_menu_opens_no_page_behind_a_sheet() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = library(&mut cx, sample());
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    bounds(vcx, "import-sheet");
    let focus = focused(vcx);
    vcx.dispatch_action(ryn_ui::menus::GoBookSource);
    settle(vcx);
    assert_eq!(screen(&view, vcx), Screen::Library);
    assert_eq!(focused(vcx), focus);
}

#[test]
fn the_go_menu_closes_an_open_menu_of_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_source(&mut cx, sample(), LargerText::Off, 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(ryn_ui::window::Menu::SourceGenre, cx)
    });
    vcx.dispatch_action(ryn_ui::menus::GoBookSource);
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), None);
    assert_eq!(focus_name(vcx), FIRST_BOOK);
}

#[test]
fn the_go_menu_has_the_place_for_an_admin_and_not_for_a_guest() {
    for (level, shows) in [(Level::Admin, true), (Level::Guest, false)] {
        let mut cx = TestAppContext::single();
        let fake = on_another_computer(level, LinkState::Connected);
        let (_view, vcx) = library(&mut cx, fake);
        let menus = vcx.update(|_, cx| ryn_ui::menus::shown(cx));
        let has = menus.iter().flat_map(|menu| &menu.items).any(
            |item| matches!(item, gpui::MenuItem::Action { name, .. } if name.as_ref() == NAME),
        );
        assert_eq!(has, shows, "{level:?}");
    }
}

#[test]
fn only_an_admin_sees_the_place() {
    use LinkState::{Connected, Unreachable};
    for (level, state, shows) in [
        (Level::Admin, Connected, true),
        (Level::Admin, Unreachable, true),
        (Level::Reading, Connected, false),
        (Level::Guest, Connected, false),
    ] {
        for width in [1280., 760.] {
            let mut cx = TestAppContext::single();
            let fake = on_another_computer(level, state.clone());
            let (_view, vcx) = library_at(&mut cx, fake, LargerText::Off, (width, 700.));
            assert_eq!(
                buttons(vcx).contains(&NAME.to_owned()),
                shows,
                "{level:?}, {state:?}, {width}"
            );
        }
    }
}

#[test]
fn a_server_without_a_source_has_no_place_for_it() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = library(&mut cx, two_books());
    let shown = buttons(vcx);
    assert!(shown.contains(&"Sync".to_owned()), "{shown:?}");
    assert!(!shown.contains(&NAME.to_owned()), "{shown:?}");
}

#[test]
fn the_rail_has_the_place_with_its_name() {
    for (larger, size) in [
        (LargerText::Off, (760., 640.)),
        (LargerText::Percent200, (1280., 800.)),
    ] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = library_at(&mut cx, sample(), larger, size);
        let (sync, row) = (bounds(vcx, "rail-sync"), bounds(vcx, "rail-book-source"));
        assert!(row.top() > sync.bottom());
        assert!(
            row.bottom() <= bounds(vcx, "rail-settings").top(),
            "{larger:?}: {row:?} shows without a scroll"
        );
        let at = row.center() * vcx.update(|window, _| window.zoom());
        vcx.simulate_mouse_move(at, None, Modifiers::none());
        vcx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        settle(vcx);
        assert!(drawn(vcx, format!("tooltip {NAME}")), "{larger:?}");
        vcx.simulate_click(at, Modifiers::none());
        settle(vcx);
        assert_eq!(screen(&view, vcx), Screen::BookSources);
        assert_eq!(current_places(vcx), [NAME]);
        assert_eq!(focus_name(vcx), FIRST_BOOK);
    }
}

#[test]
fn the_sidebar_over_the_window_closes_when_the_place_opens() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = library_at(&mut cx, sample(), LargerText::Off, (760., 640.));
    click_on(vcx, "rail-sidebar");
    click_on(vcx, "nav-book-source");
    settle(vcx);
    assert_eq!(screen(&view, vcx), Screen::BookSources);
    assert!(!view.read_with(vcx, |v, _| v.desk.sidebar_open));
    assert_eq!(focus_name(vcx), FIRST_BOOK);
}

fn busy_library() -> Fake {
    let mut fake = with_source(kobo_fake(), source_entries());
    fake.devices[0].model = Some("Kobo Libra Colour of the reading room upstairs".into());
    *fake.card.lock().unwrap() = Some(super::stats::season_card(2026, false));
    fake.source
        .set_queue(book_queue(BookQueueState::Stopped(BookQueueStop::DiskFull)));
    fake
}

#[test]
fn a_busy_sidebar_keeps_each_row_whole_and_scrolls_to_the_last_one() {
    for (larger, size) in [
        (LargerText::Off, (1280., 800.)),
        (LargerText::Off, (960., 640.)),
        (LargerText::Off, (800., 640.)),
        (LargerText::Percent125, (1280., 800.)),
        (LargerText::Percent150, (1280., 800.)),
        (LargerText::Percent175, (1280., 800.)),
        (LargerText::Percent200, (1280., 800.)),
    ] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = library_at(&mut cx, busy_library(), larger, size);
        look_at_queue(vcx);
        update(&view, vcx, |v, _, cx| {
            v.load_device_contents(cx);
            v.desk.sidebar_open = true;
            cx.notify();
        });
        settle(vcx);
        let row = bounds(vcx, "nav-book-source");
        assert_eq!(f(row.size.height), 34., "{larger:?} {size:?}");
        let year = bounds(vcx, "nav-year-review");
        let card = bounds(vcx, "status-card");
        assert!(row.bottom() <= year.top(), "{larger:?} {size:?}: {row:?}");
        assert!(year.bottom() <= card.top(), "{larger:?} {size:?}: {year:?}");
        bounds(vcx, "queue-section");
        bounds(vcx, "device-card-head");
        let zoom = vcx.update(|window, _| window.zoom());
        let position = bounds(vcx, "library-switcher").center() * zoom;
        vcx.simulate_event(gpui::ScrollWheelEvent {
            position,
            delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-2000.))),
            modifiers: Modifiers::none(),
            touch_phase: gpui::TouchPhase::Moved,
        });
        settle(vcx);
        let settings = bounds(vcx, "nav-settings");
        let scroll = bounds(vcx, "sidebar-scroll");
        assert!(
            settings.bottom() <= scroll.bottom(),
            "{larger:?} {size:?}: {settings:?} in {scroll:?}"
        );
    }
}
