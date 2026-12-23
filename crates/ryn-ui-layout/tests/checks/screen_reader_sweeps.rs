//! The rules that the robots showed (`docs/ui/accessibility.md`, "The robots"), in the parts
//! that no other test checks. Two sweeps hold a rule on every node of many screens: every
//! menu has a name, and no description is so like its name that Orca drops it. The other
//! tests check one rule each: "Selection cleared" after Clear, Shift-Tab and a click on a
//! choice of Add author, the focus after "All N" of the genres, Space in the Highlight
//! dialog, the remove of the book of the page, Cancel of the review of a sync, the colour
//! button of a highlight row, the way from the search to Review changes, End in the books
//! that only the device has, and the jump from a bookmark row. Each test checks what a
//! screen reader hears or what a key does, in the tree for screen readers of a headless
//! window.

use crate::common;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::accesskit::{Action, Live, Node, NodeId, Role};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::reader::ReaderView;
use ryn_ui::settings::SettingsWindow;
use ryn_ui::window::{LibraryWindow, Menu, MenuSpot};
use ryn_view::settings::state::Tab;
use ryn_view::state::{BookTab, Screen};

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

/// A settings window over `backend` on `tab`, with its tree for screen readers.
fn open_settings(
    cx: &mut TestAppContext,
    backend: Arc<dyn Backend>,
    tab: Tab,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(backend, tab, window, cx));
    vcx.simulate_resize(size(px(780.), px(1000.)));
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

/// The focused node itself.
fn focused_node(vcx: &mut VisualTestContext) -> Option<Node> {
    let nodes = tree(vcx);
    let focus = focus_id(vcx)?;
    nodes.get(&focus).cloned()
}

/// Presses `key` and draws again.
fn press(vcx: &mut VisualTestContext, key: &str) {
    vcx.simulate_keystrokes(key);
    settle(vcx);
}

/// Presses `key` until the focused node is one that `want` takes, at most `most` times.
/// True at once if the focused node already is one. False if no press reached one.
fn key_to(
    vcx: &mut VisualTestContext,
    key: &str,
    most: usize,
    want: impl Fn(Role, &str) -> bool,
) -> bool {
    for _ in 0..most {
        if focused(vcx).is_some_and(|(role, name)| want(role, &name)) {
            return true;
        }
        press(vcx, key);
    }
    focused(vcx).is_some_and(|(role, name)| want(role, &name))
}

/// The ids of the nodes in the node `id`, not the node itself.
fn inside(nodes: &HashMap<NodeId, Node>, id: NodeId) -> HashSet<NodeId> {
    let mut found = HashSet::new();
    let mut open: Vec<NodeId> = nodes
        .get(&id)
        .map(|n| n.children().to_vec())
        .unwrap_or_default();
    while let Some(at) = open.pop() {
        let Some(node) = nodes.get(&at) else {
            continue;
        };
        if found.insert(at) {
            open.extend(node.children().iter().copied());
        }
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

// The sweep of the menus.

/// The menus of the last frame that have no name, as "<where>: <items>". "<where>: no
/// menu" if the frame shows no menu: the step did not open one.
fn unnamed_menus(vcx: &mut VisualTestContext, at: &str) -> Vec<String> {
    let nodes = tree(vcx);
    let menus: Vec<&Node> = nodes.values().filter(|n| n.role() == Role::Menu).collect();
    if menus.is_empty() {
        return vec![format!("{at}: no menu")];
    }
    menus
        .into_iter()
        .filter(|n| n.label().is_none_or(|l| l.trim().is_empty()))
        .map(|n| format!("{at}: a menu without a name over {:?}", name(&nodes, n)))
        .collect()
}

/// Opens each menu of `menus` in the library window `view`, one at a time, and returns the
/// menus without a name.
fn sweep_window_menus(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    menus: &[(&str, Menu)],
) -> Vec<String> {
    let mut found = Vec::new();
    for (at, menu) in menus {
        update(view, vcx, |v, _, cx| v.toggle_menu(*menu, cx));
        settle(vcx);
        found.extend(unnamed_menus(vcx, at));
        update(view, vcx, |v, _, cx| v.close_menu(cx));
    }
    found
}

const MOUNT: &str = "/Volumes/KOBOeReader";

fn kobo() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Clara 2E".into()),
        firmware: Some("4.41.23145".into()),
        id: Some("1".into()),
        key: Some("kobo:1".into()),
        free_bytes: Some(11_200_000_000),
        capacity_bytes: Some(32_000_000_000),
        book_count: Some(34),
        ..Default::default()
    }
}

fn counts() -> SyncCounts {
    let count = |changes, books| ChangeCount { changes, books };
    SyncCounts {
        from_device: count(8, 3),
        to_device: count(5, 4),
    }
}

/// A Kobo with Middlemarch on it, 8 changes from it and 5 to it.
fn with_kobo(mut fake: Fake) -> Fake {
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    fake.counts = Some(counts());
    fake
}

/// Line 447: every menu has a name. Each menu of the library screen (Libraries, Sort, the
/// device card, "Add books", the menu key on a book, a right click on a book), of Status,
/// Add to shelf, and "…" of the selection bar, of the page of a book, of its Highlights
/// tab, of the Notebook, and of Edit details.
#[test]
fn every_menu_of_the_library_window_has_a_name() {
    let mut found = Vec::new();
    {
        let mut cx = TestAppContext::single();
        let mut books = with_kobo(two());
        books.libraries = vec![library("home", "Home library"), library("work", "Work")];
        let (view, vcx) = open_fake(&mut cx, books);
        update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
        found.extend(sweep_window_menus(
            &view,
            vcx,
            &[
                ("Libraries", Menu::Libraries),
                ("Sort", Menu::Sort),
                ("the device card", Menu::Device),
                ("Add books", Menu::AddBooks),
            ],
        ));
        assert!(
            key_to(vcx, "tab", 60, |_, n| n.starts_with("Middlemarch")),
            "Tab reaches Middlemarch"
        );
        press(vcx, "shift-f10");
        settle(vcx);
        found.extend(unnamed_menus(vcx, "the menu key on a book of the library"));
        press(vcx, "escape");
        update(&view, vcx, |v, _, cx| {
            v.open_book_menu(BookId(2), MenuSpot::Pointer(400, 300), cx)
        });
        found.extend(unnamed_menus(vcx, "a right click on a book of the library"));
        update(&view, vcx, |v, _, cx| v.close_menu(cx));
    }
    {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_fake(&mut cx, two());
        update(&view, vcx, |v, _, cx| {
            v.state.selection.toggle(BookId(1));
            v.state.selection.toggle(BookId(2));
            cx.notify();
        });
        found.extend(sweep_window_menus(
            &view,
            vcx,
            &[
                ("Status of the selection", Menu::SelectionStatus),
                ("Add to shelf of the selection", Menu::SelectionShelves),
                ("… of the selection bar", Menu::SelectionMore),
            ],
        ));
    }
    {
        let mut cx = TestAppContext::single();
        let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
        book.row.highlights = 1;
        book.annotations = vec![highlight("tea", "Chapter 1")];
        let mut books = Fake::new(vec![book]);
        books.facets.shelves = vec![FacetValue {
            value: "Victorian".into(),
            count: 1,
        }];
        let (view, vcx) = open_fake(&mut cx, books);
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        found.extend(sweep_window_menus(
            &view,
            vcx,
            &[
                ("Status of the page", Menu::Status),
                ("More actions of the page", Menu::More),
                ("Shelves of the page", Menu::Shelves),
            ],
        ));
        update(&view, vcx, |v, window, cx| {
            v.set_book_tab(BookTab::Highlights, window, cx)
        });
        found.extend(sweep_window_menus(
            &view,
            vcx,
            &[
                ("Export of the Highlights tab", Menu::NotebookExport),
                ("Colour of a highlight row", Menu::HighlightColour(0)),
            ],
        ));
        update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
        update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(1), cx));
        found.extend(sweep_window_menus(
            &view,
            vcx,
            &[("Export of the Notebook", Menu::NotebookExport)],
        ));
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
        // The language and the identifiers are under "More details".
        update(&view, vcx, |v, window, cx| v.toggle_edit_more(window, cx));
        settle(vcx);
        found.extend(sweep_window_menus(
            &view,
            vcx,
            &[
                ("Language of Edit details", Menu::Language),
                ("Add identifier of Edit details", Menu::AddIdentifier),
            ],
        ));
    }
    assert!(found.is_empty(), "{found:#?}");
}

/// The reader of a chapter of Middlemarch with `highlights`, laid out in full, over
/// `backend`, with the tree for screen readers.
fn open_reader_with(
    cx: &mut TestAppContext,
    mut backend: Fake,
    highlights: Vec<PlacedHighlight>,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let chapter = chapter(PROSE, 40, highlights);
    let book = reader_book("Middlemarch", &chapter, 3);
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    for _ in 0..20_000 {
        if read_reader(&view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            settle(vcx);
            return (view, vcx);
        }
        vcx.executor().advance_clock(Duration::from_millis(4));
        vcx.run_until_parked();
    }
    panic!("the chapter is not laid out");
}

fn voice(id: &str, name: &str) -> VoiceOption {
    VoiceOption {
        id: id.into(),
        name: name.into(),
        tag: "en-GB".into(),
        accent: "British".into(),
        quality: VoiceQuality::Natural,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
    }
}

/// A highlight of Middlemarch at `start..end` of its one chapter, placed in the reader.
fn placed(start: u32, end: u32) -> PlacedHighlight {
    PlacedHighlight {
        id: "h".into(),
        start,
        end,
        color: HighlightColor::Yellow,
        note: None,
    }
}

/// Line 447: every menu has a name. Each menu of the reader: the menu of the word and of the
/// highlight at the caret, the speed and the voice of the player bar, Page turn of the panel
/// Text, and Export of the tab Highlights.
#[test]
fn every_menu_of_the_reader_has_a_name() {
    let mut cx = TestAppContext::single();
    let mut backend = two();
    let mut annotation = highlight("h", "Chapter 1");
    annotation.anchor = Some(AnnotationAnchor {
        chapter: "c.xhtml".into(),
        start: 5,
        end: 19,
        ..AnnotationAnchor::default()
    });
    if let Some(book) = backend.details.lock().unwrap().first_mut() {
        book.row.highlights = 1;
        book.annotations = vec![annotation];
    }
    backend.stored_highlights = true;
    let (view, vcx) = open_reader_with(&mut cx, backend, vec![placed(5, 19)]);
    let mut found = Vec::new();
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 40));
        cx.notify();
    });
    press(vcx, "shift-f10");
    found.extend(unnamed_menus(vcx, "the menu of the word"));
    press(vcx, "escape");
    update_reader(&view, vcx, |r, _, cx| {
        r.model.place.a11y_caret = Some((0, 5));
        cx.notify();
    });
    press(vcx, "shift-f10");
    found.extend(unnamed_menus(vcx, "the menu of a highlight"));
    press(vcx, "escape");
    for (at, menu) in [
        ("Speed of the player bar", ryn_ui::reader::ListenMenu::Speed),
        ("Voice of the player bar", ryn_ui::reader::ListenMenu::Voice),
    ] {
        update_reader(&view, vcx, |r, _, cx| {
            r.model.listen.open = true;
            r.model.listen.voices = vec![voice("emma", "Emma"), voice("george", "George")];
            r.popovers.listen_menu = Some(menu);
            cx.notify();
        });
        settle(vcx);
        found.extend(unnamed_menus(vcx, at));
        update_reader(&view, vcx, |r, _, cx| {
            r.popovers.listen_menu = None;
            r.model.listen.open = false;
            cx.notify();
        });
    }
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
        r.open_customize(Some(ryn_ui::reader::text::TextRow::Layout), cx);
        r.panels.turn_menu = true;
        cx.notify();
    });
    settle(vcx);
    found.extend(unnamed_menus(vcx, "Page turn of the panel Text"));
    update_reader(&view, vcx, |r, _, cx| {
        r.panels.turn_menu = false;
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
    });
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| {
        r.panels.highlights.export_menu = true;
        cx.notify();
    });
    settle(vcx);
    found.extend(unnamed_menus(vcx, "Export of the tab Highlights"));
    assert!(found.is_empty(), "{found:#?}");
}

/// Line 447: every menu has a name. Each menu of Settings › Reading: Font, Page turn, and
/// "Another language…" of Speak.
#[test]
fn every_menu_of_settings_has_a_name() {
    use ryn_ui::settings::SettingsMenu;
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, Arc::new(two()), Tab::Reading);
    view.update_in(vcx, |v, _, cx| {
        v.state.speak.packs = vec![VoicePack {
            id: "natural".into(),
            quality: VoiceQuality::Natural,
            languages: vec!["en".into(), "fr".into()],
            size: 330_000_000,
            state: DictionaryState::NotDownloaded,
            kept: 0,
        }];
        cx.notify();
    });
    settle(vcx);
    let mut found = Vec::new();
    for (at, menu) in [
        ("Font of Settings › Reading", SettingsMenu::Font),
        ("Page turn of Settings › Reading", SettingsMenu::PageTurn),
        ("Another language of Speak", SettingsMenu::SpeakLanguage),
    ] {
        view.update_in(vcx, |v, _, cx| v.toggle_menu(menu, cx));
        settle(vcx);
        found.extend(unnamed_menus(vcx, at));
        view.update_in(vcx, |v, _, cx| {
            v.menu = None;
            cx.notify();
        });
        settle(vcx);
    }
    assert!(found.is_empty(), "{found:#?}");
}

// The sweep of the progress bars.

/// The progress bars of the last frame that have no name, as "<where>: <value>". "<where>:
/// no progress bar" if the frame shows no bar: the step did not show one.
fn unnamed_bars(vcx: &mut VisualTestContext, at: &str) -> Vec<String> {
    let nodes = tree(vcx);
    let bars: Vec<&Node> = nodes
        .values()
        .filter(|n| n.role() == Role::ProgressIndicator)
        .collect();
    if bars.is_empty() {
        return vec![format!("{at}: no progress bar")];
    }
    bars.into_iter()
        .filter(|n| n.label().is_none_or(|l| l.trim().is_empty()))
        .map(|n| {
            format!(
                "{at}: a progress bar without a name at {:?}",
                n.numeric_value()
            )
        })
        .collect()
}

/// Line 540: each progress bar has a name that says what goes on. An unnamed bar made Orca
/// say a bare "34 percent" at each change. The bar of the notice of an import, and the bar
/// of the download of a dictionary in Settings › Reading.
#[test]
fn every_progress_bar_has_a_name() {
    let mut found = Vec::new();
    {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_fake(&mut cx, two());
        update(&view, vcx, |v, _, cx| {
            v.state.library.extras.jobs = vec![Job {
                id: JobId(1),
                kind: JobKind::Import,
                library: LibraryId("home".into()),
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
            }];
            cx.notify();
        });
        assert!(vcx.debug_bounds("import-notice").is_some(), "the notice");
        found.extend(unnamed_bars(vcx, "the notice of an import"));
    }
    {
        let mut cx = TestAppContext::single();
        let mut backend = two();
        backend.dictionaries = vec![DictionaryInfo {
            name: "Open English WordNet".into(),
            state: DictionaryState::Downloading {
                done: 120_000_000,
                total: Some(11_400_000),
                seconds_left: Some(90),
            },
            downloadable: true,
            download_size: Some(11_400_000),
            disk_size: None,
            kept: 0,
            installed_at: None,
            language: Some("English".into()),
            attribution: None,
        }];
        let (_view, vcx) = open_settings(&mut cx, Arc::new(backend), Tab::Reading);
        found.extend(unnamed_bars(vcx, "the download of a dictionary"));
        // The bar says what goes on, as the bar of Look Up does: the line beside it says
        // only the bytes.
        let nodes = tree(vcx);
        if !nodes.values().any(|n| {
            n.role() == Role::ProgressIndicator
                && n.label() == Some("Downloading Open English WordNet")
        }) {
            found.push(
                "the download of a dictionary: no bar says \"Downloading Open English WordNet\""
                    .into(),
            );
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

// The sweep of the descriptions.

/// How alike two texts are, from 0 to 1, without regard to case: twice the characters of
/// the longest common blocks, found again on each side of a block, over the characters of
/// both texts. Orca 46 compares the name and the description of a control in this way, and
/// leaves out a description at 0.5 or more (`robots_r12_library.rs`).
fn similarity(a: &str, b: &str) -> f64 {
    fn matching(a: &[char], b: &[char]) -> usize {
        let (mut best, mut at_a, mut at_b) = (0, 0, 0);
        for i in 0..a.len() {
            for j in 0..b.len() {
                let mut k = 0;
                while i + k < a.len() && j + k < b.len() && a[i + k] == b[j + k] {
                    k += 1;
                }
                if k > best {
                    (best, at_a, at_b) = (k, i, j);
                }
            }
        }
        if best == 0 {
            return 0;
        }
        best + matching(&a[..at_a], &b[..at_b]) + matching(&a[at_a + best..], &b[at_b + best..])
    }
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    2.0 * matching(&a, &b) as f64 / (a.len() + b.len()) as f64
}

/// The focusable nodes of the last frame whose description is as like their name as 0.5
/// or more, as "<where>: <name> / <description>: <likeness>". The count of the focusable
/// nodes with a description goes to `checked`.
fn alike_descriptions(vcx: &mut VisualTestContext, at: &str, checked: &mut usize) -> Vec<String> {
    let nodes = tree(vcx);
    let mut found = Vec::new();
    for node in nodes.values() {
        if !node.supports_action(Action::Focus) {
            continue;
        }
        let Some(description) = node.description().filter(|d| !d.trim().is_empty()) else {
            continue;
        };
        *checked += 1;
        let label = name(&nodes, node);
        let likeness = similarity(&label, description);
        if likeness >= 0.5 {
            found.push(format!("{at}: {label:?} / {description:?}: {likeness:.2}"));
        }
    }
    found
}

/// Line 564: Orca 46 drops a description whose likeness to the name is 0.5 or more. No
/// focusable node of the library, of the tabs Overview and Details of the page of a book,
/// of the reader, or of a tab of Settings has such a description.
#[test]
fn no_description_is_as_like_its_name_as_orca_drops_it() {
    assert!(
        (similarity(
            "Notebook, 0 highlights, 0 words",
            "Highlights, notes and My Words"
        ) - 0.59)
            .abs()
            < 0.01,
        "the measure gives what Orca logged"
    );
    let mut found = Vec::new();
    let mut checked = 0;
    {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_fake(&mut cx, two());
        found.extend(alike_descriptions(vcx, "the library", &mut checked));
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        found.extend(alike_descriptions(vcx, "the page of a book", &mut checked));
        update(&view, vcx, |v, window, cx| {
            v.set_book_tab(BookTab::Details, window, cx)
        });
        found.extend(alike_descriptions(vcx, "the tab Details", &mut checked));
    }
    {
        let mut cx = TestAppContext::single();
        let (_view, vcx) = open_reader_with(&mut cx, two(), Vec::new());
        found.extend(alike_descriptions(vcx, "the reader", &mut checked));
    }
    for tab in Tab::ALL {
        let mut cx = TestAppContext::single();
        let (_view, vcx) = open_settings(&mut cx, Arc::new(two()), tab);
        let at = format!("Settings, {}", tab.label());
        found.extend(alike_descriptions(vcx, &at, &mut checked));
    }
    assert!(checked > 20, "only {checked} descriptions checked");
    assert!(found.is_empty(), "{found:#?}");
}

// The single rules.

/// Line 366: a change that removes something in silence (Escape or Clear that drops the
/// selection) says so in a live status of its own. Return on Clear of the selection bar
/// says "Selection cleared".
#[test]
fn clear_of_the_selection_bar_says_selection_cleared() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_fake(&mut cx, two());
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    assert!(
        key_to(vcx, "tab", 60, |r, n| r == Role::Button
            && n.starts_with("Clear")),
        "Tab reaches Clear: {:?}",
        focused(vcx)
    );
    assert!(
        !said(vcx).iter().any(|s| s == "Selection cleared"),
        "{:?}",
        said(vcx)
    );
    press(vcx, "enter");
    assert!(
        view.read_with(vcx, |v, _| v.state.selection.is_empty()),
        "Clear drops the selection"
    );
    assert!(
        said(vcx).iter().any(|s| s == "Selection cleared"),
        "{:?}",
        said(vcx)
    );
}

/// The sheet Edit details of Middlemarch, in a library whose authors are George Eliot and
/// Mira Okafor.
fn open_edit(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut books = two();
    books.facets.authors = vec![
        FacetValue {
            value: "George Eliot".into(),
            count: 1,
        },
        FacetValue {
            value: "Mira Okafor".into(),
            count: 3,
        },
    ];
    let (view, vcx) = open_fake(cx, books);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    settle(vcx);
    (view, vcx)
}

/// The authors of the form of Edit details.
fn form_authors(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(vcx, |v, _| {
        v.edit_form()
            .and_then(|f| f.names(&ryn_view::edit::Field::Authors))
            .map(<[String]>::to_vec)
            .unwrap_or_default()
    })
}

/// Line 381: a text field whose typed value is used only on Return also takes the value
/// when Tab or Shift-Tab leaves it, and says the change. Shift-Tab out of Add author adds
/// the typed name and leaves the field.
#[test]
fn shift_tab_out_of_add_author_adds_the_typed_name_and_leaves_the_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_edit(&mut cx);
    assert!(
        key_to(vcx, "tab", 30, |r, n| r == Role::TextInput
            && n == "Add author"),
        "Tab reaches Add author: {:?}",
        focused(vcx)
    );
    let field = focus_id(vcx);
    update(&view, vcx, |v, _, cx| {
        let input = v.edit_input("authors").expect("the field Add author");
        input.update(cx, |input, cx| input.set_text("Ann Brown", cx));
    });
    press(vcx, "shift-tab");
    assert!(
        form_authors(&view, vcx).iter().any(|a| a == "Ann Brown"),
        "{:?}",
        form_authors(&view, vcx)
    );
    assert!(
        said(vcx)
            .iter()
            .any(|s| s == "Added Ann Brown to the authors"),
        "{:?}",
        said(vcx)
    );
    assert_ne!(focus_id(vcx), field, "the focus left the field");
}

/// Line 381: the field does not use the blur for the typed value, because a click on a
/// choice of its menu moves the focus first. A click on Mira Okafor in the menu of "Mir"
/// adds Mira Okafor, and not "Mir".
#[test]
fn a_click_on_a_choice_of_add_author_adds_the_choice_and_not_the_typed_text() {
    use gpui::Focusable;
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_edit(&mut cx);
    update(&view, vcx, |v, window, cx| {
        let input = v.edit_input("authors").expect("the field Add author");
        input.update(cx, |input, cx| input.set_text("Mir", cx));
        window.focus(&input.focus_handle(cx));
    });
    settle(vcx);
    let nodes = tree(vcx);
    let choice = nodes
        .values()
        .find(|n| n.role() == Role::MenuItem && name(&nodes, n).starts_with("Mira Okafor"))
        .and_then(Node::bounds)
        .unwrap_or_else(|| {
            let items: Vec<String> = nodes
                .values()
                .filter(|n| n.role() == Role::MenuItem)
                .map(|n| name(&nodes, n))
                .collect();
            panic!("no choice Mira Okafor in {items:?}")
        });
    let at = gpui::point(
        px(((choice.x0 + choice.x1) / 2.) as f32),
        px(((choice.y0 + choice.y1) / 2.) as f32),
    );
    vcx.simulate_click(at, gpui::Modifiers::none());
    settle(vcx);
    let authors = form_authors(&view, vcx);
    assert!(authors.iter().any(|a| a == "Mira Okafor"), "{authors:?}");
    assert!(!authors.iter().any(|a| a == "Mir"), "{authors:?}");
}

/// Line 386: a control that removes itself when pressed ('Show all N shelves', 'All N')
/// gives the focus to the first item that it showed. Return on "All 8" of the genres gives
/// the focus to the seventh genre.
#[test]
fn all_n_of_the_genres_gives_the_focus_to_the_first_genre_that_it_showed() {
    let mut cx = TestAppContext::single();
    let genres = [
        Genre::LiteraryFiction,
        Genre::HistoricalFiction,
        Genre::MysteryThriller,
        Genre::Romance,
        Genre::ScienceFiction,
        Genre::Fantasy,
        Genre::Poetry,
        Genre::History,
    ];
    let mut books = two();
    books.facets.genres = genres
        .iter()
        .enumerate()
        .map(|(at, g)| FacetValue {
            value: g.id().into(),
            count: (genres.len() - at) as u32,
        })
        .collect();
    let (view, vcx) = open_fake(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(
        key_to(vcx, "tab", 40, |_, n| n == "All 8"),
        "Tab reaches All 8: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    let now = focused(vcx);
    assert!(
        now.as_ref()
            .is_some_and(|(_, n)| n.starts_with(Genre::Poetry.label())),
        "{now:?}"
    );
}

/// Line 407: a popover over the page that has buttons (each form of the Highlight dialog)
/// takes Space for itself: no key of the page acts on the page behind it. Space on the
/// colour of the dialog and in the field of its note keeps the dialog and the spread.
#[test]
fn space_in_each_form_of_the_highlight_dialog_keeps_the_dialog_and_the_page() {
    let mut cx = TestAppContext::single();
    let highlight = placed(5, 19);
    let (view, vcx) = open_reader_with(&mut cx, two(), vec![highlight.clone()]);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    update_reader(&view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
    settle(vcx);
    let colour = focused(vcx);
    assert!(
        colour
            .as_ref()
            .is_some_and(|(r, _)| *r == Role::RadioButton),
        "the colour has the focus: {colour:?}"
    );
    press(vcx, "space");
    let (after, open) = read_reader(&view, vcx, |r| {
        (r.model.place.spread, r.model.marks.popover.is_some())
    });
    assert!(open, "Space on the colour closed the dialog");
    assert_eq!(after, spread, "Space on the colour turned the page");
    update_reader(&view, vcx, |r, window, cx| r.edit_note(window, cx));
    settle(vcx);
    let field = focused(vcx);
    assert!(
        field
            .as_ref()
            .is_some_and(|(r, _)| matches!(r, Role::TextInput | Role::MultilineTextInput)),
        "the note has the focus: {field:?}"
    );
    press(vcx, "space");
    let (after, open) = read_reader(&view, vcx, |r| {
        (r.model.place.spread, r.model.marks.popover.is_some())
    });
    assert!(open, "Space in the note closed the dialog");
    assert_eq!(after, spread, "Space in the note turned the page");
}

/// A backend whose books can be removed: the fake of `common` refuses a remove.
struct Removing {
    details: Mutex<Vec<BookDetail>>,
}

impl ryn_api::PartialBackend for Removing {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home library")])
    }
    fn list_books(&self, _: &LibraryId, _: &BookQuery) -> ApiResult<Vec<BookRow>> {
        Ok(self
            .details
            .lock()
            .unwrap()
            .iter()
            .map(|d| d.row.clone())
            .collect())
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        Ok(Facets {
            total: self.details.lock().unwrap().len() as u32,
            ..Facets::default()
        })
    }
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }
    fn book(&self, _: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        self.details
            .lock()
            .unwrap()
            .iter()
            .find(|d| d.row.id == book)
            .cloned()
            .ok_or_else(|| ApiError::not_found("no book"))
    }
    fn remove_book(&self, _: &LibraryId, book: BookId) -> ApiResult<()> {
        self.details.lock().unwrap().retain(|d| d.row.id != book);
        Ok(())
    }
}

/// Line 431: if the book of a sheet or an alert is gone ("Remove book"), the focus goes to
/// the books of the library. "Remove book" of the alert of the page of Middlemarch leaves
/// the page of the removed book for the library.
#[test]
fn remove_book_of_the_page_of_a_book_does_not_stay_on_the_gone_book() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend: Arc<dyn Backend> = Arc::new(Removing {
        details: Mutex::new(vec![
            detail(row(1, "Middlemarch", &["George Eliot"])),
            detail(row(2, "Persuasion", &["Jane Austen"])),
        ]),
    });
    let (view, vcx) = cx.add_window_view(move |window, cx| LibraryWindow::new(backend, window, cx));
    vcx.simulate_resize(size(px(1280.), px(800.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Book);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    press(vcx, "end");
    assert!(
        focused(vcx).is_some_and(|(r, n)| r == Role::MenuItem && n.starts_with("Remove")),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    assert_eq!(focused(vcx), Some((Role::Button, "Remove book".to_owned())));
    press(vcx, "enter");
    settle(vcx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.screen),
        Screen::Library,
        "the page stays on the removed book"
    );
    let books = focused(vcx);
    assert!(
        books
            .as_ref()
            .is_some_and(|(_, n)| n.starts_with("Persuasion")),
        "the books have the focus: {books:?}"
    );
}

/// A Kobo with changes: the sidebar shows "Review changes", and its review has one change
/// of the progress of Middlemarch.
fn sync_fake() -> Fake {
    let mut fake = with_kobo(two());
    fake.sync = Some(SyncPreview {
        id: 1,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: vec![SyncRow {
            id: 1,
            book: BookId(1),
            book_title: "Middlemarch".into(),
            item: SyncItem::Field {
                field: SyncField::Progress,
                from: Some("18%".into()),
                to: "22%".into(),
            },
            target_newer: false,
            target_modified: None,
            moves_back: false,
            device_ahead: false,
        }],
        notes: vec![],
        left_out: vec![],
        left_out_rows: vec![],
        unread_highlights: vec![],
        notice: None,
    });
    fake
}

/// Line 493: a sheet that a button opens gives the focus back to that button on Cancel;
/// the app does not move the focus to another control before the sheet opens or as it
/// closes. Cancel of the review that "Review changes" opened.
#[test]
fn cancel_of_the_review_gives_the_focus_back_and_the_focus_goes_nowhere_else() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_fake(&mut cx, sync_fake());
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    assert!(
        key_to(vcx, "shift-tab", 12, |r, n| r == Role::Button
            && n == "Review changes"),
        "Shift-Tab reaches Review changes: {:?}",
        focused(vcx)
    );
    let button = focus_id(vcx).expect("the focus on Review changes");
    vcx.update(|window, _| window.a11y_take_focus_moves());
    press(vcx, "enter");
    let opening = vcx.update(|window, _| window.a11y_take_focus_moves());
    let nodes = tree(vcx);
    let dialog = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Dialog)
        .map(|(id, _)| *id)
        .expect("the review");
    let in_sheet = inside(&nodes, dialog);
    let outside: Vec<String> = opening
        .iter()
        .filter(|id| !in_sheet.contains(id))
        .map(|id| format!("{:?}", nodes.get(id).map(|n| (n.role(), name(&nodes, n)))))
        .collect();
    assert!(!opening.is_empty(), "the review takes the focus");
    assert!(outside.is_empty(), "the focus went to {outside:?}");
    assert!(
        key_to(vcx, "tab", 20, |r, n| r == Role::Button && n == "Cancel"),
        "Tab reaches Cancel: {:?}",
        focused(vcx)
    );
    vcx.update(|window, _| window.a11y_take_focus_moves());
    press(vcx, "enter");
    let closing = vcx.update(|window, _| window.a11y_take_focus_moves());
    let nodes = tree(vcx);
    assert!(
        !nodes.values().any(|n| n.role() == Role::Dialog),
        "Cancel closed the review"
    );
    assert_eq!(focus_id(vcx), Some(button), "{:?}", focused(vcx));
    let elsewhere: Vec<String> = closing
        .iter()
        .filter(|id| **id != button && nodes.contains_key(id))
        .map(|id| format!("{:?}", nodes.get(id).map(|n| (n.role(), name(&nodes, n)))))
        .collect();
    assert!(elsewhere.is_empty(), "the focus went to {elsewhere:?}");
}

/// The page of Middlemarch on its Highlights tab, with two highlights.
fn open_highlights_tab(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    let mut later = highlight("gulls", "Chapter 1");
    later.text = "However, Dorothea was crying.".into();
    later.color = HighlightColor::Pink;
    book.annotations = vec![highlight("tea", "Chapter 1"), later];
    book.row.highlights = 2;
    let mut fake = Fake::new(vec![book]);
    fake.stored_highlights = true;
    let (view, vcx) = open_fake(cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    settle(vcx);
    (view, vcx)
}

/// Line 569: a menu button of a highlight row ("Colour: Yellow") names its highlight and
/// says whether its menu is open.
#[test]
fn the_colour_button_of_a_highlight_row_names_its_highlight_and_says_open() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlights_tab(&mut cx);
    assert!(
        key_to(vcx, "tab", 40, |r, n| r == Role::Button
            && n.starts_with("Colour: Yellow")),
        "Tab reaches the colour of the first highlight: {:?}",
        focused(vcx)
    );
    let button = focused_node(vcx).expect("the colour button");
    let words = button.label().unwrap_or_default().to_owned();
    assert!(words.contains("If we had a keen vision"), "{words:?}");
    assert_eq!(button.is_expanded(), Some(false));
    let id = focus_id(vcx).expect("the focus");
    press(vcx, "enter");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, Some(Menu::HighlightColour(0)))
    });
    let nodes = tree(vcx);
    assert_eq!(nodes.get(&id).and_then(|n| n.is_expanded()), Some(true));
}

/// Line 569: a menu button of a highlight row names its count and says whether its menu
/// is open. Export of the Highlights tab says "Export 2 highlights", as its menu does.
#[test]
fn the_export_button_of_the_highlights_tab_names_its_count_and_says_open() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlights_tab(&mut cx);
    assert!(
        key_to(vcx, "tab", 40, |r, n| r == Role::Button
            && n.starts_with("Export")),
        "Tab reaches Export: {:?}",
        focused(vcx)
    );
    let button = focused_node(vcx).expect("the Export button");
    assert_eq!(button.label(), Some("Export 2 highlights"));
    assert_eq!(button.is_expanded(), Some(false));
    let id = focus_id(vcx).expect("the focus");
    press(vcx, "enter");
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, Some(Menu::NotebookExport))
    });
    let nodes = tree(vcx);
    assert_eq!(nodes.get(&id).and_then(|n| n.is_expanded()), Some(true));
}

/// Line 571: from the search, Review changes is three Shift+Tab away: Settings, "…" of the
/// device card, Review changes.
#[test]
fn three_shift_tabs_from_the_search_reach_review_changes_through_settings() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_fake(&mut cx, sync_fake());
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    let search = focused(vcx);
    assert!(
        search
            .as_ref()
            .is_some_and(|(r, _)| matches!(r, Role::TextInput | Role::SearchInput)),
        "the search has the focus: {search:?}"
    );
    let mut stops = Vec::new();
    for _ in 0..3 {
        press(vcx, "shift-tab");
        stops.push(focused(vcx).map(|(_, n)| n).unwrap_or_default());
    }
    assert_eq!(
        stops,
        ["Settings", "More for Kobo Clara 2E", "Review changes"]
    );
}

fn device_book(title: &str, author: &str, path: &str) -> DeviceBookInfo {
    DeviceBookInfo {
        title: title.into(),
        author: Some(author.into()),
        path: path.into(),
        on_card: false,
        percent_read: None,
        in_device_database: true,
        size: Some(2_000_000),
    }
}

/// Line 335 and line 364: End goes to the last item of a list of rows, and the text of a row
/// is one label with the drawn texts hidden. End in the books that only the device has
/// goes to the last book, and no row holds a drawn text.
#[test]
fn end_in_the_books_only_on_the_device_goes_to_the_last_and_the_rows_hide_their_texts() {
    let mut cx = TestAppContext::single();
    let mut fake = with_kobo(two());
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![
            device_book(
                "Sunrise on the Reaping",
                "Suzanne Collins",
                "Sunrise.kepub.epub",
            ),
            device_book("Meditations", "Marcus Aurelius", "Meditations.epub"),
            device_book("Walden", "Henry David Thoreau", "Walden.epub"),
        ],
        registered: None,
        not_yet_added: 0,
    });
    let (view, vcx) = open_fake(&mut cx, fake);
    update(&view, vcx, |v, window, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
        v.focus_sync_screen(window);
    });
    assert!(
        key_to(vcx, "tab", 12, |r, n| r == Role::Button && n == "Show"),
        "Tab reaches Show: {:?}",
        focused(vcx)
    );
    press(vcx, "enter");
    press(vcx, "tab");
    let first = focused(vcx);
    assert!(
        first
            .as_ref()
            .is_some_and(|(r, n)| *r == Role::ListItem && n.starts_with("Sunrise")),
        "{first:?}"
    );
    press(vcx, "end");
    let last = focused(vcx);
    assert!(
        last.as_ref()
            .is_some_and(|(r, n)| *r == Role::ListItem && n.starts_with("Walden")),
        "End goes to the last book: {last:?}"
    );
    let nodes = tree(vcx);
    let list = nodes
        .iter()
        .find(|(_, n)| {
            n.role() == Role::List && n.label() == Some("Books that are not in this library")
        })
        .map(|(id, _)| *id)
        .expect("the list of the books");
    let rows: Vec<NodeId> = inside(&nodes, list)
        .into_iter()
        .filter(|id| nodes.get(id).is_some_and(|n| n.role() == Role::ListItem))
        .collect();
    assert_eq!(rows.len(), 3);
    for row in rows {
        let texts: Vec<String> = inside(&nodes, row)
            .iter()
            .filter_map(|id| nodes.get(id))
            .filter(|n| n.role() == Role::Label)
            .map(|n| name(&nodes, n))
            .collect();
        let row_name = nodes.get(&row).map(|n| name(&nodes, n));
        assert!(texts.is_empty(), "{row_name:?} holds {texts:?}");
    }
}

/// The reader of a long chapter of Middlemarch with a bookmark in the middle of the
/// chapter, where its second entry of the contents starts. The chapter is laid out in
/// full.
fn open_marked(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext, u32) {
    let chapter = chapter(PROSE, 40, vec![]);
    let middle = chapter.length / 2;
    let mut book = reader_book("Middlemarch", &chapter, 3);
    if let Some(entry) = book.toc.get_mut(1) {
        entry.offset = middle;
    }
    book.bookmarks = vec![Bookmark {
        id: "mid".into(),
        position: ReadingPosition {
            chapter: "c.xhtml".into(),
            offset: middle,
        },
        title: Some("Chapter 1".into()),
        text: "Some discouragement".into(),
        created: Timestamp::now(),
    }];
    let mut backend = two();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out(&view, vcx);
    (view, vcx, middle)
}

/// Draws until the chapter is laid out in full.
fn lay_out(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    for _ in 0..20_000 {
        if read_reader(view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            settle(vcx);
            return;
        }
        vcx.executor().advance_clock(Duration::from_millis(4));
        vcx.run_until_parked();
    }
    panic!("the chapter is not laid out");
}

/// The caret of the page: the caret of the screen reader of the model (a chapter and an
/// offset), the words of the run that holds the caret of the document, and the place of
/// the caret in that run.
#[derive(Debug, PartialEq)]
struct PageCaret {
    model: Option<(u32, u32)>,
    run: Option<(String, usize)>,
}

/// The caret of the page now.
fn page_caret(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> PageCaret {
    let model = read_reader(view, vcx, |r| r.model.place.a11y_caret);
    let nodes = tree(vcx);
    let run = nodes
        .values()
        .find(|n| n.role() == Role::Document && n.text_selection().is_some())
        .and_then(|n| n.text_selection().copied())
        .and_then(|s| {
            let run = nodes.get(&s.focus.node)?;
            Some((run.value()?.to_owned(), s.focus.character_index))
        });
    PageCaret { model, run }
}

/// Opens the contents panel on `tab` and presses Tab to the row whose name starts with
/// `start`, then jumps with `jump` in one frame. The page has the focus in that frame.
fn jump_from_row(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    tab: ryn_ui::reader::bookmarks::ContentsTab,
    start: &str,
    jump: impl FnOnce(&mut ReaderView, &mut gpui::Context<ReaderView>),
) {
    update_reader(view, vcx, |r, _, cx| {
        r.toggle_contents(cx);
        r.show_contents_tab(tab, cx);
    });
    settle(vcx);
    assert!(
        key_to(vcx, "tab", 40, |r, n| r == Role::Button
            && n.starts_with(start)),
        "Tab reaches {start}: {:?}",
        focused(vcx)
    );
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    vcx.update(|window, cx| {
        reader.update(cx, jump);
        window.refresh();
        let _ = window.draw(cx);
    });
    assert_eq!(
        focused(vcx).map(|(role, _)| role),
        Some(Role::Document),
        "the page has the focus in the frame of the jump from {start}"
    );
    lay_out(view, vcx);
}

/// Line 532 and line 178: a jump from the contents panel (a chapter or a bookmark) gives
/// the focus to the page in the frame of the jump, and the caret of the document is at the
/// start of the spread after a jump. A bookmark and the chapter that start at the same
/// place put the same caret.
#[test]
fn a_jump_from_a_bookmark_row_puts_the_caret_as_a_jump_from_a_chapter() {
    use ryn_ui::reader::bookmarks::ContentsTab;
    let mut cx = TestAppContext::single();
    let (view, vcx, middle) = open_marked(&mut cx);
    jump_from_row(&view, vcx, ContentsTab::Contents, "Chapter 2", |r, cx| {
        r.open_entry(1, cx)
    });
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    let from_chapter = page_caret(&view, vcx);
    assert!(from_chapter.run.is_some(), "the page has a caret");
    update_reader(&view, vcx, |r, _, cx| r.go_to(0, 0, cx));
    lay_out(&view, vcx);
    assert_ne!(
        read_reader(&view, vcx, |r| r.model.place.spread),
        spread,
        "the reader went back to the start"
    );
    jump_from_row(
        &view,
        vcx,
        ContentsTab::Bookmarks,
        "Chapter 1, ",
        |r, cx| r.open_bookmark("mid", cx),
    );
    assert_eq!(read_reader(&view, vcx, |r| r.model.place.spread), spread);
    let from_bookmark = page_caret(&view, vcx);
    assert_eq!(
        from_bookmark, from_chapter,
        "the jumps to offset {middle} put different carets"
    );
}
