use crate::common;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::actions::LibrariesReply;
use ryn_view::settings::state::{Editing, Tab};

#[test]
fn long_names_stay_left_of_the_buttons() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    backend.libraries = vec![
        library(
            "home",
            "Library 1 of the family, imported from the old Mac in October of 2026",
        ),
        library("kids", "Kids"),
    ];
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(backend);
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Libraries, window, cx)
    });
    vcx.simulate_resize(size(px(880.), px(900.)));
    settle(vcx);
    let name = bounds(vcx, "library-name-0");
    let rename = bounds(vcx, "library-rename-0");
    assert!(name.right() <= rename.left(), "{name:?} reaches {rename:?}");
    assert!(f(name.size.height) < 2. * 18., "one line: {name:?}");
}

#[test]
fn libraries_shows_no_space_and_no_reading_service() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    backend.libraries = vec![library("home", "Home library")];
    backend.services = vec![ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: true,
        unreadable: false,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Configured,
    }];
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(backend);
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Libraries, window, cx)
    });
    vcx.simulate_resize(size(px(880.), px(900.)));
    settle(vcx);
    assert!(vcx.debug_bounds("library-name-0").is_some());
    assert!(vcx.debug_bounds("service-line-0").is_none());
    assert!(vcx.debug_bounds("service-disconnect-0").is_none());
    assert!(vcx.debug_bounds("library3d-tier-0").is_none());
}

#[test]
fn the_note_open_now_wraps_and_never_cuts_the_name() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    backend.libraries = vec![library("home", "Home library"), library("kids", "Kids")];
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
        ryn_ui::shared::publish(
            ryn_ui::shared::Change::CurrentLibrary(Some(LibraryId("home".into()))),
            cx,
        );
    });
    let backend = Arc::new(backend);
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Libraries, window, cx)
    });
    vcx.simulate_resize(size(px(880.), px(900.)));
    settle(vcx);
    let name = bounds(vcx, "library-name-text-0");
    let note = bounds(vcx, "library-open-now-0");
    let line = bounds(vcx, "library-name-0");
    assert!(f(name.size.width) >= 97., "the whole name: {name:?}");
    assert!(
        f(note.top()) >= f(name.bottom()) || f(note.left()) >= f(name.right()),
        "{note:?} over {name:?}"
    );
    assert!(note.right() <= line.right(), "{note:?} leaves {line:?}");
}

/// 840 px wide, not 780 px: the characters of the test text system are wider than in a font, and at
/// 780 px the buttons go under the text.
#[test]
fn the_line_of_a_compaction_wraps_inside_its_column() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    backend.libraries = vec![
        library("home", "Home library"),
        library("archive", "Fiction archive"),
    ];
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(backend);
    let (view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Libraries, window, cx)
    });
    vcx.simulate_resize(size(px(840.), px(900.)));
    settle(vcx);
    view.update_in(vcx, |view, _, cx| {
        view.state.jobs = vec![Job {
            id: JobId(1),
            kind: JobKind::Compact,
            library: LibraryId("archive".into()),
            state: JobState::Running,
            done: 0,
            total: 0,
            percent: 40,
            current: None,
            step: None,
            seconds_left: None,
            message: None,
            warnings: Vec::new(),
            problem_books: 0,
            device: None,
        }];
        cx.notify();
    });
    settle(vcx);
    let label = bounds(vcx, "library-progress-label-1");
    let rename = bounds(vcx, "library-rename-1");
    assert!(
        label.right() <= rename.left(),
        "{label:?} reaches {rename:?}"
    );
    let line = 0.6 * 12.5 * 19.;
    assert!(f(label.size.width) < line, "one line: {label:?}");
    assert!(f(label.size.height) >= 2. * 17., "two lines: {label:?}");
    let word = 0.6 * 12.5 * 7.;
    assert!(f(label.size.width) >= word - 0.5, "a word cut: {label:?}");
    let bar = bounds(vcx, "progress-line-bar");
    assert!(f(bar.size.width) <= 72., "{bar:?}");
    assert_eq!(f(label.left()) - f(bar.right()), 8., "{bar:?} {label:?}");
    if f(bar.size.width) < 72. && f(label.size.width) > word + 0.5 {
        let (bar_share, label_share) = (
            (72. - f(bar.size.width)) / 72.,
            (line - f(label.size.width)) / line,
        );
        assert!(
            (bar_share - label_share).abs() < 0.02,
            "{bar:?} and {label:?} shrink by {bar_share} and {label_share}"
        );
    }
}

#[test]
fn open_from_settings_says_the_library_that_the_window_shows() {
    let mut cx = TestAppContext::single();
    let mut books = Fake::new(Vec::new());
    books.libraries = vec![library("home", "My library"), library("comics", "Comics")];
    let (view, vcx) = open(&mut cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let words = "The window now shows Comics, No books yet.";
    assert!(!said(vcx).iter().any(|s| s.contains(words)));
    vcx.deactivate_window();
    vcx.update(|_, cx| {
        ryn_ui::shared::publish(
            ryn_ui::shared::Change::OpenLibrary(LibraryId("comics".into())),
            cx,
        )
    });
    settle(vcx);
    assert!(vcx.update(|window, _| window.is_window_active()));
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.library.current.clone()),
        Some(LibraryId("comics".into()))
    );
    let heard = said(vcx);
    assert!(
        heard.iter().any(|s| s.contains(words)),
        "the library window says the library: {heard:?}"
    );
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("home".into()), cx)
    });
    let heard = said(vcx);
    assert!(!heard.iter().any(|s| s.contains(words)), "{heard:?}");
}

#[test]
fn open_on_a_library_row_shows_the_library_in_the_library_window() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let with_kids = || {
        let mut books = two_books_counted();
        books.libraries.push(library("kids", "Kids"));
        books
    };
    let library_backend = Arc::new(with_kids());
    let library_window =
        cx.add_window(move |window, cx| LibraryWindow::new(library_backend, window, cx));
    let mut lvcx = VisualTestContext::from_window(library_window.into(), &cx);
    lvcx.simulate_resize(size(px(1280.), px(800.)));
    settle(&mut lvcx);
    let settings_backend = Arc::new(with_kids());
    let settings_window = cx.add_window(move |window, cx| {
        SettingsWindow::new(settings_backend, Tab::Libraries, window, cx)
    });
    let mut svcx = VisualTestContext::from_window(settings_window.into(), &cx);
    svcx.simulate_resize(size(px(880.), px(1000.)));
    svcx.update(|window, _| window.set_a11y_forced(true));
    settle(&mut svcx);
    settle(&mut lvcx);
    settle(&mut svcx);

    let names = buttons(&mut svcx);
    assert!(names.iter().any(|b| b == "Open Kids"), "{names:?}");
    assert!(
        !names.iter().any(|b| b == "Open Home library"),
        "the open library has no Open: {names:?}"
    );

    lvcx.deactivate_window();
    let open = svcx
        .debug_bounds("library-open-1")
        .expect("the Open button of Kids");
    svcx.simulate_click(open.center(), gpui::Modifiers::none());
    settle(&mut svcx);
    settle(&mut lvcx);
    settle(&mut svcx);

    let view = library_window.root(&mut cx).expect("the library window");
    let current = lvcx.update(|_, cx| view.read(cx).state.library.current.clone());
    assert_eq!(current, Some(LibraryId("kids".into())));
    assert!(
        lvcx.update(|window, _| window.is_window_active()),
        "the library window came to the front"
    );
    let names = buttons(&mut svcx);
    assert!(names.iter().any(|b| b == "Open Home library"), "{names:?}");
    assert!(!names.iter().any(|b| b == "Open Kids"), "{names:?}");
}

#[test]
fn the_field_of_a_new_library_says_what_it_names_and_how_to_make_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    view.update_in(vcx, |v, window, cx| {
        v.edit_name(Editing::NewLibrary, "", window, cx)
    });
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Name of the new library".to_owned()))
    );
    let hint = focused_description_or_empty(vcx);
    assert!(hint.contains("Return"), "{hint:?}");
    view.update_in(vcx, |v, window, cx| {
        v.edit_name(
            Editing::Library(LibraryId("home".into())),
            "Home library",
            window,
            cx,
        )
    });
    settle(vcx);
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::TextInput));
    assert!(!focused_description_or_empty(vcx).contains("Return"));
}

#[test]
fn a_new_library_gives_the_focus_to_its_rename_button_in_the_frame_of_the_save() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    view.update_in(vcx, |v, window, cx| {
        v.edit_name(Editing::NewLibrary, "", window, cx)
    });
    settle(vcx);
    let create = {
        let nodes = tree(vcx);
        nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Button && name(&nodes, n) == "Create library…")
            .map(|(id, _)| *id)
            .expect("the button Create library…")
    };
    vcx.update(|window, _| {
        window.a11y_take_focus_moves();
    });
    vcx.update(|window, cx| {
        view.update(cx, |v, cx| v.save_name("Comics".into(), cx));
        window.refresh();
        let _ = window.draw(cx);
    });
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Rename Comics…".to_owned()))
    );
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    assert!(
        !moves.contains(&create),
        "the focus went to Create library… first: {moves:?}"
    );
}

#[test]
fn the_row_of_a_library_is_said_once() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    let nodes = tree(vcx);
    assert_eq!(times_said(&nodes, "0 books."), 1);
    let read = read_texts(&nodes, "0 books");
    assert_eq!(read.len(), 0, "{read:?}");
    let rename = description_of(&nodes, Role::Button, "Rename Home library…");
    assert_eq!(rename, "0 books.");
}

#[test]
fn the_row_of_a_library_with_nothing_to_compact_says_no_compact_line() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    let nodes = tree(vcx);
    assert_eq!(
        description_of(&nodes, Role::Button, "Rename Home library…"),
        "0 books."
    );
    assert_eq!(times_said(&nodes, "never freed"), 0);
    assert_eq!(times_said(&nodes, "Nothing to free"), 0);
}

#[test]
fn the_rename_button_of_a_new_library_keeps_its_description_after_the_load() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    view.update_in(vcx, |v, window, cx| {
        v.edit_name(Editing::NewLibrary, "", window, cx)
    });
    settle(vcx);
    vcx.update(|window, cx| {
        view.update(cx, |v, cx| v.save_name("Comics".into(), cx));
        window.refresh();
        let _ = window.draw(cx);
    });
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Rename Comics…".to_owned()))
    );
    let before = focused_description_or_empty(vcx);
    assert_eq!(before, "0 books.");
    let comics = library("comics", "Comics");
    let reply = LibrariesReply {
        libraries: vec![library("home", "Home library"), comics.clone()],
        stats: HashMap::from([(
            comics.id.clone(),
            LibraryStats {
                size_bytes: 1_024,
                ..LibraryStats::default()
            },
        )]),
        stats_unread: HashMap::new(),
        jobs: Some(Vec::new()),
        command_line: None,
        command_line_folders: None,
        unread: Vec::new(),
        version: None,
    };
    vcx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.state.apply_libraries(reply);
            cx.notify();
        });
        window.refresh();
        let _ = window.draw(cx);
    });
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Rename Comics…".to_owned()))
    );
    assert_eq!(focused_description_or_empty(vcx), before);
}

#[test]
fn the_buttons_of_a_library_say_its_name() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    let buttons = names_of(&tree(vcx), Role::Button);
    let folder = if ryn_api::system::MAC {
        "Show Home library in Finder"
    } else {
        "Show the folder of Home library"
    };
    for wanted in ["Rename Home library…", "Free space in Home library", folder] {
        assert!(
            buttons.iter().any(|b| b == wanted),
            "no {wanted} in {buttons:?}"
        );
    }
}

#[test]
fn the_delete_button_of_each_library_says_its_library() {
    let mut cx = TestAppContext::single();
    let mut backend = two_books_counted();
    backend.libraries.push(library("kids", "Kids"));
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Libraries);
    let buttons = names_of(&tree(vcx), Role::Button);
    for wanted in ["Delete Home library…", "Delete Kids…"] {
        assert!(
            buttons.iter().any(|b| b == wanted),
            "no {wanted} in {buttons:?}"
        );
    }
    assert!(!buttons.iter().any(|b| b == "Delete…"), "{buttons:?}");
}

#[test]
fn the_row_of_a_library_is_one_text_in_sentences() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    let nodes = tree(vcx);
    let read = read_texts(&nodes, "last freed");
    assert!(read.is_empty(), "{read:?}");
    let row = description_of(&nodes, Role::Button, "Rename Home library…");
    assert_eq!(row, "0 books.");
    assert!(!row.contains('·'), "{row:?}");
}

#[test]
fn return_in_the_name_of_a_library_gives_the_focus_to_its_rename_button() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    view.update_in(vcx, |v, window, cx| {
        v.edit_name(
            Editing::Library(LibraryId("home".into())),
            "Home library",
            window,
            cx,
        )
    });
    settle(vcx);
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::TextInput));
    press(vcx, "enter");
    assert_eq!(
        focused(vcx),
        Some((Role::Button, "Rename Home library…".to_owned()))
    );
}

#[test]
fn the_rename_button_of_a_library_says_its_row() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    let nodes = tree(vcx);
    let description = button_description(&nodes, "Rename Home library…");
    assert_eq!(description, "0 books.");
    let labels = read_texts(&nodes, "last freed");
    assert!(labels.is_empty(), "no label repeats the row: {labels:?}");
}

fn show_command_line(
    view: &Entity<SettingsWindow>,
    vcx: &mut VisualTestContext,
    folders: ApiResult<Vec<PathBuf>>,
) {
    let reply = LibrariesReply {
        libraries: vec![library("home", "Home library")],
        stats: HashMap::new(),
        stats_unread: HashMap::new(),
        jobs: Some(Vec::new()),
        command_line: Some(CommandLine {
            program: "/Applications/Readwyn.app/Contents/Helpers/readwyn-cli".into(),
            link: ryn_api::command_line::LINK.into(),
            state: CommandLineState::Missing,
            can_install: false,
        }),
        command_line_folders: Some(folders),
        unread: Vec::new(),
        version: None,
    };
    vcx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.state.apply_libraries(reply);
            cx.notify();
        });
        window.refresh();
        let _ = window.draw(cx);
    });
}

#[test]
fn a_double_click_on_the_remove_of_a_folder_removes_only_that_folder() {
    let mut cx = TestAppContext::single();
    let folders = ["/Books/Comics", "/Books/Novels", "/Books/Poems"].map(PathBuf::from);
    let fake = middlemarch();
    let kept = fake.command_line_folders.clone();
    *kept.lock().unwrap() = folders.to_vec();
    let (view, vcx) = open_settings(&mut cx, fake, Tab::Libraries);
    show_command_line(&view, vcx, Ok(folders.to_vec()));
    let at = bounds(vcx, "command-line-remove-0").center();
    double_click_at(vcx, at);
    assert_eq!(*kept.lock().unwrap(), folders[1..]);
}

#[test]
fn folder_access_that_does_not_parse_shows_reset_in_place_of_the_list() {
    use ryn_view::settings::state::Confirm;
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    let message = ryn_text::text!("core-file-unreadable", what = "access");
    let error = ApiError::new(ErrorKind::Io, message.clone()).marked(ErrorMark::FileDoesNotParse);
    show_command_line(&view, vcx, Err(error));
    let nodes = tree(vcx);
    assert_eq!(times_said(&nodes, &message), 1);
    let add = vcx.debug_bounds("command-line-add-folder");
    assert!(add.is_none(), "{add:?}");
    let reset = bounds(vcx, "reset-folder-access");
    vcx.simulate_click(reset.center(), gpui::Modifiers::none());
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.confirm.clone()),
        Some(Confirm::ResetFile {
            file: DamagedFile::FolderAccess
        })
    );
}

#[test]
fn a_library_that_does_not_read_shows_its_message_under_the_list() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    let named = ryn_text::text!("core-library-unread", name = "Comics");
    let nameless = ryn_text::text!("core-library-unread-nameless").to_owned();
    let reply = LibrariesReply {
        libraries: vec![library("home", "Home library")],
        stats: HashMap::new(),
        stats_unread: HashMap::new(),
        jobs: Some(Vec::new()),
        command_line: None,
        command_line_folders: None,
        unread: vec![named.clone(), nameless.clone()],
        version: None,
    };
    vcx.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.state.apply_libraries(reply);
            cx.notify();
        });
        window.refresh();
        let _ = window.draw(cx);
    });
    let nodes = tree(vcx);
    assert_eq!(times_said(&nodes, &named), 1);
    assert_eq!(times_said(&nodes, &nameless), 1);
    let message = bounds(vcx, "unread-library");
    let row = find_in(&nodes, Role::Button, "Rename Home library");
    assert!(row.is_some(), "the library that reads shows");
    assert!(message.size.height > px(0.), "{message:?}");
}

struct NewerLibrary;

impl PartialBackend for NewerLibrary {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("home", "Home"), library("comics", "Comics")])
    }
    fn library_stats(&self, library: &LibraryId) -> ApiResult<LibraryStats> {
        if library.0 == "comics" {
            return Err(ApiError::other(ryn_text::text!("core-library-newer")));
        }
        Ok(LibraryStats {
            books: 3,
            ..LibraryStats::default()
        })
    }
}

#[test]
fn the_row_of_a_library_that_does_not_open_says_why() {
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let (_view, vcx) = cx.add_window_view(|window, cx| {
        SettingsWindow::new(Arc::new(NewerLibrary), Tab::Libraries, window, cx)
    });
    vcx.simulate_resize(size(px(880.), px(900.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    assert!(button_description(&nodes, "Rename Home…").starts_with("3 books"));
    assert_eq!(
        button_description(&nodes, "Rename Comics…"),
        ryn_text::text!("core-library-newer")
    );
    assert!(vcx.debug_bounds("library-unread-0").is_none());
    assert!(vcx.debug_bounds("library-unread-1").is_some());
}

struct SharedList(Mutex<Vec<LibraryInfo>>);

impl SharedList {
    fn order(&self) -> Vec<String> {
        let libraries = self.0.lock().unwrap();
        libraries.iter().map(|l| l.id.0.clone()).collect()
    }

    fn put(&self, ids: &[&str]) {
        let place = |l: &LibraryInfo| ids.iter().position(|id| *id == l.id.0);
        self.0.lock().unwrap().sort_by_key(place);
    }
}

impl PartialBackend for SharedList {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(Connection::this_mac("This Mac"))
    }
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn version(&self, _: Option<&LibraryId>) -> ApiResult<u64> {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        self.order().hash(&mut hasher);
        Ok(hasher.finish())
    }
    fn set_library_order(&self, libraries: &[LibraryId]) -> ApiResult<()> {
        let ids: Vec<&str> = libraries.iter().map(|id| id.0.as_str()).collect();
        self.put(&ids);
        Ok(())
    }
}

fn open_shared_list(
    cx: &mut TestAppContext,
    tab: Tab,
) -> (
    Arc<SharedList>,
    Entity<SettingsWindow>,
    &mut VisualTestContext,
) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let server = Arc::new(SharedList(Mutex::new(vec![
        library("home", "Home"),
        library("kids", "Kids"),
        library("comics", "Comics"),
    ])));
    let backend = server.clone();
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(backend, tab, window, cx));
    vcx.simulate_resize(size(px(880.), px(900.)));
    settle(vcx);
    (server, view, vcx)
}

fn wait_for_a_check(vcx: &mut VisualTestContext) {
    for _ in 0..8 {
        vcx.executor().advance_clock(Duration::from_millis(500));
        vcx.run_until_parked();
    }
    settle(vcx);
}

#[test]
fn the_libraries_of_settings_follow_the_order_of_another_device() {
    for tab in [Tab::Libraries, Tab::Library3d] {
        let mut cx = TestAppContext::single();
        let (server, view, vcx) = open_shared_list(&mut cx, tab);
        server.put(&["comics", "home", "kids"]);
        wait_for_a_check(vcx);
        let shown: Vec<String> = view.read_with(vcx, |v, _| {
            v.state.libraries.iter().map(|l| l.id.0.clone()).collect()
        });
        assert_eq!(shown, ["comics", "home", "kids"], "{tab:?}");
    }
}

#[test]
fn a_drag_keeps_the_order_that_another_device_set_meanwhile() {
    let mut cx = TestAppContext::single();
    let (server, _view, vcx) = open_shared_list(&mut cx, Tab::Libraries);
    let from = bounds(vcx, "library-text-0").center();
    let to = bounds(vcx, "library-text-2").center();
    vcx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    settle(vcx);
    server.put(&["comics", "home", "kids"]);
    wait_for_a_check(vcx);
    vcx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(vcx);
    assert_eq!(server.order(), ["comics", "kids", "home"]);
}

#[test]
fn a_folder_chooser_that_does_not_open_shows_an_error_until_the_next_try() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Libraries);
    show_command_line(&view, vcx, Ok(Vec::new()));
    click_on(vcx, "command-line-add-folder");
    vcx.simulate_paths_answer(Err("no portal"));
    settle(vcx);
    let message = view.read_with(vcx, |v, _| v.state.message.clone());
    let failed = ryn_text::text!("window-chooser-failed");
    assert_eq!(message.as_deref(), Some(failed));

    click_on(vcx, "command-line-add-folder");
    assert_eq!(view.read_with(vcx, |v, _| v.state.message.clone()), None);
}
