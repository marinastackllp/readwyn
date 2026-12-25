use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::window::Menu;
use ryn_view::state::FacetKind;

#[test]
fn a_row_of_the_filter_panel_is_a_check_box_with_its_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let nodes = tree(vcx);
    let boxes = with_role(&nodes, Role::CheckBox);
    let author = boxes
        .iter()
        .find(|(_, n)| n == "George Eliot, 1 book")
        .expect("the author of the Filter panel");
    assert_eq!(author.0.toggled(), Some(Toggled::False));
    assert!(
        boxes.iter().all(|(_, n)| !n.is_empty()),
        "a check box without a name: {boxes:?}"
    );
}

#[test]
fn the_filter_panel_is_a_dialog_with_its_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Dialog)
            .iter()
            .any(|(n, _)| n.label() == Some("Filter")),
        "the panel Filter"
    );
}

#[test]
fn the_line_of_the_filters_names_them_and_a_chip_says_that_it_removes_its_filter() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(ryn_view::state::FacetKind::Author, "George Eliot", cx)
    });
    let line = said(vcx)
        .into_iter()
        .find(|s| s.starts_with("Showing"))
        .expect("the line of the filters");
    assert!(
        line.ends_with(": Author: George Eliot"),
        "the line names its filter: {line}"
    );
    let nodes = tree(vcx);
    let (chip, _) = with_role(&nodes, Role::Button)
        .into_iter()
        .find(|(_, n)| n == "Author: George Eliot")
        .expect("the chip of the filter");
    assert_eq!(chip.toggled(), None, "the chip is no toggle");
    assert_eq!(chip.description(), Some("Removes this filter"));
}

#[test]
fn clear_all_of_the_chips_gives_the_focus_to_the_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(ryn_view::state::FacetKind::Author, "George Eliot", cx)
    });
    assert!(tab_to_named(vcx, "Clear all", 60), "Tab reaches Clear all");
    press(vcx, "enter");
    settle(vcx);
    let books = focused(vcx);
    assert!(
        books.as_ref().is_some_and(|(_, n)| n.contains(", by ")),
        "{books:?}"
    );
}

#[test]
fn a_chip_that_goes_gives_the_focus_to_the_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(ryn_view::state::FacetKind::Author, "George Eliot", cx)
    });
    assert!(
        tab_to_named(vcx, "Author: George Eliot", 60),
        "Tab reaches the chip"
    );
    press(vcx, "enter");
    settle(vcx);
    let books = focused(vcx);
    assert!(
        books.as_ref().is_some_and(|(_, n)| n.contains(", by ")),
        "{books:?}"
    );
}

fn panel_node(nodes: &HashMap<NodeId, Node>, role: Role, start: &str) -> (NodeId, Node) {
    nodes
        .iter()
        .find(|(_, n)| n.role() == role && name(nodes, n).starts_with(start))
        .map(|(id, n)| (*id, n.clone()))
        .unwrap_or_else(|| panic!("the {role:?} {start}"))
}

fn group_of(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Option<String> {
    let parents: HashMap<NodeId, NodeId> = nodes
        .iter()
        .flat_map(|(parent, n)| n.children().iter().map(move |child| (*child, *parent)))
        .collect();
    let mut at = id;
    while let Some(parent) = parents.get(&at) {
        if let Some(node) = nodes.get(parent)
            && node.role() == Role::Group
        {
            return node.label().map(str::to_owned);
        }
        at = *parent;
    }
    None
}

#[test]
fn the_filter_button_names_the_shelves() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_two_books(&mut cx);
    let nodes = tree(vcx);
    let (_, filter) = panel_node(&nodes, Role::Button, "Filter");
    let words = filter.description().unwrap_or_default();
    assert!(words.starts_with("Shelves and smart shelves"), "{words:?}");
}

#[test]
fn each_section_of_the_filter_panel_is_a_group_named_by_its_heading() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, shelves_fake());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let nodes = tree(vcx);
    let (alpha, _) = panel_node(&nodes, Role::CheckBox, "Alpha");
    assert_eq!(group_of(&nodes, alpha).as_deref(), Some("Shelf"));
    let english = nodes
        .iter()
        .find(|(_, n)| n.role() != Role::Group && name(&nodes, n).starts_with("English"))
        .map(|(id, _)| *id)
        .expect("the chip of English");
    assert_eq!(group_of(&nodes, english).as_deref(), Some("Language"));
}

#[test]
fn show_all_shelves_gives_the_focus_to_the_first_shelf_that_it_showed() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, shelves_fake());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(
        tab_to(vcx, "Show all 4 shelves", 20),
        "Tab reaches Show all: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(r, n)| *r == Role::CheckBox && n.starts_with("Beta")),
        "{now:?}"
    );
}

#[test]
fn the_line_of_the_filters_is_said_once_for_its_words() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(ryn_view::state::FacetKind::Author, "George Eliot", cx)
    });
    let showing = |heard: &[String]| heard.iter().any(|w| w.starts_with("Showing"));
    assert!(showing(&said(vcx)), "{:?}", said(vcx));
    vcx.executor()
        .advance_clock(ryn_view::library::state::SHOWING_SAID);
    settle(vcx);
    assert!(!showing(&said(vcx)), "{:?}", said(vcx));
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("Middle");
    settle(vcx);
    assert!(!showing(&said(vcx)), "{:?}", said(vcx));
}

#[test]
fn the_chips_of_a_section_of_the_filter_panel_are_one_tab_stop() {
    let mut cx = TestAppContext::single();
    let mut books = two_books_counted();
    books.facets.genres = vec![
        value("science-fiction", 3),
        value("fantasy", 2),
        value("poetry", 1),
    ];
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(
        key_to(vcx, "tab", "Science fiction", 30),
        "Tab reaches the first genre: {:?}",
        focused(vcx)
    );
    let first = focused_description(vcx).unwrap_or_default();
    assert!(first.starts_with("1 of 3"), "{first:?}");
    assert!(first.contains("Left and Right"), "{first:?}");
    press(vcx, "right");
    let next = focused(vcx);
    assert!(
        next.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Fantasy")),
        "{next:?}"
    );
    assert_eq!(focused_description(vcx).as_deref(), Some("2 of 3"));
    press(vcx, "tab");
    let after = focused(vcx);
    assert!(
        after.as_ref().is_some_and(|(_, n)| !n.starts_with("Poetry")
            && !n.starts_with("Fantasy")
            && !n.starts_with("Science fiction")),
        "Tab leaves the genres: {after:?}"
    );
}

#[test]
fn the_find_field_of_the_authors_says_that_the_section_leaves_out_authors() {
    let mut cx = TestAppContext::single();
    let mut books = two_books_counted();
    books.facets.authors = vec![
        value("George Eliot", 5),
        value("Jane Austen", 4),
        value("Anthony Trollope", 3),
        value("Charles Dickens", 2),
        value("Thomas Hardy", 1),
    ];
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let nodes = tree(vcx);
    let find = node_of(&nodes, Role::TextInput, "Find an author");
    let words = find.label().unwrap_or_default();
    assert!(
        words.contains("3 of 5 authors show"),
        "the field says that authors are left out: {words:?}"
    );
}

fn showing(vcx: &mut VisualTestContext) -> Option<String> {
    said(vcx).into_iter().find(|w| w.starts_with("Showing"))
}

const READING: Option<StatusFilter> = Some(StatusFilter::Is(ReadingStatus::CurrentlyReading));

#[test]
fn the_line_of_the_filters_names_the_chosen_status_tab() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two());
    update(&view, vcx, |v, _, cx| v.set_status_tab(READING, cx));
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::Shelf, "favorites", cx)
    });
    let line = showing(vcx).unwrap_or_default();
    assert!(
        line.ends_with(": Reading tab, Shelf: favorites"),
        "{line:?}"
    );
}

#[test]
fn the_live_line_of_the_filters_stays_while_the_rows_wait_for_a_new_tab() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two());
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::Shelf, "favorites", cx)
    });
    let first = showing(vcx).expect("the line is said");
    // Only the state: no new rows yet.
    update(&view, vcx, |v, _, cx| {
        v.state.library.set_status_tab(READING);
        cx.notify();
    });
    assert_eq!(showing(vcx).as_deref(), Some(first.as_str()));
    update(&view, vcx, |v, _, cx| v.set_status_tab(READING, cx));
    assert_eq!(showing(vcx).as_deref(), Some(first.as_str()));
}

#[test]
fn the_check_boxes_of_a_section_of_the_filter_panel_are_one_tab_stop() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(
        key_to(vcx, "tab", "Book club", 10),
        "Tab reaches the first shelf: {:?}",
        focused(vcx)
    );
    let first = focused_description(vcx).unwrap_or_default();
    assert!(
        first.starts_with("1 of 2") && first.contains("Up and Down"),
        "{first:?}"
    );
    press(vcx, "tab");
    let after = focused(vcx);
    assert!(
        after
            .as_ref()
            .is_some_and(|(_, n)| !n.starts_with("favorites")),
        "Tab leaves the shelves: {after:?}"
    );
    press(vcx, "shift-tab");
    assert!(
        focused(vcx).is_some_and(|(_, n)| n.starts_with("Book club")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "down");
    let next = focused(vcx);
    assert!(
        next.as_ref()
            .is_some_and(|(r, n)| *r == Role::CheckBox && n.starts_with("favorites")),
        "{next:?}"
    );
    assert_eq!(focused_description(vcx).as_deref(), Some("2 of 2"));
    assert!(
        key_to(vcx, "tab", "Classic", 10),
        "Tab reaches the first tag: {:?}",
        focused(vcx)
    );
    press(vcx, "tab");
    let after = focused(vcx);
    assert!(
        after.as_ref().is_some_and(|(_, n)| !n.starts_with("Novel")),
        "Tab leaves the tags: {after:?}"
    );
}

#[test]
fn the_first_checked_shelf_says_that_the_checked_shelves_come_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two());
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::Shelf, "favorites", cx)
    });
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let nodes = tree(vcx);
    let favorites = node_of(&nodes, Role::CheckBox, "favorites");
    let words = favorites.description().unwrap_or_default();
    assert!(words.starts_with("Checked shelves come first"), "{words:?}");
    let club = node_of(&nodes, Role::CheckBox, "Book club");
    let words = club.description().unwrap_or_default();
    assert!(!words.contains("come first"), "{words:?}");
}

#[test]
fn a_chip_of_the_filter_panel_says_its_books_and_the_name_of_its_language() {
    let mut cx = TestAppContext::single();
    let mut books = two();
    books.facets.languages = vec![value("eng", 18), value("tam", 2)];
    books.facets.kinds = vec![(BookKind::Comic, 2), (BookKind::Ebook, 19)];
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let nodes = tree(vcx);
    for words in [
        "English, 18 books",
        "Tamil, தமிழ், 2 books",
        "Comics, 2 books",
    ] {
        let chip = node_of(&nodes, Role::Button, words);
        assert_eq!(chip.label(), Some(words));
    }
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::Language, "tam", cx)
    });
    let nodes = tree(vcx);
    let chip = node_of(&nodes, Role::Button, "Language: ");
    assert_eq!(chip.label(), Some("Language: Tamil, தமிழ்"));
}

#[test]
fn f1_in_the_filter_dialog_says_the_keys_of_the_dialog() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, eliot_books());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let said = f1_words(vcx);
    assert!(said.contains("Escape closes the filter"), "{said:?}");
    assert!(said.contains("Space checks"), "{said:?}");
    assert!(!said.contains("from the sidebar to the search"), "{said:?}");
}

#[test]
fn the_filter_panel_opens_on_new_smart_shelf() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, tagged_library());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    settle(vcx);
    let now = focused(vcx);
    assert!(
        now.as_ref().is_some_and(
            |(role, name)| *role == Role::Button && name.starts_with("New smart shelf")
        ),
        "the panel opens on New smart shelf: {now:?}"
    );
}

#[test]
fn the_filter_panel_of_a_guest_opens_on_the_first_shelf() {
    let mut cx = TestAppContext::single();
    let mut books = tagged_library();
    books.connection.target = Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    books.connection.level = Some(Level::Guest);
    books.connection.state = LinkState::Connected;
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    settle(vcx);
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(role, name)| *role == Role::CheckBox && name.starts_with("Victorian")),
        "the panel opens on the shelf: {now:?}"
    );
}

fn shown_to_a_guest(sees: GuestSees) -> (Vec<&'static str>, bool, usize) {
    let mut cx = TestAppContext::single();
    let mut books = tagged_library();
    books.connection.target = Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    books.connection.level = Some(Level::Guest);
    books.connection.guest_sees = sees;
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| {
        v.set_layout(ryn_view::state::Layout::List, cx)
    });
    let columns = [
        "th-status",
        "th-progress",
        "th-rating",
        "th-last",
        "th-added",
    ]
    .into_iter()
    .filter(|column| vcx.debug_bounds(column).is_some())
    .collect();
    let tabs = vcx.debug_bounds("status-tabs").is_some();
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Sort, cx));
    let nodes = tree(vcx);
    let orders = with_role(&nodes, Role::MenuItemRadio).len();
    (columns, tabs, orders)
}

#[test]
fn a_guest_gets_no_column_tab_or_order_of_a_value_that_the_host_hides() {
    // Two items choose the direction.
    let none = GuestSees::default();
    assert_eq!(shown_to_a_guest(none), (vec!["th-added"], false, 3 + 2));
    let progress = GuestSees {
        progress: true,
        ..none
    };
    let columns = vec!["th-progress", "th-last", "th-added"];
    assert_eq!(shown_to_a_guest(progress), (columns, false, 5 + 2));
    let columns = vec![
        "th-status",
        "th-progress",
        "th-rating",
        "th-last",
        "th-added",
    ];
    assert_eq!(shown_to_a_guest(GuestSees::ALL), (columns, true, 7 + 2));
}
