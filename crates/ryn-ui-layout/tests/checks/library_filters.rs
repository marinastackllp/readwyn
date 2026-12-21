//! The filter panel of the library and the line of its filters: the check boxes and
//! the chips of each section, their Tab stops, the live line of the filters, and the
//! focus after a chip goes.

use crate::common;

use std::collections::HashMap;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::window::Menu;
use ryn_view::state::FacetKind;

/// Rows of the Filter panel said only "tab": each row is a check box with its value, its
/// books, and its state.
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

/// The Filter panel said "menu", and a screen reader then expected menu items: it is a
/// dialog with its name.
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

/// "Showing 0 of 21 books:" ended in its colon, and a chip of a filter read as a toggle
/// that was pressed: the line names the filters, and a chip is a button that says what it
/// does.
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

/// "Clear all" of the chips gave the focus to the search at the top of the window: the
/// books take it.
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

/// Return on a chip takes its filter away, and the books take the focus, not the search at
/// the top.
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

/// The node of the Filter panel whose name starts with `start`, with its role.
fn panel_node(nodes: &HashMap<NodeId, Node>, role: Role, start: &str) -> (NodeId, Node) {
    nodes
        .iter()
        .find(|(_, n)| n.role() == role && name(nodes, n).starts_with(start))
        .map(|(id, n)| (*id, n.clone()))
        .unwrap_or_else(|| panic!("the {role:?} {start}"))
}

/// The name of the nearest group around the node `id`.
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

/// The shelves and the smart shelves are made only in the Filter panel. The description of
/// the Filter button names what the panel holds.
#[test]
fn the_filter_button_names_the_shelves() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_two_books(&mut cx);
    let nodes = tree(vcx);
    let (_, filter) = panel_node(&nodes, Role::Button, "Filter");
    let words = filter.description().unwrap_or_default();
    assert!(words.starts_with("Shelves and smart shelves"), "{words:?}");
}

/// Each section of the Filter panel is a group named by its heading, so that a chip such as
/// "Science fiction 2" or "English 18" says its section.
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

/// "Show all N shelves" goes with its press. The first shelf that it showed takes the
/// focus; otherwise the focus goes to nothing, and Orca says "Readwyn frame 1 unfocused
/// dialog".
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

/// The line of the filters shows again after the page of a book and after a letter of the
/// search. The line is live only while its words are new, so that Orca does not say the
/// same words again.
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

/// The chips of a section of the Filter panel are one tab stop: Right goes to the next
/// chip, and Tab leaves the section. The first chip says the keys.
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

/// The Author section shows the three authors with the most books. Its find field says that
/// the section leaves out other authors and that the field finds them.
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

/// The words of the live line of the filters, if it is live.
fn showing(vcx: &mut VisualTestContext) -> Option<String> {
    said(vcx).into_iter().find(|w| w.starts_with("Showing"))
}

const READING: Option<StatusFilter> = Some(StatusFilter::Is(ReadingStatus::CurrentlyReading));

/// The line of the filters names the chosen status tab too: with the tab Reading chosen,
/// "Showing 0 of 21 books: Shelf: favorites" makes the shelf sound empty.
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

/// With a filter on, the live line of the filters stays as it was while the rows wait for a
/// new status tab, with the words that it was said with. Otherwise the line leaves the tree
/// and comes back as a new node, and Orca says the unchanged line again after each arrow
/// key on the status tabs.
#[test]
fn the_live_line_of_the_filters_stays_while_the_rows_wait_for_a_new_tab() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two());
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::Shelf, "favorites", cx)
    });
    let first = showing(vcx).expect("the line is said");
    // A new tab whose rows have not come yet.
    update(&view, vcx, |v, _, cx| {
        v.state.library.set_status_tab(READING);
        cx.notify();
    });
    assert_eq!(showing(vcx).as_deref(), Some(first.as_str()));
    // The rows of the tab came with the same count: the line keeps its words.
    update(&view, vcx, |v, _, cx| v.set_status_tab(READING, cx));
    assert_eq!(showing(vcx).as_deref(), Some(first.as_str()));
}

/// The check boxes of the Shelf, Tag, and Author sections are one tab stop for each
/// section: Tab leaves the section, Down goes to the next check box, and the first check
/// box says the keys.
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
    // The tags and the authors are one stop each too.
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

/// A checked shelf moves to the top of the Shelf section. The first check box says that the
/// checked shelves come first, so that the reader does not look for a shelf where it was.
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

/// A chip says what its count counts, not a bare count ("English 18"), and a language says
/// its name in the language of the app too, not only in its own script ("தமிழ் 2"). The
/// drawn chips stay.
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

/// F1 in the Filter dialog says the keys of the dialog, not the keys of the library.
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

/// The Filter panel opens on its first control, "New smart shelf", not on "Find a tag".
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

/// The same at a level that does not make shelves: the panel opens on its first shelf.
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
