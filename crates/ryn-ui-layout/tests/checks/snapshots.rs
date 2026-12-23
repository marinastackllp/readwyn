//! The layout snapshots of the main screens.
//! A test draws a screen on GPUI's test platform and writes its tree for screen readers as
//! text: one line for each node, with its role, its words, its state, and its bounds in
//! whole pixels. `insta` compares the text with the file in `tests/checks/snapshots/`. A
//! change of what a screen holds or where it draws it fails the test of that screen, and
//! the diff names the changed lines. `INSTA_UPDATE=always` writes the new text, and
//! `git diff` shows it for review.
//!
//! The tests run on Linux only, where the work containers run loop C. The text of a shortcut
//! (Ctrl+, against ⌘,) and the window controls of Windows change the tree on the other
//! systems. The test platform measures text with a fixed width of 0.6 em a letter, not with
//! the real faces, so the bounds differ from a capture and are the same on every Linux
//! computer.
//!
//! To accept a change, run the test with `INSTA_UPDATE=always` (in a work container:
//! `box cargo --config 'env.INSTA_UPDATE="always"' test -p ryn-ui-layout --test checks
//! snapshots`), copy the files back, and read `git diff` of the snapshot files. Commit them
//! with the change. A new screen gets a test here. Its first run writes the file `.snap.new`
//! and fails: rename it to `.snap` after you read it.

#![cfg(target_os = "linux")]

use crate::common;

use std::collections::HashMap;
use std::fmt::Write;
use std::sync::Arc;

use common::*;
use gpui::accesskit::{Node, NodeId, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

const ROOT: NodeId = NodeId(0);

/// The tree of the last frame as text, from the root down, two spaces of indent a level.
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
    if let Some(r) = node.bounds() {
        let _ = write!(
            text,
            " [{} {} {}x{}]",
            r.x0.round(),
            r.y0.round(),
            (r.x1 - r.x0).round(),
            (r.y1 - r.y0).round()
        );
    }
    text.push('\n');
    for child in node.children() {
        write_node(nodes, *child, depth + 1, text);
    }
}

fn fake() -> Fake {
    Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
        detail(row(3, "The Waves", &["Virginia Woolf"])),
    ])
}

/// The library window at 1280 x 800, with the tree for screen readers.
fn library_window(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake(), Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

#[gpui::test]
fn the_library_grid(cx: &mut TestAppContext) {
    let (_, vcx) = library_window(cx);
    insta::assert_snapshot!(dump(vcx));
}

#[gpui::test]
fn the_library_list(cx: &mut TestAppContext) {
    let (view, vcx) = library_window(cx);
    update(&view, vcx, |v, _, cx| {
        v.set_layout(ryn_view::state::Layout::List, cx)
    });
    insta::assert_snapshot!(dump(vcx));
}

#[gpui::test]
fn the_book_overview(cx: &mut TestAppContext) {
    let (view, vcx) = library_window(cx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    insta::assert_snapshot!(dump(vcx));
}

#[gpui::test]
fn the_book_details(cx: &mut TestAppContext) {
    let (view, vcx) = library_window(cx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(ryn_view::state::BookTab::Details, w, cx)
    });
    insta::assert_snapshot!(dump(vcx));
}

/// Quit while an import from calibre runs in the app (`QuitWhileImporting.dc.html`).
#[gpui::test]
fn the_quit_while_importing_alert(cx: &mut TestAppContext) {
    let (view, vcx) = library_window(cx);
    update(&view, vcx, |v, _, cx| {
        let library = v.state.library.libraries[0].id.clone();
        v.state.library.extras.jobs = vec![Job {
            id: JobId(1),
            kind: JobKind::Import,
            library,
            state: JobState::Running,
            done: 412,
            total: 1206,
            percent: 34,
            current: Some("Middlemarch".into()),
            step: None,
            seconds_left: Some(600),
            message: None,
            warnings: vec![],
            problem_books: 0,
            device: None,
        }];
        cx.notify();
    });
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    insta::assert_snapshot!(dump(vcx));
}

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
}

/// Other devices while server.json does not parse: the message of the file and "Reset…"
/// under the line "Network" (`SettingsMacsDamaged.dc.html`).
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
}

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
