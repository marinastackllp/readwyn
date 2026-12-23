//! The library window around its books: the places of the sidebar and their counts, the
//! switcher and the menu of the libraries, F1, and the window on the libraries of another
//! computer.

use std::time::Duration;

use crate::common;

use common::*;
use gpui::accesskit::{Node, Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::state::Screen;

// "Manage libraries…" (LibrarySwitcher.dc.html).
/// The menu of the libraries has "Manage libraries…" after "Import from calibre…", in its
/// place among the items.
#[test]
fn the_libraries_menu_has_manage_libraries() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(ryn_ui::window::Menu::Libraries, cx)
    });
    let manage = find_node(vcx, Role::MenuItem, "Manage libraries…").unwrap_or_else(|| {
        panic!(
            "no Manage libraries… in {:?}",
            names_of_role(vcx, Role::MenuItem)
        )
    });
    // AccessKit counts the place from 0: the menu has the library, "Create library…",
    // "Import from calibre…", "Manage libraries…" (the 4th of 5), and "Use the libraries
    // on another computer…".
    assert_eq!(
        (manage.position_in_set(), manage.size_of_set()),
        (Some(3), Some(5))
    );
    let import = find_node(vcx, Role::MenuItem, "Import from calibre…").expect("Import");
    assert_eq!(import.position_in_set(), Some(2));
    let other = find_node(
        vcx,
        Role::MenuItem,
        "Use the libraries on another computer…",
    )
    .expect("Use");
    assert_eq!(other.position_in_set(), Some(4));
    let windows = vcx.update(|_, cx| cx.windows().len());
    assert!(press_to(
        vcx,
        "down",
        6,
        Role::MenuItem,
        "Manage libraries…"
    ));
    press(vcx, "enter");
    assert_eq!(
        vcx.update(|_, cx| cx.windows().len()),
        windows + 1,
        "Settings opens"
    );
    assert!(
        find_node(vcx, Role::Menu, "Libraries").is_none(),
        "the menu closes"
    );
}

/// "Library 21" said a bare number: the places of the sidebar say what their count counts,
/// and the place that shows is selected.
#[test]
fn the_places_of_the_sidebar_say_what_their_count_counts() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_victorian_library(&mut cx);
    let nodes = tree(vcx);
    let library = with_role(&nodes, Role::Button)
        .into_iter()
        .find(|(_, n)| n == "Library" || n.starts_with("Library,"))
        .expect("the place Library");
    assert_eq!(library.1, "Library, 2 books");
    assert_eq!(library.0.is_selected(), Some(true));
    let settings = with_role(&nodes, Role::Button)
        .into_iter()
        .find(|(_, n)| n.starts_with("Settings"))
        .expect("the place Settings");
    assert_eq!(
        settings.1, "Settings",
        "the key is a shortcut, not a word of the name"
    );
    assert!(settings.0.keyboard_shortcut().is_some());
}

/// The switcher said only "My library 21 books push button": it says that it opens the
/// libraries, and the menu says which library is open.
#[test]
fn the_switcher_says_that_it_opens_the_libraries_and_its_menu_says_the_open_one() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    let nodes = tree(vcx);
    let switcher = nodes
        .values()
        .find(|n| n.description() == Some("Switch to another one, or create a new one"))
        .expect("the switcher describes what it does");
    assert_eq!(switcher.label(), Some("Home library, 2 books"));
    assert_eq!(switcher.is_expanded(), Some(false));
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Libraries, cx));
    let nodes = tree(vcx);
    let open = with_role(&nodes, Role::MenuItemRadio)
        .into_iter()
        .find(|(_, n)| n.contains("Home library"))
        .expect("the library is a choice of the menu");
    assert_eq!(open.0.toggled(), Some(Toggled::True));
}

/// The menu of the libraries said only "menu": it has the name of its heading, and Escape
/// gives the focus back to the switcher.
#[test]
fn the_menu_of_the_libraries_has_a_name_and_gives_the_focus_back() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_victorian_library(&mut cx);
    assert!(tab_to(vcx, "Home library", 60), "Tab reaches the switcher");
    press(vcx, "enter");
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Menu).iter().any(|(n, _)| n
            .label()
            .is_some_and(|l| l.starts_with("Libraries on this"))),
        "{:?}",
        with_role(&nodes, Role::Menu)
    );
    press(vcx, "escape");
    let back = focused(vcx);
    assert!(
        back.as_ref()
            .is_some_and(|(_, n)| n.starts_with("Home library")),
        "{back:?}"
    );
}

/// The first library of the menu of the libraries said "2 of 5" in a menu of 4 items:
/// each item says its place among the items.
#[test]
fn the_items_of_the_menu_of_the_libraries_say_their_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Libraries, cx));
    let nodes = tree(vcx);
    let items: Vec<&Node> = nodes
        .values()
        .filter(|n| matches!(n.role(), Role::MenuItem | Role::MenuItemRadio))
        .collect();
    assert!(!items.is_empty());
    let mut places: Vec<usize> = Vec::new();
    for item in &items {
        assert_eq!(item.size_of_set(), Some(items.len()), "{item:?}");
        places.push(item.position_in_set().expect("the place of the item"));
    }
    places.sort_unstable();
    assert_eq!(places, (0..items.len()).collect::<Vec<_>>());
    let home = items
        .iter()
        .find(|n| n.role() == Role::MenuItemRadio)
        .expect("the library");
    assert_eq!(home.position_in_set(), Some(0), "the library comes first");
}

/// The open library of the menu of the libraries says its key, as every other library does.
/// The heading of the menu is its name, not an item: otherwise Orca says "2 of 5" for the
/// first library of a menu of 4.
#[test]
fn the_open_library_says_its_key_and_the_heading_is_no_item() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Libraries, cx));
    let nodes = tree(vcx);
    let (open, _) = with_role(&nodes, Role::MenuItemRadio)
        .into_iter()
        .find(|(n, _)| n.toggled() == Some(Toggled::True))
        .expect("the open library");
    assert!(open.keyboard_shortcut().is_some(), "{open:?}");
    let headings: Vec<&Node> = nodes
        .values()
        .filter(|n| n.role() != Role::Menu)
        .filter(|n| {
            n.label()
                .or(n.value())
                .is_some_and(|l| l.starts_with("Libraries on this"))
        })
        .collect();
    assert!(headings.is_empty(), "the heading is a node: {headings:?}");
}

/// The label and the description of the Notebook of the sidebar, with `highlights` and
/// `words` in the Notebook.
fn notebook_place(highlights: u32, words: u32) -> (String, String) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(
        &mut cx,
        Fake::new(vec![detail(row(1, "Emma", &["Jane Austen"]))]),
    );
    update(&view, vcx, |v, _, cx| {
        v.state.notebook.counts = Some(NotebookCounts {
            highlights,
            words,
            ..NotebookCounts::default()
        });
        cx.notify();
    });
    let nodes = tree(vcx);
    let notebook = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Notebook")))
        .expect("the Notebook of the sidebar");
    (
        notebook.label().unwrap_or_default().to_owned(),
        notebook.description().unwrap_or_default().to_owned(),
    )
}

/// The description of the Notebook of the sidebar names My Words in words that Orca keeps
/// beside the name, for each count. With the count of My Words in the name ("Notebook, 0
/// highlights, 0 words"), Orca left out a description that was too similar to the name:
/// "Similarity between 'Notebook, 0 highlights, 0 words', 'Highlights, notes and My Words':
/// 0.59 (threshold: 0.5)" in its log.
#[test]
fn the_notebook_of_the_sidebar_names_my_words_in_a_line_that_orca_keeps() {
    assert!(
        (similarity(
            "Notebook, 0 highlights, 0 words",
            "Highlights, notes and My Words"
        ) - 0.59)
            .abs()
            < 0.01,
        "the measure gives what Orca logged"
    );
    for (highlights, words) in [(0, 0), (0, 2), (1, 1), (92, 103), (1234, 56)] {
        let (label, line) = notebook_place(highlights, words);
        assert!(label.starts_with("Notebook, "), "{label:?}");
        assert!(label.contains("word"), "{label:?}");
        assert!(line.contains("My Words"), "{label:?}: {line:?}");
        assert!(
            similarity(&label, &line) < 0.5,
            "{label:?} and {line:?}: {}",
            similarity(&label, &line)
        );
    }
}

/// The window on the libraries of the computer "readwyn-robots", with the level Read.
fn open_remote(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut fake = Fake::new(vec![detail(row(1, "The Iliad", &["Homer"]))]);
    fake.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7461".into(),
        },
        state: LinkState::Connected,
        name: "readwyn-robots".into(),
        level: Some(Level::Reading),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
    };
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// Return on "Library" of the sidebar gives the focus to the books, as the other places
/// give it to their screen.
#[test]
fn return_on_library_gives_the_focus_to_the_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_with_kobo(&mut cx, sync_fake_with_highlight());
    update(&view, vcx, |v, _, cx| v.go(Screen::Sync, cx));
    // Shift-Tab goes back over the toolbar of Sync, with the caption buttons of Windows.
    let most = 16 + window_controls_drawn(vcx);
    assert!(
        press_until(vcx, "shift-tab", most, |role, name| role == Role::Button
            && (name == "Library" || name.starts_with("Library, "))),
        "shift-Tab reaches Library"
    );
    press(vcx, "enter");
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    let now = focused(vcx);
    assert!(
        now.as_ref().is_some_and(
            |(_, name)| name.starts_with("Middlemarch") || name.starts_with("Silas Marner")
        ),
        "the focus is on {now:?}"
    );
}

/// The switcher says what Read allows, and that the reader can set a reading status.
#[test]
fn the_switcher_of_another_computer_says_that_read_sets_the_status() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_remote(&mut cx);
    let nodes = tree(vcx);
    let (_, switcher) = nodes
        .iter()
        .find(|(_, n)| {
            n.role() == Role::Button
                && n.label()
                    .is_some_and(|l| l.contains("a library of readwyn-robots"))
        })
        .unwrap_or_else(|| panic!("no switcher in {:?}", names_of(&nodes, Role::Button)));
    let said = switcher.description().unwrap_or_default();
    // The name ends "access: Read": the description says what Read allows.
    assert!(said.contains("Read lets you"), "{said:?}");
    assert!(said.contains("reading status"), "{said:?}");
}

/// The item "Connection to readwyn-robots…" has a description, as the other items have.
#[test]
fn the_connection_item_says_where_it_goes() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_remote(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(ryn_ui::window::Menu::Libraries, cx)
    });
    let nodes = tree(vcx);
    let (_, item) = find_with_id(&nodes, Role::MenuItem, "Connection to readwyn-robots")
        .unwrap_or_else(|| panic!("no item in {:?}", names_of(&nodes, Role::MenuItem)));
    let said = item.description().unwrap_or_default();
    assert!(said.contains("Other devices"), "{said:?}");
}

/// The title of the window of another computer names the computer, not "Readwyn" alone.
#[test]
fn the_window_of_another_computer_names_it() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_remote(&mut cx);
    let nodes = tree(vcx);
    let title = nodes
        .values()
        .find(|n| n.role() == Role::Window)
        .and_then(|n| n.label())
        .unwrap_or_default()
        .to_owned();
    assert!(title.contains("readwyn-robots"), "{title:?}");
}

/// F1 in the library says the keys of the window, Settings among them, and each press says
/// them again.
#[test]
fn f1_in_the_library_says_its_keys() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    assert!(live_status(vcx, "Tab goes").is_none());
    press(vcx, "f1");
    let first = live_status(vcx, "Tab goes").expect("F1 says the keys");
    let nodes = tree(vcx);
    let said = nodes
        .get(&first)
        .and_then(|n| n.label())
        .unwrap_or_default()
        .to_owned();
    assert!(said.contains("opens Settings"), "{said:?}");
    press(vcx, "f1");
    let second = live_status(vcx, "Tab goes").expect("F1 says the keys again");
    assert_ne!(first, second, "a new status, which a screen reader says");
}

fn request() -> PairRequest {
    PairRequest {
        id: "robots".into(),
        name: "readwyn-robots".into(),
        address: "192.168.1.31".into(),
        number: "507424".into(),
        at: Timestamp(0),
    }
}

/// F1 in the library names the Notebook, My Words, and Sync, and how to eject an e-reader.
#[test]
fn f1_in_the_library_names_my_words_and_eject() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, eliot_books());
    let said = f1_words(vcx);
    assert!(said.starts_with("Tab goes from the sidebar"), "{said:?}");
    assert!(said.contains("Notebook"), "{said:?}");
    assert!(said.contains("My Words"), "{said:?}");
    assert!(said.contains("Sync"), "{said:?}");
    assert!(said.contains("Eject"), "{said:?}");
    assert!(said.contains("opens Settings"), "{said:?}");
}

/// The name of the Notebook of the sidebar counts My Words as well as the highlights.
#[test]
fn the_notebook_of_the_sidebar_counts_my_words() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, eliot_books());
    update(&view, vcx, |v, _, cx| {
        v.state.notebook.counts = Some(NotebookCounts {
            highlights: 0,
            words: 2,
            ..NotebookCounts::default()
        });
        cx.notify();
    });
    let nodes = tree(vcx);
    let notebook = find_in(&nodes, Role::Button, "Notebook")
        .unwrap_or_else(|| panic!("no Notebook in {:?}", names_of(&nodes, Role::Button)));
    assert_eq!(name(&nodes, &notebook), "Notebook, 0 highlights, 2 words");
    assert!(
        notebook
            .description()
            .is_some_and(|d| d.contains("My Words")),
        "{:?}",
        notebook.description()
    );
}

/// Sync of the sidebar holds Eject device on its page. With an e-reader connected, its
/// description names the device and Eject device.
#[test]
fn sync_of_the_sidebar_names_the_device_and_eject() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with_kobo(&mut cx);
    let nodes = tree(vcx);
    let sync = nodes
        .values()
        .find(|n| n.role() == Role::Button && name(&nodes, n) == "Sync")
        .unwrap_or_else(|| panic!("no Sync in {:?}", names_of(&nodes, Role::Button)));
    let said = sync.description().unwrap_or_default();
    assert!(said.starts_with("Kobo Clara 2E"), "{said:?}");
    assert!(said.contains("Eject device"), "{said:?}");
}

/// Without an e-reader, Sync has no description.
#[test]
fn sync_of_the_sidebar_without_a_device_has_no_description() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, eliot_books());
    let nodes = tree(vcx);
    if let Some(sync) = nodes
        .values()
        .find(|n| n.role() == Role::Button && name(&nodes, n) == "Sync")
    {
        assert_eq!(sync.description(), None);
    }
}

/// A request to pair is said once by a live status in the library, with its number and
/// where Allow is. Otherwise it shows only in the card of the sidebar.
#[test]
fn a_request_to_pair_is_said_once_in_the_library() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, eliot_books());
    assert!(live_status_words(vcx, "readwyn-robots asks").is_none());
    update(&view, vcx, |v, _, cx| {
        v.state.server.macs.requests = vec![request()];
        cx.notify();
    });
    let (first, said) = live_status_words(vcx, "readwyn-robots asks to connect")
        .unwrap_or_else(|| panic!("no status of the request in {:?}", statuses(vcx)));
    assert!(said.contains("507 424"), "{said:?}");
    assert!(said.contains("Allow"), "{said:?}");
    settle(vcx);
    let again = live_status_words(vcx, "readwyn-robots asks to connect").map(|(id, _)| id);
    assert_eq!(
        again,
        Some(first),
        "the status keeps its node: it is not said again"
    );
    update(&view, vcx, |v, _, cx| {
        v.state.server.macs.requests.clear();
        cx.notify();
    });
    assert!(live_status_words(vcx, "readwyn-robots asks").is_none());
}

/// The level of the switcher of another computer is said once: its name ends "access:
/// Read", and the description says what Read allows.
#[test]
fn the_switcher_of_another_computer_says_its_level_once() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_remote(&mut cx);
    let nodes = tree(vcx);
    let switcher = nodes
        .values()
        .find(|n| {
            n.role() == Role::Button
                && n.label()
                    .is_some_and(|l| l.contains("a library of readwyn-robots"))
        })
        .unwrap_or_else(|| panic!("no switcher in {:?}", names_of(&nodes, Role::Button)));
    let label = switcher.label().unwrap_or_default();
    let said = switcher.description().unwrap_or_default();
    assert!(label.ends_with("access: Read"), "{label:?}");
    assert!(!said.contains("access: Read"), "{said:?}");
    assert!(said.contains("reading status"), "{said:?}");
    assert!(said.contains("keep your place"), "{said:?}");
}

/// The title of another computer comes after the window first shows, and Orca does not say
/// the new name. A live status says the libraries of the other computer.
#[test]
fn the_libraries_of_another_computer_are_said() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_remote(&mut cx);
    let (first, _) = live_status_words(vcx, "Showing the libraries on readwyn-robots")
        .unwrap_or_else(|| panic!("no status in {:?}", statuses(vcx)));
    settle(vcx);
    let again = live_status_words(vcx, "Showing the libraries on readwyn-robots").map(|(id, _)| id);
    assert_eq!(
        again,
        Some(first),
        "the status keeps its node: it is not said again"
    );
}

/// The window of this computer says no such status.
#[test]
fn the_libraries_of_this_computer_say_no_remote_status() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, eliot_books());
    assert!(live_status_words(vcx, "Showing the libraries on").is_none());
}

/// Return on "Sync" of the sidebar gives the focus to the first control of the Sync screen,
/// "Eject device", which says the device. If the focus stays on the item, Orca says nothing
/// of the screen.
#[test]
fn return_on_sync_of_the_sidebar_gives_the_focus_to_the_sync_screen() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, kobo_counts_fake());
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    assert!(
        move_to(vcx, "shift-tab", 80, |role, n| role == Role::Button
            && n == "Sync"),
        "Shift-Tab reaches Sync: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    let screen = view.read_with(vcx, |v, _| v.state.screen);
    assert_eq!(screen, ryn_view::state::Screen::Sync);
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(role, n)| *role == Role::Button && n.starts_with("Eject device")),
        "the focus is on {now:?}"
    );
}

/// Each child of the menu of the libraries is an item, in the place that it says. If the
/// heading is an item, Orca says "2 of 5" for the first library in a menu of 4 items.
#[test]
fn each_child_of_the_menu_of_the_libraries_is_an_item_in_its_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Libraries, cx));
    let nodes = tree(vcx);
    let menu = nodes
        .values()
        .find(|n| n.role() == Role::Menu && n.label().is_some_and(|l| l.starts_with("Libraries")))
        .expect("the menu of the libraries");
    let children: Vec<&Node> = menu
        .children()
        .iter()
        .filter_map(|c| nodes.get(c))
        .collect();
    assert!(children.len() >= 2, "{children:?}");
    for (place, child) in children.iter().enumerate() {
        assert!(
            matches!(child.role(), Role::MenuItem | Role::MenuItemRadio),
            "child {place} is no item: {child:?}"
        );
        assert_eq!(child.position_in_set(), Some(place), "{child:?}");
        assert_eq!(child.size_of_set(), Some(children.len()), "{child:?}");
    }
}

/// The description of the place of the Notebook says that My Words is in the Notebook.
#[test]
fn the_place_of_the_notebook_says_that_my_words_is_in_it() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_two_books(&mut cx);
    let nodes = tree(vcx);
    let place = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Notebook")))
        .expect("the place Notebook");
    assert!(
        place.description().is_some_and(|d| d.contains("My Words")),
        "{place:?}"
    );
}

/// In the menu of the libraries, Orca says the key of each library as a word of its name,
/// "My library 21 books Ctrl+1". The open library draws no key, so its name says its key.
#[test]
fn the_open_library_says_its_key_in_its_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Libraries, cx));
    let nodes = tree(vcx);
    let (_, open) = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::MenuItemRadio && n.toggled() == Some(Toggled::True))
        .expect("the open library");
    let said = name(&nodes, open);
    let key = ryn_ui::keys::label("⌘1");
    assert!(said.ends_with(&key), "{said:?} says no {key}");
}

/// The description of the switcher of another computer says what the level allows: "access:
/// Read" alone sounds like read-only.
#[test]
fn the_switcher_of_another_computer_says_what_its_access_allows() {
    let mut cx = TestAppContext::single();
    let mut books = two_books_counted();
    books.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Connected,
        name: "readwyn-robots".into(),
        level: Some(Level::Reading),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
    };
    let (_view, vcx) = open(&mut cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let switcher = nodes
        .values()
        .find(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.contains("a library of")))
        .expect("the switcher of another computer");
    let said = switcher.description().unwrap_or_default();
    assert!(said.contains("keep your place"), "{said:?}");
}

/// True if the library window is in front after the background server asked for `url`, while
/// another window had the focus.
fn comes_to_the_front_for(url: &str) -> bool {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.server = Some(ServerStatus {
        show: Some(ShowRequest {
            id: 1,
            url: url.into(),
            more: vec![],
            at: Timestamp::now(),
        }),
        ..ServerStatus::default()
    });
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.deactivate_window();
    assert!(!vcx.update(|window, _| window.is_window_active()));
    // The next check of the server reads the request.
    for _ in 0..3 {
        vcx.executor().advance_clock(Duration::from_secs(1));
        vcx.run_until_parked();
    }
    settle(vcx);
    vcx.update(|window, _| window.is_window_active())
}

/// "Open Readwyn" of the tray icon, a second start of the app, and a double click on a book
/// file bring the library window to the front of the other windows. A page of Settings stays
/// in front of the library window.
#[test]
fn open_readwyn_brings_the_library_window_to_the_front() {
    assert!(comes_to_the_front_for("readwyn://"));
    assert!(comes_to_the_front_for("file:///books/Emma.epub"));
    assert!(!comes_to_the_front_for("readwyn://server"));
}

/// Only Admin adds books: with Read, "Add Books…" and "Import from calibre…" of the menu
/// File are off, and the key of "Add Books…" opens no file chooser.
#[test]
fn the_menu_file_adds_books_only_with_admin() {
    use ryn_ui::menus::{AddBooks, ImportCalibre};
    let on = |vcx: &mut VisualTestContext| {
        vcx.update(|w, cx| {
            (
                w.is_action_available(&AddBooks, cx),
                w.is_action_available(&ImportCalibre, cx),
            )
        })
    };
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(
        &mut cx,
        two_books_counted(),
        Appearance::default(),
        1280.,
        800.,
    );
    assert_eq!(on(vcx), (true, true), "Admin");

    let mut cx = TestAppContext::single();
    let (view, vcx) = open_remote(&mut cx);
    assert_eq!(on(vcx), (false, false), "Read");
    // The file chooser of the test platform panics.
    press(vcx, &shortcut("cmd-o"));
    update(&view, vcx, |v, _, cx| v.add_books(cx));
}
