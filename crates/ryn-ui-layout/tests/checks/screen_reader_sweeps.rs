use crate::common;
use crate::common::smart_shelves::short_reads;
use crate::common::speech_of_a_word::with_two_readings;
use crate::settings_other_devices::with_request;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::{Action, Node, NodeId, Role};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::reader::ReaderView;
use ryn_ui::window::{LibraryWindow, Menu, MenuSpot};
use ryn_view::settings::state::Tab;
use ryn_view::smart::SmartForm;
use ryn_view::state::{BookTab, Screen};

fn focus_id(vcx: &mut VisualTestContext) -> Option<NodeId> {
    vcx.update(|window, _| window.a11y_focus())
}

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

/// Also finds a name that a person does not expect: the name of a menu is that of its button.
fn other_menu_name(vcx: &mut VisualTestContext, at: &str, right: &str) -> Option<String> {
    let names = names_of_role(vcx, Role::Menu);
    (names != [right]).then(|| format!("{at}: {names:?}, not {right:?}"))
}

fn sweep_window_menus(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    menus: &[(&str, Menu)],
) -> Vec<String> {
    let mut found = Vec::new();
    for (at, menu) in menus {
        update(view, vcx, |v, _, cx| v.toggle_menu(*menu, cx));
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

fn with_kobo(mut fake: Fake) -> Fake {
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    fake.counts = Some(counts());
    fake
}

#[test]
fn every_menu_of_the_library_has_a_name() {
    let mut found = Vec::new();
    let mut cx = TestAppContext::single();
    let mut books = with_kobo(two_books_counted());
    books.libraries = vec![library("home", "Home library"), library("work", "Work")];
    let (view, vcx) = open_with(&mut cx, books);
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
        move_to(vcx, "tab", 60, |_, n| n.starts_with("Middlemarch")),
        "Tab reaches Middlemarch"
    );
    press(vcx, "shift-f10");
    found.extend(unnamed_menus(vcx, "the menu key on a book of the library"));
    press(vcx, "escape");
    update(&view, vcx, |v, _, cx| {
        v.open_book_menu(BookId(2), MenuSpot::Pointer(400, 300), cx)
    });
    found.extend(unnamed_menus(vcx, "a right click on a book of the library"));
    update(&view, vcx, |v, _, cx| v.close_menu(cx));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn every_menu_of_the_selection_bar_has_a_name() {
    let mut found = Vec::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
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
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn every_menu_of_the_sheet_smart_shelf_has_the_name_of_its_button() {
    let mut found = Vec::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(4)));
    let form = SmartForm::with("Soon", short_reads().rules);
    update(&view, vcx, |v, _, cx| v.open_smart_form(form, cx));
    for (menu, right) in [
        (Menu::SmartMatch, "Books that match all of these rules"),
        (Menu::SmartField(0), "Rule 1, field: Status"),
        (Menu::SmartCondition(0), "Rule 1, condition: is"),
        (Menu::SmartValue(0), "Rule 1, value: To read"),
    ] {
        update(&view, vcx, |v, _, cx| v.toggle_menu(menu, cx));
        found.extend(other_menu_name(vcx, &format!("{menu:?}"), right));
        update(&view, vcx, |v, _, cx| v.close_menu(cx));
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_menu_of_the_sheet_merge_has_the_name_of_its_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(numbered_books(4)));
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        v.open_merge(cx);
    });
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::MergeCover, cx));
    let found = other_menu_name(vcx, "the cover of a merge", "Change cover");
    assert_eq!(found, None);
}

fn highlighted_on_a_shelf() -> Fake {
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.row.highlights = 1;
    book.annotations = vec![highlight("tea", "Chapter 1")];
    let mut books = Fake::new(vec![book]);
    books.facets.shelves = vec![FacetValue {
        value: "Victorian".into(),
        count: 1,
    }];
    books
}

#[test]
fn every_menu_of_a_book_has_a_name() {
    let mut found = Vec::new();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, highlighted_on_a_shelf());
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
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_menu_of_the_notebook_has_a_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, highlighted_on_a_shelf());
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(1), cx));
    let found = sweep_window_menus(
        &view,
        vcx,
        &[("Export of the Notebook", Menu::NotebookExport)],
    );
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn every_menu_of_edit_details_has_a_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, highlighted_on_a_shelf());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    update(&view, vcx, |v, window, cx| v.toggle_edit_more(window, cx));
    let found = sweep_window_menus(
        &view,
        vcx,
        &[
            ("Language of Edit details", Menu::Language),
            ("Add identifier of Edit details", Menu::AddIdentifier),
        ],
    );
    assert!(found.is_empty(), "{found:#?}");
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
        min_words: 0,
    }
}

fn placed(start: u32, end: u32) -> PlacedHighlight {
    PlacedHighlight {
        id: "h".into(),
        start,
        end,
        color: HighlightColor::Yellow,
        note: None,
    }
}

#[test]
fn every_menu_of_the_reader_has_a_name() {
    let mut cx = TestAppContext::single();
    let mut backend = two_books_counted();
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
    let (view, vcx) = open_short_with_highlights(&mut cx, backend, vec![placed(5, 19)]);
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
    found.extend(unnamed_menus(vcx, "Page turn of the panel Text"));
    update_reader(&view, vcx, |r, _, cx| {
        r.panels.turn_menu = false;
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx);
    });
    update_reader(&view, vcx, |r, _, cx| r.toggle_highlights(cx));
    update_reader(&view, vcx, |r, _, cx| {
        r.panels.highlights.export_menu = true;
        cx.notify();
    });
    found.extend(unnamed_menus(vcx, "Export of the tab Highlights"));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_menu_of_the_dictionaries_of_look_up_has_the_name_of_its_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_short_with_highlights(&mut cx, with_two_readings(), Vec::new());
    vcx.update(|window, _| window.set_a11y_forced(true));
    update_reader(&view, vcx, |r, _, cx| r.look_up_at(0, cx));
    update_reader(&view, vcx, |r, _, cx| r.toggle_dictionaries(cx));
    let found = other_menu_name(vcx, "Look Up", "Open English WordNet");
    assert_eq!(found, None);
}

#[test]
fn the_menus_of_the_network_and_of_the_3d_space_have_the_name_of_their_button() {
    use ryn_ui::settings::SettingsMenu;
    let home = SettingsMenu::Library3dTier(LibraryId("home".into()));
    let mut found = Vec::new();
    for (tab, menu, right) in [
        (Tab::Devices, SettingsMenu::ListenAddress, "Network"),
        (
            Tab::Library3d,
            home,
            "3D space of Home library: Automatic · Reading nook",
        ),
    ] {
        let mut cx = TestAppContext::single();
        let mut books = with_request();
        books.libraries = vec![library("home", "Home library")];
        let (view, vcx) = open_settings(&mut cx, books, tab);
        view.update_in(vcx, |v, _, cx| v.toggle_menu(menu, cx));
        settle(vcx);
        found.extend(other_menu_name(vcx, &format!("{tab:?}"), right));
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn every_menu_of_settings_has_a_name() {
    use ryn_ui::settings::SettingsMenu;
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, two_books_counted(), Tab::Reading);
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

#[test]
fn every_progress_bar_has_a_name() {
    let mut found = Vec::new();
    {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_with(&mut cx, two_books_counted());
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
        let mut backend = two_books_counted();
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
        let (_view, vcx) = open_settings(&mut cx, backend, Tab::Reading);
        found.extend(unnamed_bars(vcx, "the download of a dictionary"));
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

#[test]
fn no_description_of_the_library_is_as_like_its_name_as_orca_drops_it() {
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
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    found.extend(alike_descriptions(vcx, "the library", &mut checked));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    found.extend(alike_descriptions(vcx, "the page of a book", &mut checked));
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Details, window, cx)
    });
    found.extend(alike_descriptions(vcx, "the tab Details", &mut checked));
    assert!(checked > 10, "only {checked} descriptions checked");
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn no_description_of_the_reader_is_as_like_its_name_as_orca_drops_it() {
    let mut found = Vec::new();
    let mut checked = 0;
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_short_with_highlights(&mut cx, two_books_counted(), Vec::new());
    found.extend(alike_descriptions(vcx, "the reader", &mut checked));
    assert!(checked > 2, "only {checked} descriptions checked");
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn no_description_of_settings_is_as_like_its_name_as_orca_drops_it() {
    let mut found = Vec::new();
    let mut checked = 0;
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, two_books_counted(), Tab::ALL[0]);
    for tab in Tab::ALL {
        view.update_in(vcx, |v, window, cx| v.show_tab(tab, window, cx));
        settle(vcx);
        let at = format!("Settings, {}", tab.label());
        found.extend(alike_descriptions(vcx, &at, &mut checked));
    }
    assert!(checked > 5, "only {checked} descriptions checked");
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn clear_of_the_selection_bar_says_selection_cleared() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    assert!(
        move_to(vcx, "tab", 60, |r, n| r == Role::Button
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

fn open_edit(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut books = two_books_counted();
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
    let (view, vcx) = open_with(cx, books);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    (view, vcx)
}

fn form_authors(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(vcx, |v, _| {
        v.edit_form()
            .and_then(|f| f.names(&ryn_view::edit::Field::Authors))
            .map(<[String]>::to_vec)
            .unwrap_or_default()
    })
}

#[test]
fn shift_tab_out_of_add_author_adds_the_typed_name_and_leaves_the_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_edit(&mut cx);
    assert!(
        move_to(vcx, "tab", 30, |r, n| r == Role::TextInput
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
    let mut books = two_books_counted();
    books.facets.genres = genres
        .iter()
        .enumerate()
        .map(|(at, g)| FacetValue {
            value: g.id().into(),
            count: (genres.len() - at) as u32,
        })
        .collect();
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(
        move_to(vcx, "tab", 40, |_, n| n == "All 8"),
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

#[test]
fn space_in_each_form_of_the_highlight_dialog_keeps_the_dialog_and_the_page() {
    let mut cx = TestAppContext::single();
    let highlight = placed(5, 19);
    let (view, vcx) =
        open_short_with_highlights(&mut cx, two_books_counted(), vec![highlight.clone()]);
    let spread = read_reader(&view, vcx, |r| r.model.place.spread);
    update_reader(&view, vcx, |r, _, cx| r.open_highlight(&highlight, cx));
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

fn sync_fake() -> Fake {
    let mut fake = with_kobo(two_books_counted());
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
        placed_highlights: 0,
        notice: None,
    });
    fake
}

#[test]
fn cancel_of_the_review_gives_the_focus_back_and_the_focus_goes_nowhere_else() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, sync_fake());
    update(&view, vcx, |v, _, cx| v.load_device_contents(cx));
    assert!(
        move_to(vcx, "shift-tab", 12, |r, n| r == Role::Button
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
        move_to(vcx, "tab", 20, |r, n| r == Role::Button && n == "Cancel"),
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

fn open_highlights_tab(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    let mut later = highlight("gulls", "Chapter 1");
    later.text = "However, Dorothea was crying.".into();
    later.color = HighlightColor::Pink;
    book.annotations = vec![highlight("tea", "Chapter 1"), later];
    book.row.highlights = 2;
    let mut fake = Fake::new(vec![book]);
    fake.stored_highlights = true;
    let (view, vcx) = open_with(cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    (view, vcx)
}

#[test]
fn the_colour_button_of_a_highlight_row_names_its_highlight_and_says_open() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlights_tab(&mut cx);
    assert!(
        move_to(vcx, "tab", 40, |r, n| r == Role::Button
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

#[test]
fn the_export_button_of_the_highlights_tab_names_its_count_and_says_open() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_highlights_tab(&mut cx);
    assert!(
        move_to(vcx, "tab", 40, |r, n| r == Role::Button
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

#[test]
fn three_shift_tabs_from_the_search_reach_review_changes_through_settings() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, sync_fake());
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

#[test]
fn end_in_the_books_only_on_the_device_goes_to_the_last_and_the_rows_hide_their_texts() {
    let mut cx = TestAppContext::single();
    let mut fake = with_kobo(two_books_counted());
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
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, window, cx| {
        v.go(Screen::Sync, cx);
        v.load_device_contents(cx);
        v.focus_sync_screen(window);
    });
    assert!(
        move_to(vcx, "tab", 12, |r, n| r == Role::Button && n == "Show"),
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

fn open_marked(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext, u32) {
    let chapter = chapter(PROSE, PARAGRAPHS, vec![]);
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
    let mut backend = two_books_counted();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader_a11y(cx, backend, book, chapter, 1280., 800.);
    lay_out(&view, vcx);
    (view, vcx, middle)
}

#[derive(Debug, PartialEq)]
struct PageCaret {
    model: Option<(u32, u32)>,
    run: Option<(String, usize)>,
}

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
    assert!(
        move_to(vcx, "tab", 40, |r, n| r == Role::Button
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
