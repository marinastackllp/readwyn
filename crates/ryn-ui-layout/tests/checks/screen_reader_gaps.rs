//! The rules that the robots showed (`docs/ui/accessibility.md`, "The robots"), in the parts
//! that no other test checks: the arrow keys on Grid and List, the focus after the last
//! word of My Words goes, "Back to Stats", the drawn texts of the lines of a sync review,
//! no busy status before a file chooser, the description of the tab 3D library, the arrow
//! keys in Go to page, the ends of a list of check boxes, Dismiss of a toast, F1 in the
//! reader, and the menu at a switch of the library. Each test checks what a screen reader
//! hears or what a key does, in the tree for screen readers of a headless window.

use crate::common;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use common::*;
use gpui::accesskit::{Live, Node, NodeId, Role};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_ui::window::{LibraryWindow, Menu};
use ryn_view::settings::state::Tab;
use ryn_view::state::{Layout, NotebookView, Screen};

/// Two books: Middlemarch and Persuasion.
fn two() -> Fake {
    let mut books = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    books.facets.total = 2;
    books
}

/// A library window over `books`, with its tree for screen readers.
fn open_fake(
    cx: &mut TestAppContext,
    books: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// The tree of the last frame, by id.
fn tree(vcx: &mut VisualTestContext) -> HashMap<NodeId, Node> {
    vcx.update(|window, _| window.a11y_nodes())
        .into_iter()
        .collect()
}

/// The words of a node: its label, else its value, else the words of the labels in it,
/// as a screen reader names a button from its contents.
fn name(nodes: &HashMap<NodeId, Node>, node: &Node) -> String {
    if let Some(words) = node.label().or(node.value()) {
        return words.trim().to_owned();
    }
    node.children()
        .iter()
        .filter_map(|c| nodes.get(c))
        .map(|c| name(nodes, c))
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The node that has the focus.
fn focus_id(vcx: &mut VisualTestContext) -> Option<NodeId> {
    vcx.update(|window, _| window.a11y_focus())
}

/// The focused node: its role and its name.
fn focused(vcx: &mut VisualTestContext) -> Option<(Role, String)> {
    let nodes = tree(vcx);
    let focus = focus_id(vcx)?;
    let node = nodes.get(&focus)?;
    Some((node.role(), name(&nodes, node)))
}

/// Presses `key` and draws again.
fn press(vcx: &mut VisualTestContext, key: &str) {
    vcx.simulate_keystrokes(key);
    settle(vcx);
}

/// Presses `key` until the focused node is one that `want` takes, at most `most` times.
/// False if no press reached one.
fn key_to(
    vcx: &mut VisualTestContext,
    key: &str,
    most: usize,
    want: impl Fn(Role, &str) -> bool,
) -> bool {
    for _ in 0..most {
        press(vcx, key);
        if focused(vcx).is_some_and(|(role, name)| want(role, &name)) {
            return true;
        }
    }
    false
}

/// The ids of the nodes in the node `id`, not the node itself.
fn inside(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<NodeId> {
    let mut found = Vec::new();
    let mut open: Vec<NodeId> = nodes
        .get(&id)
        .map(|n| n.children().to_vec())
        .unwrap_or_default();
    while let Some(at) = open.pop() {
        let Some(node) = nodes.get(&at) else {
            continue;
        };
        found.push(at);
        open.extend(node.children().iter().copied());
    }
    found
}

/// Each name that a screen reader speaks as it shows: a named node that is live, or that
/// is in a live node and does not turn it off.
fn said(vcx: &mut VisualTestContext) -> Vec<String> {
    fn walk(nodes: &HashMap<NodeId, Node>, id: NodeId, live: bool, out: &mut Vec<String>) {
        let Some(node) = nodes.get(&id) else {
            return;
        };
        let live = match node.live() {
            Some(Live::Off) => false,
            Some(_) => true,
            None => live,
        };
        if live && let Some(words) = node.label().or(node.value()) {
            out.push(words.to_owned());
        }
        for child in node.children() {
            walk(nodes, *child, live, out);
        }
    }
    let nodes = tree(vcx);
    let root = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Window)
        .map(|(id, _)| *id)
        .expect("the window");
    let mut out = Vec::new();
    walk(&nodes, root, false, &mut out);
    out
}

/// Line 305: a row of tabs is one tab stop, and the arrow keys show the tab after and take
/// the focus with them. Right on Grid shows List, and List has the focus.
#[test]
fn right_on_grid_shows_the_list_and_takes_the_focus_to_list() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_fake(&mut cx, two());
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.library.layout),
        Layout::Grid
    );
    assert!(
        key_to(vcx, "tab", 60, |r, n| r == Role::Tab
            && n.starts_with("Grid")),
        "Tab reaches Grid: {:?}",
        focused(vcx)
    );
    press(vcx, "right");
    let list = focused(vcx);
    assert!(
        list.as_ref()
            .is_some_and(|(r, n)| *r == Role::Tab && n.starts_with("List")),
        "{list:?}"
    );
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.library.layout),
        Layout::List
    );
}

/// Line 318: after a remove, the focus goes to the row in the place of the removed row,
/// else to the last row, else to the tab of the list. The remove of the only word of My
/// Words gives the focus to the tab "My Words".
#[test]
fn the_remove_of_the_only_word_gives_the_focus_to_the_tab_my_words() {
    let mut cx = TestAppContext::single();
    let mut fake = two();
    let book = WordBook {
        library: LibraryId("home".into()),
        book: BookId(1),
    };
    fake.words = MyWords {
        groups: vec![WordGroup {
            headword: "forlorn".into(),
            entry: None,
            terms: vec![SavedWord {
                term: "forlorn".into(),
                book: Some(book.clone()),
                book_title: Some("Middlemarch".into()),
                saved_at: Timestamp(0),
            }],
        }],
        books: vec![WordBookInfo {
            book,
            title: "Middlemarch".into(),
            thumb_path: None,
            words: 1,
        }],
        total: 1,
    };
    let (view, vcx) = open_fake(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    assert!(
        key_to(vcx, "tab", 60, |r, n| r == Role::Button
            && n == "Remove forlorn"),
        "Tab reaches Remove forlorn: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    let tab = focused(vcx);
    assert!(
        tab.as_ref()
            .is_some_and(|(r, n)| *r == Role::Tab && n.starts_with("My Words")),
        "{tab:?}"
    );
}

/// 2025: Walden finished.
fn finished_walden() -> ReadingStats {
    ReadingStats {
        range: StatsRange::Year,
        first: Day::new(2025, 1, 1),
        last: Day::new(2025, 12, 31),
        previous: None,
        next: None,
        today: Day::new(2026, 10, 22),
        elapsed_days: 365,
        seconds: 3600,
        undated_seconds: 0,
        bars: vec![],
        finished: vec![FinishedBook {
            library: LibraryId("home".into()),
            row: row(2, "Walden", &["Henry David Thoreau"]),
            finished: Day::new(2025, 11, 30),
            rating: None,
            pages: Some(352),
        }],
        finished_count: 1,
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
        total_seconds: 3600,
        average_seconds: None,
        busiest_hour: None,
        busiest_weekday: None,
        authors: TopLists::default(),
        genres: TopLists::default(),
        series: TopLists::default(),
        average_rating: None,
        rated_books: 0,
        review_years: vec![],
    }
}

/// Line 344: a screen that opens a book records where it came from, and Back says where it
/// goes. A book that Stats opened has "Back to Stats".
#[test]
fn back_on_a_book_that_stats_opened_says_back_to_stats() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Walden", &["Henry David Thoreau"])),
    ]);
    fake.stats = Some(finished_walden());
    let (view, vcx) = open_fake(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    assert!(
        key_to(vcx, "tab", 60, |r, n| r == Role::Button
            && n.starts_with("Walden")),
        "Tab reaches Walden: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    let back = ryn_text::text!("book-back-stats-spoken");
    assert_eq!(back, "Back to Stats");
    let nodes = tree(vcx);
    let backs: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Button && name(&nodes, n).starts_with("Back"))
        .map(|n| name(&nodes, n))
        .collect();
    assert!(backs.iter().any(|n| n == back), "{backs:?}");
    assert!(
        !backs.iter().any(|n| n == "Back to the library"),
        "{backs:?}"
    );
}

const MOUNT: &str = "/Volumes/KOBOeReader";

fn kobo() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Clara 2E".into()),
        id: Some("1".into()),
        key: Some("kobo:1".into()),
        book_count: Some(34),
        ..Default::default()
    }
}

/// A Kobo connected, with Middlemarch on it.
fn with_kobo(mut fake: Fake) -> Fake {
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    fake
}

/// A change of the progress of Middlemarch, from the device.
fn progress(id: u32) -> SyncRow {
    SyncRow {
        id,
        book: BookId(1),
        book_title: "Middlemarch".into(),
        item: SyncItem::Field {
            field: SyncField::Progress,
            from: Some("18%".into()),
            to: "22% · ~p. 196".into(),
        },
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

/// Line 437: the lines of the sync review hide their drawn texts, so that Orca does not
/// read each text after the name. No line holds a text node.
#[test]
fn the_lines_of_the_sync_review_hold_no_drawn_text() {
    let mut cx = TestAppContext::single();
    let mut fake = with_kobo(two());
    let count = |changes, books| ChangeCount { changes, books };
    fake.counts = Some(SyncCounts {
        from_device: count(2, 1),
        to_device: count(0, 0),
    });
    fake.sync = Some(SyncPreview {
        id: 1,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: vec![progress(1), progress(2)],
        notes: vec![],
        left_out: vec![],
        left_out_rows: vec![],
        unread_highlights: vec![],
        notice: None,
    });
    let (view, vcx) = open_fake(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
    });
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    let nodes = tree(vcx);
    let list = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::List && n.label() == Some("Changes"))
        .map(|(id, _)| *id)
        .expect("the list of the changes");
    let lines: Vec<NodeId> = inside(&nodes, list)
        .into_iter()
        .filter(|id| nodes.get(id).is_some_and(|n| n.role() == Role::CheckBox))
        .collect();
    assert_eq!(lines.len(), 3, "the book and its two changes");
    for line in lines {
        let texts: Vec<String> = inside(&nodes, line)
            .iter()
            .filter_map(|id| nodes.get(id))
            .filter(|n| n.role() == Role::Label)
            .map(|n| name(&nodes, n))
            .collect();
        let line_name = nodes.get(&line).map(|n| name(&nodes, n));
        assert!(texts.is_empty(), "{line_name:?} holds {texts:?}");
    }
}

/// Line 448: no busy status is said before a file chooser; the chooser and the save say
/// each step. An export format of the Notebook says nothing but the opening of the chooser
/// while the chooser of the system is open.
#[test]
fn an_export_of_the_notebook_says_no_busy_status_before_the_chooser() {
    let mut cx = TestAppContext::single();
    let mut book = detail(row(3, "The Keeper's Almanac", &["Wren Ashdown"]));
    book.row.highlights = 1;
    let mut tea = highlight("tea", "The Lamp Room");
    tea.page = Some(PageNumber::Print("1".into()));
    book.annotations = vec![tea];
    let (view, vcx) = open_fake(&mut cx, Fake::new(vec![book]));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(3), cx));
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::NotebookExport, cx)
    });
    let before = said(vcx);
    update(&view, vcx, |v, _, cx| {
        v.export_notebook_book(ExportFormat::Markdown, cx)
    });
    assert!(vcx.did_prompt_for_new_path(), "the chooser is open");
    let new: Vec<String> = said(vcx)
        .into_iter()
        .filter(|s| !before.contains(s))
        .collect();
    assert!(
        new.iter()
            .all(|s| s.starts_with("Opening the file chooser")),
        "a status before the chooser: {new:?}"
    );
    vcx.simulate_new_path_selection(|_| None);
    settle(vcx);
}

/// Line 491: a tab says where a setting that the reader may look for there is instead. The
/// tab 3D library says that its sound cues are in Accessibility.
#[test]
fn the_tab_3d_library_says_that_its_sound_cues_are_in_accessibility() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(two());
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Appearance, window, cx)
    });
    vcx.simulate_resize(size(px(780.), px(1000.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let tab = nodes
        .values()
        .find(|n| n.role() == Role::Tab && n.label() == Some(Tab::Library3d.label()))
        .expect("the tab 3D library");
    let description = tab.description().unwrap_or_default();
    assert!(description.contains("in Accessibility"), "{description:?}");
}

/// The reader of a chapter of Middlemarch, with the tree for screen readers.
fn open_middlemarch(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 10, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let (view, vcx) = open_reader(cx, two(), book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    for _ in 0..20_000 {
        if read_reader(&view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            settle(vcx);
            return (view, vcx);
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    panic!("the chapter is not laid out");
}

/// Line 502: a dialog with the key context `ui::MENU_CONTEXT` alone keeps the arrow keys
/// of its fields. Up and Down in the field of Go to page keep the focus in the field.
#[test]
fn up_and_down_in_go_to_page_keep_the_focus_in_the_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch(&mut cx);
    press(vcx, &shortcut("alt-cmd-g"));
    assert!(read_reader(&view, vcx, |r| r.go_to_page_open()));
    let field = focused(vcx);
    assert!(
        field
            .as_ref()
            .is_some_and(|(r, _)| matches!(r, Role::TextInput | Role::SpinButton)),
        "the field has the focus: {field:?}"
    );
    let id = focus_id(vcx);
    for key in ["up", "down"] {
        press(vcx, key);
        assert_eq!(
            focus_id(vcx),
            id,
            "{key} moved the focus: {:?}",
            focused(vcx)
        );
        assert!(read_reader(&view, vcx, |r| r.go_to_page_open()), "{key}");
    }
}

fn facet(value: &str, count: u32) -> FacetValue {
    FacetValue {
        value: value.into(),
        count,
    }
}

/// Line 542: a list of check boxes in a dialog is one Tab stop: Up and Down move inside it,
/// and past its ends to the control before or after. The authors of the Filter panel: Up on
/// the first goes where Shift-Tab goes, and Down on the last goes where Tab goes.
#[test]
fn up_on_the_first_check_box_and_down_on_the_last_leave_the_list() {
    let mut cx = TestAppContext::single();
    let mut books = two();
    books.facets.authors = vec![
        facet("George Eliot", 2),
        facet("Jane Austen", 1),
        facet("Thomas Hardy", 1),
    ];
    let (view, vcx) = open_fake(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let on = |vcx: &mut VisualTestContext, start: &str| {
        focused(vcx).is_some_and(|(r, n)| r == Role::CheckBox && n.starts_with(start))
    };
    assert!(
        key_to(vcx, "tab", 40, |r, n| r == Role::CheckBox
            && n.starts_with("George Eliot")),
        "Tab reaches the first author: {:?}",
        focused(vcx)
    );
    press(vcx, "shift-tab");
    let before = focus_id(vcx);
    assert!(!on(vcx, "George Eliot"), "Shift-Tab leaves the authors");
    press(vcx, "tab");
    assert!(on(vcx, "George Eliot"), "{:?}", focused(vcx));
    press(vcx, "up");
    assert_eq!(focus_id(vcx), before, "Up on the first: {:?}", focused(vcx));
    press(vcx, "tab");
    assert!(on(vcx, "George Eliot"), "{:?}", focused(vcx));
    press(vcx, "down");
    press(vcx, "down");
    assert!(on(vcx, "Thomas Hardy"), "{:?}", focused(vcx));
    press(vcx, "tab");
    let after = focus_id(vcx);
    let after_said = focused(vcx);
    assert!(
        after_said
            .as_ref()
            .is_some_and(|(r, _)| *r != Role::CheckBox),
        "Tab leaves the authors: {after_said:?}"
    );
    press(vcx, "shift-tab");
    assert!(on(vcx, "Thomas Hardy"), "{:?}", focused(vcx));
    press(vcx, "down");
    assert_eq!(
        focus_id(vcx),
        after,
        "Down on the last: {:?}, Tab: {after_said:?}",
        focused(vcx)
    );
}

/// Line 570: Escape and Dismiss close a toast that offers the next step, and the focus goes
/// back where it was. Return on Dismiss of the toast after a send.
#[test]
fn return_on_dismiss_of_the_toast_of_a_send_closes_it_and_gives_the_focus_back() {
    let mut cx = TestAppContext::single();
    let fake = with_kobo(two());
    let ejected = fake.ejected.clone();
    let (view, vcx) = open_fake(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    let before = vcx.update(|window, cx| window.focused(cx));
    update(&view, vcx, |v, _, cx| v.send_to_device(cx));
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Eject device".to_owned())),
        "Eject device of the toast has the focus"
    );
    press(vcx, "tab");
    assert_eq!(focused(vcx), Some((Role::Button, "Dismiss".to_owned())));
    press(vcx, "enter");
    settle(vcx);
    let nodes = tree(vcx);
    assert!(
        !nodes.values().any(
            |n| n.role() == Role::Status && name(&nodes, n).starts_with("Copied to the device")
        ),
        "the toast closed"
    );
    assert!(ejected.lock().unwrap().is_empty(), "nothing ejected");
    let after = vcx.update(|window, cx| window.focused(cx));
    assert_eq!(after, before, "the focus goes back where it was");
}

/// Line 572: the highlights of a book are reachable from the reader with ⇧⌘H, and F1 names
/// the key.
#[test]
fn f1_in_the_reader_names_the_key_of_the_highlights() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_middlemarch(&mut cx);
    press(vcx, "f1");
    let keys = said(vcx)
        .into_iter()
        .find(|s| s.starts_with("Up and Down read a line."));
    let wanted = format!(
        "{} opens the highlights of the book.",
        ryn_ui::keys::label("⇧⌘H")
    );
    assert!(
        keys.as_deref().is_some_and(|s| s.contains(&wanted)),
        "{wanted:?} in {keys:?}"
    );
}

/// Line 432: a switch of the library closes an open menu.
#[test]
fn a_switch_of_the_library_closes_an_open_menu() {
    let mut cx = TestAppContext::single();
    let mut books = two();
    books.libraries = vec![library("home", "Home library"), library("work", "Work")];
    let (view, vcx) = open_fake(&mut cx, books);
    assert!(
        key_to(vcx, "tab", 60, |_, n| n.starts_with("Middlemarch")),
        "Tab reaches Middlemarch"
    );
    press(vcx, "shift-f10");
    settle(vcx);
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.desk.menu.is_some()),
        "the menu of the book is open"
    );
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("work".into()), cx)
    });
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.desk.menu.is_none()),
        "the menu closed"
    );
    let nodes = tree(vcx);
    assert!(
        !nodes.values().any(|n| n.role() == Role::Menu),
        "a menu stays in the tree"
    );
}

/// A key that opens a sheet moves the focus once. After Tab to a book of the library, ⌘E
/// moved the focus three times: to the window, to "Continue reading" of the page of the
/// book, and then to the field "Title" of Edit details. The focus goes from the book
/// straight to "Title".
#[test]
fn command_e_on_a_book_of_the_library_moves_the_focus_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_fake(&mut cx, two());
    assert!(
        key_to(vcx, "tab", 60, |_, n| n
            .starts_with("Middlemarch, by George Eliot")),
        "Tab reaches Middlemarch: {:?}",
        focused(vcx)
    );
    vcx.update(|window, _| window.a11y_take_focus_moves());
    press(vcx, &shortcut("cmd-e"));
    settle(vcx);
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    assert!(
        view.read_with(vcx, |v, _| v.edit_open()),
        "the sheet is open"
    );
    let nodes = tree(vcx);
    let heard: Vec<(Role, String)> = moves
        .iter()
        .map(|id| {
            nodes
                .get(id)
                .map(|n| (n.role(), name(&nodes, n)))
                .unwrap_or((Role::Unknown, String::new()))
        })
        .collect();
    assert_eq!(
        heard,
        [(Role::TextInput, "Title".to_owned())],
        "the focus on its way into the sheet: {moves:?}"
    );
}
