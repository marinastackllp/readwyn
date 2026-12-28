//! A tree holds the words, the roles, and the states of a screen. Each test names the board that
//! gives its words, and checks by name the sizes that the tree does not hold.
//!
//! Linux only: the text of a shortcut and the window controls change the tree on the other systems.

#![cfg(target_os = "linux")]

use crate::common;

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::Arc;

use common::*;
use gpui::accesskit::{Node, NodeId, Rect, Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

use crate::quit_while_importing::{importing, open_with_jobs};

const ROOT: NodeId = NodeId(0);

fn dump(vcx: &mut VisualTestContext) -> String {
    let nodes: HashMap<NodeId, Node> = vcx
        .update(|window, _| window.a11y_nodes())
        .into_iter()
        .collect();
    let mut text = String::new();
    write_node(&nodes, ROOT, 0, &mut text);
    text
}

fn write_node(nodes: &HashMap<NodeId, Node>, id: NodeId, depth: usize, text: &mut String) {
    let Some(node) = nodes.get(&id) else {
        return;
    };
    let _ = write!(text, "{}{:?}", "  ".repeat(depth), node.role());
    for words in [node.label(), node.value()].into_iter().flatten() {
        let words = words.trim();
        if !words.is_empty() {
            let _ = write!(text, " {words:?}");
        }
    }
    if node.is_disabled() {
        text.push_str(" disabled");
    }
    if node.is_hidden() {
        text.push_str(" hidden");
    }
    if node.is_selected() == Some(true) {
        text.push_str(" selected");
    }
    match node.is_expanded() {
        Some(true) => text.push_str(" expanded"),
        Some(false) => text.push_str(" collapsed"),
        None => {}
    }
    match node.toggled() {
        Some(Toggled::True) => text.push_str(" on"),
        Some(Toggled::False) => text.push_str(" off"),
        Some(Toggled::Mixed) => text.push_str(" mixed"),
        None => {}
    }
    text.push('\n');
    for child in node.children() {
        write_node(nodes, *child, depth + 1, text);
    }
}

/// The box of the topmost node with these words.
fn place(vcx: &mut VisualTestContext, role: Role, words: &str) -> Rect {
    tree(vcx)
        .values()
        .filter(|node| node.role() == role)
        .filter(|node| [node.label(), node.value()].contains(&Some(words)))
        .filter_map(|node| node.bounds())
        .min_by(|a, b| a.y0.total_cmp(&b.y0))
        .unwrap_or_else(|| panic!("no {role:?} {words:?}"))
}

#[track_caller]
fn assert_px(value: f64, board: f64, what: &str) {
    assert!((value - board).abs() < 1., "{what}: {value}, not {board}");
}

fn fake() -> Fake {
    Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
        detail(row(3, "The Waves", &["Virginia Woolf"])),
    ])
}

fn library_window(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// Board: `LibraryList.dc.html`.
#[gpui::test]
fn the_library_list(cx: &mut TestAppContext) {
    let (view, vcx) = library_window(cx);
    update(&view, vcx, |v, _, cx| {
        v.set_layout(ryn_view::state::Layout::List, cx)
    });
    insta::assert_snapshot!(dump(vcx));

    let head = |vcx: &mut VisualTestContext, role, words| place(vcx, role, words).x0;
    let starts = [
        head(vcx, Role::Label, "Status") - 10.,
        head(vcx, Role::Button, "Progress"),
        head(vcx, Role::Button, "Rating"),
        head(vcx, Role::Button, "Last read"),
    ];
    let ends = [
        place(vcx, Role::Label, "Reading").x1,
        place(vcx, Role::Label, "22%").x1,
        place(vcx, Role::Image, "4 of 5 stars").x1,
    ];
    let shares: Vec<f64> = (0..3)
        .map(|i| (starts[i + 1] - starts[i]) / (ends[i] + 10. - starts[i]))
        .collect();
    assert!(
        shares.iter().all(|share| (share - shares[0]).abs() < 0.03),
        "status, progress, and rating have room in proportion to what they draw: {shares:?}"
    );
}

/// Board: `Book.dc.html`.
#[gpui::test]
fn the_book_overview(cx: &mut TestAppContext) {
    let (view, vcx) = library_window(cx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    insta::assert_snapshot!(dump(vcx));
}

/// Board: `BookDetails.dc.html`.
#[gpui::test]
fn the_book_details(cx: &mut TestAppContext) {
    let (view, vcx) = library_window(cx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(ryn_view::state::BookTab::Details, w, cx)
    });
    insta::assert_snapshot!(dump(vcx));

    let label = place(vcx, Role::Label, "Progress");
    let note =
        "Moves your place without opening the book. The reader opens at the start of that page.";
    let note = place(vcx, Role::Label, note);
    assert_px(label.width(), 150., "the column of the labels");
    assert_px(
        note.x0 - label.x0,
        150. + 12.,
        "the note starts under the value",
    );
    let tabs = place(vcx, Role::TabList, "Sections of the book");
    let first = place(vcx, Role::Label, "Your reading");
    let files = place(vcx, Role::Label, "Files");
    assert_px(first.y0 - tabs.y1, 24., "over the first heading");
    assert_px(files.y0 - note.y1, 10. + 1. + 28., "over the next heading");
    let dot = bounds(vcx, "book-in-library-dot");
    assert!(dot.size.width > px(0.), "a dot is before the note: {dot:?}");
    let mut facts: Vec<Rect> = tree(vcx)
        .values()
        .filter(|node| node.role() == Role::ListItem)
        .filter_map(|node| node.bounds())
        .collect();
    facts.sort_by(|a, b| a.y0.total_cmp(&b.y0));
    assert!(facts.iter().all(|fact| fact.height() >= 44.), "{facts:?}");
    let [.., words, _genres, _tags, last] = facts[..] else {
        panic!("too few facts: {facts:?}");
    };
    assert_px(
        last.height() - words.height(),
        1.,
        "the last fact with a button has a line under it",
    );
}

/// Board: `QuitWhileImporting.dc.html`.
#[gpui::test]
fn the_quit_while_importing_alert(cx: &mut TestAppContext) {
    let (view, vcx, jobs) = open_with_jobs(cx, fake());
    importing(&view, vcx, &jobs);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    insta::assert_snapshot!(dump(vcx));

    let bar = place(vcx, Role::ProgressIndicator, "Importing 412 of 1,206 books");
    assert_px(bar.width(), 520., "the bar of the notice");
    let title = place(vcx, Role::Label, "Importing from calibre");
    let left = place(vcx, Role::Label, "About 10 min left");
    assert_px(left.y0 - title.y1, 8. + 4. + 8., "the bar of the sidebar");
}

/// Board: `LinuxSettings.dc.html`.
#[gpui::test]
fn the_appearance_settings(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(fake());
    let (_, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Appearance, window, cx)
    });
    vcx.simulate_resize(size(px(880.), px(1000.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    insta::assert_snapshot!(dump(vcx));

    let option = place(vcx, Role::RadioButton, "Light");
    let name = place(vcx, Role::Label, "Light");
    assert_px(option.width(), 132., "a theme");
    assert_px(name.y0 - option.y0, 86. + 8., "the picture of a theme");
    let row = place(vcx, Role::Group, "Library");
    let note = place(vcx, Role::Label, "Changes apply right away.");
    assert_px(note.x1, row.x1, "the note is at the end of its line");
}

/// Board: `SettingsMacsDamaged.dc.html`.
#[gpui::test]
fn the_other_devices_settings_with_settings_that_do_not_parse(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let mut backend = fake();
    backend.server = Some(ServerStatus {
        name: "Sid’s iMac".into(),
        port: 7313,
        listen_error: Some(ryn_text::text!("core-file-unreadable", what = "server")),
        damaged: Some(DamagedFile::ServerSettings),
        ..ServerStatus::default()
    });
    let backend = Arc::new(backend);
    let (_, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Devices, window, cx));
    vcx.simulate_resize(size(px(880.), px(1000.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    insta::assert_snapshot!(dump(vcx));

    let start = place(vcx, Role::Switch, "Readwyn server").x0;
    let network = place(vcx, Role::Button, "Network: This computer only");
    assert!(network.x0 - start > 30., "the word before the network");
    let port = bounds(vcx, "port-pair");
    assert!(
        port.size.width > px(80. + 8. + 30.),
        "the words before the port"
    );
    let notice = "Turn on Readwyn server to let other devices connect.";
    let notice = place(vcx, Role::Label, notice);
    assert_px(
        notice.x0 - start,
        1. + 14. + 16. + 12.,
        "the icon of the notice",
    );
}

/// Board: `SettingsDevices.dc.html`, without an e-reader.
#[gpui::test]
fn the_ereaders_settings(cx: &mut TestAppContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(fake());
    let (_, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Ereaders, window, cx));
    vcx.simulate_resize(size(px(880.), px(1100.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    insta::assert_snapshot!(dump(vcx));
}
