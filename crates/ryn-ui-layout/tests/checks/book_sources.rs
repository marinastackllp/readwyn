use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::ui::SKELETON_DELAY;
use ryn_view::state::Screen;

fn sample() -> Fake {
    with_source(two_books(), source_entries())
}

fn page(cx: &mut TestAppContext) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    open_source(cx, sample(), LargerText::Off, 1280., 800.)
}

fn focus_name(vcx: &mut VisualTestContext) -> String {
    focused(vcx).map(|(_, name)| name).unwrap_or_default()
}

#[test]
fn the_page_opens_on_the_first_book_and_says_its_two_lines_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = page(&mut cx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::BookSources
    );
    assert_eq!(
        focused_described(vcx),
        Some((
            Role::Button,
            "The Harbour at Wexley, by Edith Marlowe".to_owned(),
            Some("position 1 of 12, Return opens its page".to_owned())
        ))
    );
    let words = "Classic books in editions made by Readwyn. The books are free. \
                 12 books · 21.6 MB · 1 in Home library";
    let said = live_statuses(vcx);
    assert_eq!(
        said.iter().filter(|s| *s == words).count(),
        1,
        "the page says itself: {said:?}"
    );
}

#[test]
fn the_controls_of_the_page_come_in_the_order_of_the_board() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = page(&mut cx);
    let mut stops = Vec::new();
    for _ in 0..3 {
        press(vcx, "shift-tab");
        stops.push(focus_name(vcx));
    }
    assert_eq!(
        stops,
        ["Download all…", "Genre: All", "Back to the library"]
    );
}

#[test]
fn the_welcome_page_names_the_source_after_the_books_of_the_user() {
    let mut cx = TestAppContext::single();
    let fake = with_source(Fake::new(vec![]), source_entries());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    let nodes = tree(vcx);
    let way = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label() == Some("Browse Readwyn Classics"));
    let line = way.and_then(|n| n.description());
    assert_eq!(
        line,
        Some("Classic books in editions made by Readwyn. The books are free.")
    );
    assert!(bounds(vcx, "welcome-source").top() > bounds(vcx, "welcome-remote").bottom());
    click_on(vcx, "welcome-source");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::BookSources
    );
}

#[test]
fn a_server_without_a_source_shows_no_entry() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    click_on(vcx, "add-books-more");
    bounds(vcx, "add-import-goodreads");
    assert!(vcx.debug_bounds("add-browse-source").is_none());
}

#[test]
fn the_entry_of_each_place_opens_the_page_with_the_pointer_and_with_the_keys() {
    const ENTRY: &str = "Browse Readwyn Classics";
    const FIRST: &str = "The Harbour at Wexley, by Edith Marlowe";
    let empty = with_source(Fake::new(vec![]), source_entries());
    type Way = (&'static str, Fake, fn(&mut VisualTestContext));
    let ways: [Way; 3] = [
        ("a click in the menu of Add books", sample(), |vcx| {
            click_on(vcx, "add-books-more");
            let entry = bounds(vcx, "add-browse-source");
            let last = bounds(vcx, "add-import-goodreads");
            assert!(entry.top() > last.bottom(), "{entry:?} under {last:?}");
            click_on(vcx, "add-browse-source");
        }),
        ("the keys in the menu of Add books", sample(), |vcx| {
            let more = ryn_text::text!("library-add-books-more");
            assert!(press_to(vcx, "tab", 40, Role::Button, more));
            press(vcx, "enter");
            assert!(press_to(vcx, "down", 40, Role::MenuItem, ENTRY));
            press(vcx, "enter");
        }),
        ("the keys on the welcome page", empty, |vcx| {
            assert!(press_to(vcx, "tab", 40, Role::Button, ENTRY));
            press(vcx, "enter");
        }),
    ];
    for (way, fake, open_page) in ways {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
        vcx.update(|window, _| window.set_a11y_forced(true));
        open_page(vcx);
        let screen = view.read_with(vcx, |v, _| v.state.screen);
        assert_eq!(screen, Screen::BookSources, "{way}");
        assert_eq!(focus_name(vcx), FIRST, "{way}");
    }
}

#[test]
fn the_entry_for_a_library_of_another_computer_needs_admin() {
    for (level, shows) in [(Level::Admin, true), (Level::Reading, false)] {
        let mut cx = TestAppContext::single();
        let mut fake = with_source(Fake::new(vec![]), source_entries());
        fake.connection = Connection {
            target: Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            state: LinkState::Connected,
            level: Some(level),
            ..Connection::this_mac("Sid’s iMac")
        };
        let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
        bounds(vcx, "welcome-remote");
        let entry = vcx.debug_bounds("welcome-source");
        assert_eq!(entry.is_some(), shows, "{level:?}");
    }
}

#[test]
fn the_controls_end_over_the_last_column() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = page(&mut cx);
    let last = source_bounds(vcx, "source-tile b6").expect("the last tile of the line");
    let download = bounds(vcx, "source-download");
    assert!(
        (f(download.right()) - f(last.right())).abs() < 1.,
        "{download:?}, {last:?}"
    );
    let count = bounds(vcx, "source-count");
    assert!(
        (f(last.top()) - f(count.bottom()) - 20.).abs() < 1.5,
        "{count:?}, {last:?}"
    );
}

#[test]
fn the_tiles_of_a_line_have_one_height() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = page(&mut cx);
    let one_line = source_bounds(vcx, "source-tile b1").expect("a title of one line");
    let two_lines = source_bounds(vcx, "source-tile b3").expect("a title of two lines");
    assert_eq!(one_line.size.height, two_lines.size.height);
}

#[test]
fn a_tile_says_the_state_of_its_book() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let source = fake.source.clone();
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    source.set_queue(book_queue(BookQueueState::Running));
    look_at_queue(vcx);
    let nodes = tree(vcx);
    let described = |title: &str| {
        let node = starting(&nodes, Role::Button, title).expect("a tile");
        node.description().unwrap_or_default().to_owned()
    };
    assert!(described("The Harbour at Wexley, by").starts_with("waits, position 1 of 12"));
    assert!(described("The Clocks of Lindau, by").starts_with("downloading, position 6 of 12"));
    assert!(described("Barchester Towers, by").starts_with("in Home library, position 4 of 12"));
}

#[test]
fn a_click_opens_the_page_of_a_book_and_back_goes_to_its_tile() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = page(&mut cx);
    const BOOK: &str = "The Clocks of Lindau, by Konrad Weissmann";
    let ways: [fn(&mut VisualTestContext); 2] = [
        |vcx| press(vcx, "escape"),
        |vcx| click_on(vcx, "source-book-back"),
    ];
    for back in ways {
        click_on(vcx, "source-cover b6");
        assert_eq!(
            focused(vcx),
            Some((Role::Button, "Download The Clocks of Lindau, 1.8 MB".into()))
        );
        assert!(live_statuses(vcx).contains(&BOOK.to_owned()));
        back(vcx);
        assert_eq!(focus_name(vcx), BOOK);
    }
}

#[test]
fn back_leaves_the_source_from_the_grid() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = page(&mut cx);
    click_on(vcx, "source-back");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
}

#[test]
fn the_arrow_keys_go_over_the_grid_and_enter_opens_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = page(&mut cx);
    press(vcx, "right");
    assert_eq!(focus_name(vcx), "The Grammar of Rivers, by Isidore Lacombe");
    press(vcx, "end");
    assert_eq!(focus_name(vcx), "Doctor Thorne, by Anthony Trollope");
    press(vcx, "home");
    press(vcx, "enter");
    let open = view.read_with(vcx, |v, _| v.state.book_sources.open.clone());
    assert_eq!(open.map(|entry| entry.id), Some("b1".to_owned()));
}

#[test]
fn the_button_under_the_pointer_starts_the_download_at_once() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let source = fake.source.clone();
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    let tile = bounds(vcx, "source-cover b6");
    vcx.simulate_mouse_move(tile.center(), None, Modifiers::none());
    settle(vcx);
    click_on(vcx, "source-tile-act");
    assert_eq!(source.started(), [["b6"]]);
    assert_eq!(focus_name(vcx), "The Clocks of Lindau, by Konrad Weissmann");
}

#[test]
fn read_opens_the_book_of_the_library() {
    let mut cx = TestAppContext::single();
    let chapter = chapter("A short text.", 3, vec![]);
    let book = reader_book("Barchester Towers", &chapter, 1);
    let mut fake = sample();
    fake.reader = Some((book, chapter));
    let (view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    click_on(vcx, "source-cover b4");
    assert_eq!(focus_name(vcx), "Read Barchester Towers");
    press(vcx, "enter");
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()));
    update_reader(&view, vcx, |r, _, cx| r.close(cx));
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::BookSources
    );
    assert_eq!(focus_name(vcx), "Read Barchester Towers");
}

#[test]
fn the_selection_works_with_the_pointer_and_with_the_keys() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let source = fake.source.clone();
    let (view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    let at = |vcx: &mut VisualTestContext, name| bounds(vcx, name).center();
    let first = at(vcx, "source-cover b2");
    vcx.simulate_click(first, Modifiers::secondary_key());
    settle(vcx);
    let last = at(vcx, "source-cover b5");
    vcx.simulate_click(last, Modifiers::shift());
    settle(vcx);
    let count = |view: &gpui::Entity<ryn_ui::LibraryWindow>, vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| v.state.book_sources.selection.len())
    };
    assert_eq!(count(&view, vcx), 4);
    let shown = buttons(vcx);
    assert!(
        shown.contains(&"Download 3 books · 5.4 MB".to_owned()),
        "{shown:?}"
    );
    press(vcx, "escape");
    assert_eq!(count(&view, vcx), 0);
    assert!(focus_name(vcx).starts_with("The Miller"));
    press(vcx, "secondary-a");
    press_button(vcx, "Clear");
    assert_eq!(count(&view, vcx), 0);
    press(vcx, "secondary-a");
    assert_eq!(count(&view, vcx), 12);
    click_on(vcx, "source-bar-download");
    assert_eq!(source.started().concat().len(), 11);
    assert_eq!(count(&view, vcx), 0);
    assert!(focus_name(vcx).starts_with("The Harbour at Wexley"));
}

#[test]
fn the_circle_of_a_tile_selects_its_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = page(&mut cx);
    let tile = bounds(vcx, "source-cover b2");
    vcx.simulate_mouse_move(tile.center(), None, Modifiers::none());
    settle(vcx);
    let nodes = tree(vcx);
    let act = starting(&nodes, Role::Button, "Download The Grammar of Rivers");
    assert!(act.is_some(), "the button names its book");
    click_on(vcx, "source-pick");
    let selected = |v: &ryn_ui::LibraryWindow| v.state.book_sources.selection.len();
    assert_eq!(view.read_with(vcx, |v, _| selected(v)), 1);
    let nodes = tree(vcx);
    let tile = starting(&nodes, Role::Button, "The Grammar of Rivers, by").expect("the tile");
    assert_eq!(tile.is_selected(), Some(true));
}

#[test]
fn the_menu_of_the_genres_filters_and_keeps_the_focus() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = page(&mut cx);
    assert!(press_to(vcx, "shift-tab", 4, Role::Button, "Genre"));
    assert_eq!(button_expanded(vcx, "Genre: All"), Some(false));
    press(vcx, "down");
    assert_eq!(button_expanded(vcx, "Genre: All"), Some(true));
    let nodes = tree(vcx);
    assert!(starting(&nodes, Role::Menu, "Genre").is_some());
    press(vcx, "down");
    let chosen = focus_name(vcx);
    assert!(chosen.starts_with("Adventure"), "{chosen}");
    press(vcx, "enter");
    assert_eq!(focus_name(vcx), "Genre: Adventure");
    assert!(live_statuses(vcx).contains(&"2 of 12 books".to_owned()));
    assert!(source_bounds(vcx, "source-cover b6").is_some());
    press(vcx, "down");
    press(vcx, "escape");
    assert_eq!(focus_name(vcx), "Genre: Adventure");
}

#[test]
fn the_menu_of_the_genres_lines_up_with_its_button() {
    for (text, under) in [(LargerText::Off, false), (LargerText::Percent200, true)] {
        let mut cx = TestAppContext::single();
        let (_view, vcx) = open_source(&mut cx, sample(), text, 1280., 800.);
        assert!(press_to(vcx, "shift-tab", 4, Role::Button, "Genre"));
        press(vcx, "down");
        let button = source_bounds(vcx, "source-genre").expect("the button");
        let menu = source_bounds(vcx, "source-genre-menu").expect("the menu");
        let apart = if under {
            f(menu.left() - button.left())
        } else {
            f(menu.right() - button.right())
        };
        assert!(apart.abs() < 1., "{text:?}: {menu:?} and {button:?}");
    }
}

#[test]
fn the_menu_key_opens_the_menu_of_the_focused_book() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let source = fake.source.clone();
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    press(vcx, "shift-f10");
    let nodes = tree(vcx);
    let menu = starting(&nodes, Role::Menu, "More actions for The Harbour at Wexley");
    assert!(menu.is_some(), "{:?}", names_of(&nodes, Role::Menu));
    assert_eq!(
        names_of(&nodes, Role::MenuItem).len(),
        3,
        "{:?}",
        names_of(&nodes, Role::MenuItem)
    );
    let (download, select) = (
        bounds(vcx, "source-menu-item 1"),
        bounds(vcx, "source-menu-item 2"),
    );
    assert!(
        select.top() > download.bottom() + gpui::px(5.),
        "a rule stands between them"
    );
    press(vcx, "down");
    press(vcx, "enter");
    assert_eq!(source.started(), [["b1"]]);
    assert!(focus_name(vcx).starts_with("The Harbour at Wexley"));
}

#[test]
fn the_page_of_a_book_names_the_library_that_has_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = page(&mut cx);
    update(&view, vcx, |v, _, cx| v.open_source_entry("b1", cx));
    assert!(vcx.debug_bounds("source-book-in-library").is_none());
    update(&view, vcx, |v, _, cx| v.open_source_entry("b4", cx));
    bounds(vcx, "source-book-in-library");
    let nodes = tree(vcx);
    let words = names_of(&nodes, Role::Label);
    assert!(words.iter().any(|w| w == "In Home library"), "{words:?}");
}

#[test]
fn a_selected_book_has_no_button_over_its_cover() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = page(&mut cx);
    let download = "Download The Grammar of Rivers".to_owned();
    press(vcx, "right");
    assert!(names_of_role(vcx, Role::Button).contains(&download));
    press(vcx, "secondary-a");
    assert!(!names_of_role(vcx, Role::Button).contains(&download));
}

#[test]
fn the_question_of_download_all_starts_the_shown_books() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let source = fake.source.clone();
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    click_on(vcx, "source-download");
    click_on(vcx, "source-ask-cancel");
    assert_eq!(focus_name(vcx), "Download all…");
    press(vcx, "enter");
    assert_eq!(focus_name(vcx), "Download 11 books");
    press(vcx, "escape");
    assert_eq!(focus_name(vcx), "Download all…");
    assert!(source.started().is_empty());
    press(vcx, "enter");
    press(vcx, "enter");
    assert_eq!(source.started().concat().len(), 11);
    assert_eq!(focus_name(vcx), "Stop the download");
}

#[test]
fn a_source_without_a_book_says_that_the_first_ones_come() {
    let mut cx = TestAppContext::single();
    let fake = with_source(two_books(), Vec::new());
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    assert_eq!(focus_name(vcx), "Back to the library");
    assert!(
        live_statuses(vcx).contains(&"No books yet. The first books will come soon.".to_owned()),
        "{:?}",
        live_statuses(vcx)
    );
}

#[test]
fn a_page_without_a_list_keeps_the_focus_on_try_again() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let source = fake.source.clone();
    let missing = BookListState::Missing(BookListFault::NoConnection);
    source.change(|a| a.list = Some(source_list(missing, Vec::new())));
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    assert_eq!(focus_name(vcx), "Back to the library");
    assert!(press_to(vcx, "tab", 40, Role::Button, "Try again"));
    press(vcx, "enter");
    assert_eq!(focus_name(vcx), "Try again");
    assert_eq!(source.change(|a| a.lists_asked), 2);
    source.change(|a| a.list = Some(source_list(BookListState::Fresh, source_entries())));
    press(vcx, "enter");
    assert!(focus_name(vcx).starts_with("The Harbour at Wexley"));
    assert!(live_statuses(vcx).contains(&"12 books".to_owned()));
}

#[test]
fn a_page_that_waits_shows_the_places_of_the_books() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let source = fake.source.clone();
    source.change(|a| a.list = None);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.open_book_source(cx);
        // The new question makes the running one stale.
        let _ = v.state.book_sources.list_request();
    });
    assert!(vcx.debug_bounds("source-skeleton").is_none());
    vcx.executor().advance_clock(SKELETON_DELAY);
    settle(vcx);
    assert!(vcx.debug_bounds("source-skeleton").is_some());
    assert!(live_statuses(vcx).contains(&"Loading…".to_owned()));
    assert_eq!(focus_name(vcx), "Back to the library");
}

#[test]
fn an_older_server_gives_the_page_without_the_books_of_the_library() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    fake.source.change(|a| a.files = None);
    let (view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    assert!(!view.read_with(vcx, |v, _| v.state.notices.is_error));
    assert!(
        live_statuses(vcx)
            .iter()
            .any(|s| s.ends_with("12 books · 21.6 MB")),
        "{:?}",
        live_statuses(vcx)
    );
}

fn many() -> Vec<BookEntry> {
    let genre = |n| if n % 2 == 0 { "Mystery" } else { "Science" };
    (1..=500)
        .map(|n| source_entry(n, &format!("Book {n}"), "Ann Lee", genre(n)))
        .collect()
}

#[test]
fn a_long_list_draws_and_asks_only_what_shows() {
    let mut cx = TestAppContext::single();
    let fake = with_source(two_books(), many());
    let source = fake.source.clone();
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    let drawn = |vcx: &mut VisualTestContext| {
        let nodes = tree(vcx);
        let tiles = nodes.values().filter(|n| n.role() == Role::Button);
        let tiles = tiles.filter(|n| n.label().is_some_and(|l| l.contains(", by Ann Lee")));
        tiles.count()
    };
    assert!(drawn(vcx) <= 36, "{} tiles", drawn(vcx));
    let asked = source.change(|a| a.covers_asked.len());
    assert!((6..=36).contains(&asked), "{asked} covers");
    for _ in 0..5 {
        settle(vcx);
    }
    assert_eq!(source.change(|a| a.covers_asked.len()), asked);
    press(vcx, "end");
    assert_eq!(focus_name(vcx), "Book 500, by Ann Lee");
    let last = source_bounds(vcx, "source-tile b500").expect("the last tile");
    assert!(f(last.bottom()) <= 800. - 8., "{last:?}");
    let asked = source.change(|a| a.covers_asked.len());
    assert!(asked <= 100, "{asked} covers");
    press(vcx, "shift-tab");
    assert_eq!(focus_name(vcx), "Download all…");
    press(vcx, "home");
    assert!(source_bounds(vcx, "source-head").is_some());
}

/// 12 px: `TILE_ROOM` of the page.
#[test]
fn a_line_that_the_keys_bring_to_the_top_shows_the_ring_of_its_tile() {
    let mut cx = TestAppContext::single();
    let fake = with_source(two_books(), many());
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    let top = f(source_bounds(vcx, "source-header")
        .expect("the header")
        .bottom());
    press(vcx, "end");
    for _ in 0..6 {
        press(vcx, "up");
        let name = focus_name(vcx);
        let number = name.trim_start_matches("Book ").split(',').next().unwrap();
        let tile = source_bounds(vcx, &format!("source-tile b{number}")).expect("the tile");
        assert!(
            f(tile.top()) >= top + 12.,
            "{name}: {tile:?} under the header at {top}"
        );
    }
}

#[test]
fn a_long_description_opens_and_closes() {
    let mut cx = TestAppContext::single();
    let mut entries = source_entries();
    entries[5].description = "The mate keeps two logs. ".repeat(60);
    let fake = with_source(two_books(), entries);
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    click_on(vcx, "source-cover b6");
    let short = f(bounds(vcx, "book-description").size.height);
    assert!((short - 6. * 28.).abs() < 1., "{short}");
    click_on(vcx, "source-book-more");
    assert!(f(bounds(vcx, "book-description").size.height) > short + 28.);
    assert!(buttons(vcx).contains(&"Less".to_owned()));
}

#[test]
fn a_genre_on_the_page_of_a_book_shows_its_books() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = page(&mut cx);
    click_on(vcx, "source-cover b6");
    click_on(vcx, "source-book-genre 0");
    assert_eq!(focus_name(vcx), "Genre: Adventure");
}

#[test]
fn an_answer_after_the_user_left_the_page_says_nothing() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let missing = BookListState::Missing(BookListFault::NoConnection);
    fake.source
        .change(|a| a.list = Some(source_list(missing, Vec::new())));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.open_book_source(cx);
        v.go(Screen::Stats, cx);
    });
    let said = live_statuses(vcx);
    assert!(
        !said.iter().any(|s| s.contains("load the books")),
        "{said:?}"
    );
}

#[test]
fn a_switch_of_the_library_closes_the_question() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let source = fake.source.clone();
    let (view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    click_on(vcx, "source-download");
    assert_eq!(focus_name(vcx), "Download 11 books");
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("work".into()), cx)
    });
    assert!(!buttons(vcx).contains(&"Download 11 books".to_owned()));
    assert!(source.started().is_empty());
}

#[test]
fn the_focus_stays_in_the_page_if_the_button_of_the_selection_goes_away() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let source = fake.source.clone();
    let (view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_source_book("b1", cx));
    assert!(press_to(vcx, "tab", 40, Role::Button, "Download · 1.8 MB"));
    let mut queue = book_queue(BookQueueState::Running);
    queue.books.truncate(2);
    source.set_queue(queue);
    settle(vcx);
    vcx.executor()
        .advance_clock(std::time::Duration::from_secs(6));
    settle(vcx);
    assert!(vcx.debug_bounds("selection-bar").is_some());
    let focus = focus_name(vcx);
    assert!(focus.starts_with("The Harbour at Wexley"), "{focus:?}");
}

#[test]
fn a_window_that_never_opens_the_page_asks_for_no_list_and_no_cover() {
    let mut cx = TestAppContext::single();
    let fake = sample();
    let source = fake.source.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    look_at_queue(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.can_open_book_source()));
    let asked = source.change(|a| (a.lists_asked, a.covers_asked.len()));
    assert_eq!(asked, (0, 0));
}

#[test]
fn the_line_before_clear_stands_only_between_two_controls_of_a_row() {
    for (larger, width, height, one_row) in [
        (LargerText::Off, 1280., 800., true),
        (LargerText::Percent200, 960., 640., false),
    ] {
        let mut cx = TestAppContext::single();
        let fake = sample();
        let all = (1..=12).map(|n| (source_file(n, 0).sha256, BookId(1)));
        fake.source.change(|a| a.files = Some(all.collect()));
        let (_view, vcx) = open_source(&mut cx, fake, larger, width, height);
        press(vcx, "secondary-a");
        let words = bounds(vcx, "selection-count");
        let clear = bounds(vcx, "selection-clear");
        assert_eq!(clear.top() < words.bottom(), one_row, "{words:?} {clear:?}");
        let line = vcx.debug_bounds("selection-rule");
        if one_row {
            let line = line.expect("the line between the words and Clear");
            assert!(words.right() < line.left() && line.right() < clear.left());
            let off = f(line.center().y) - f(clear.center().y);
            assert!(off.abs() < 1., "{line:?} {clear:?}");
        } else {
            assert_eq!(line, None, "no control stands before Clear in its row");
            assert!((f(clear.left()) - f(words.left())).abs() < 1., "{clear:?}");
        }
    }
}
