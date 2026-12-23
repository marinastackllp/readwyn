//! The import sheet: the button of the calibre library in and outside the App Sandbox, its
//! choices as one radio group, what comes over from calibre, its progress bar, its first
//! focus, Escape, and the file chooser.

use crate::common;

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{Focusable, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::sync::GoodreadsPreviewReply;

/// The target of the import was a push button without a state beside a radio button:
/// "Import into" is a radio group, and each choice says whether it is on.
#[test]
fn the_choices_of_the_import_are_radio_buttons() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_victorian_library(&mut cx);
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::RadioGroup)
            .iter()
            .any(|(_, n)| n.starts_with("Import into")),
        "the group Import into"
    );
    let new = with_role(&nodes, Role::RadioButton)
        .into_iter()
        .find(|(n, _)| n.label() == Some("A new library"))
        .expect("the choice of a new library");
    assert_eq!(new.0.toggled(), Some(Toggled::True));
    assert!(
        with_role(&nodes, Role::Button)
            .iter()
            .all(|(_, n)| !n.starts_with("A new library")),
        "the choice is no push button"
    );
    // The folder is no tab stop: "Choose…" says it.
    if let Some((choose, _)) = with_role(&nodes, Role::Button)
        .into_iter()
        .find(|(_, n)| n.starts_with("Choose"))
    {
        assert!(
            choose
                .description()
                .is_some_and(|d| d.starts_with("The calibre library now:")),
            "{:?}",
            choose.description()
        );
    }
}

/// The names of the push buttons of the import sheet, over a backend in the App Sandbox
/// (`sandboxed`) or outside it.
fn buttons_of_the_import(sandboxed: bool) -> Vec<String> {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(
        &mut cx,
        Fake {
            sandboxed,
            ..three_books()
        },
    );
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    let nodes = tree(vcx);
    with_role(&nodes, Role::Button)
        .into_iter()
        .map(|(_, name)| name)
        .collect()
}

/// In the App Sandbox, the sheet waits until the user picks the folder: it shows
/// "Choose calibre library…" (`import-sandbox-button`, `ImportSandbox.dc.html`), not the
/// folder with "Choose another calibre library…". The journey `calibre-import` accepts
/// either button, so this test is the check that tells the two sheets apart.
#[test]
fn in_the_app_sandbox_the_import_asks_for_the_calibre_library() {
    let buttons = buttons_of_the_import(true);
    let sandbox = ryn_text::text!("import-sandbox-button");
    let another = ryn_text::text!("import-choose-name");
    assert!(buttons.iter().any(|b| b == sandbox), "{buttons:?}");
    assert!(!buttons.iter().any(|b| b == another), "{buttons:?}");
}

/// Outside the App Sandbox, the sheet shows the default folder with "Choose another
/// calibre library…" (`import-choose-name`, `Import.dc.html`), not the button of the
/// sandbox.
#[test]
fn outside_the_app_sandbox_the_import_shows_the_folder_and_choose_another() {
    let buttons = buttons_of_the_import(false);
    let sandbox = ryn_text::text!("import-sandbox-button");
    let another = ryn_text::text!("import-choose-name");
    assert!(buttons.iter().any(|b| b == another), "{buttons:?}");
    assert!(!buttons.iter().any(|b| b == sandbox), "{buttons:?}");
}

/// "Import from calibre" opened in the name field, and Orca said "selected" without the
/// choice; the arrow keys did not move between the two choices of "Import into". The sheet
/// opens on the chosen choice, and the arrows choose the other one.
#[test]
fn the_choices_of_the_import_are_one_stop_that_the_arrows_move() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "A new library".to_owned()))
    );
    update(&view, vcx, |v, _, cx| {
        if let Some(form) = v.import_form_mut() {
            form.apply_libraries(vec![(library("empty", "My library"), 0)]);
        }
        cx.notify();
    });
    press(vcx, "down");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "My library, empty".to_owned()))
    );
    let nodes = tree(vcx);
    let (empty, _) = with_role(&nodes, Role::RadioButton)
        .into_iter()
        .find(|(n, _)| n.label() == Some("My library, empty"))
        .expect("the choice of the empty library");
    assert_eq!(empty.toggled(), Some(Toggled::True));
    press(vcx, "up");
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "A new library".to_owned()))
    );
}

/// Home and End choose the first and the last choice of "Import into" (`ui::choice_move`).
#[test]
fn home_and_end_choose_the_first_and_the_last_library_of_the_import() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        if let Some(form) = v.import_form_mut() {
            form.apply_libraries(vec![
                (library("empty", "My library"), 0),
                (library("second", "Second"), 0),
            ]);
        }
        cx.notify();
    });
    for (key, name) in [("end", "Second, empty"), ("home", "A new library")] {
        press(vcx, key);
        settle(vcx);
        assert_eq!(
            focused(vcx),
            Some((Role::RadioButton, name.to_owned())),
            "{key}"
        );
    }
}

/// What comes over from calibre is one line with its items apart: as six items, Orca read
/// them as one run without a pause.
#[test]
fn what_comes_over_from_calibre_is_one_line_with_its_items_apart() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_victorian_library(&mut cx);
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    let nodes = tree(vcx);
    assert!(
        nodes
            .values()
            .any(|n| n.label().is_some_and(|l| l.starts_with(
                "What comes over: Titles, authors, series, and tags, Book files and covers, "
            ))),
        "the line of what comes over"
    );
    assert!(
        !nodes.values().any(|n| n.role() == Role::ListItem
            && name(&nodes, n).starts_with("Titles, authors, series, and tags")),
        "an item is a node of its own"
    );
}

/// Orca 46 says the place of a radio button only on Where Am I, so each choice of "Import
/// into" says its place in its description.
#[test]
fn the_choices_of_the_import_say_their_place() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        if let Some(form) = v.import_form_mut() {
            form.apply_libraries(vec![(library("empty", "My library"), 0)]);
        }
        cx.notify();
    });
    let nodes = tree(vcx);
    let choice = |label: &str| {
        nodes
            .values()
            .find(|n| n.role() == Role::RadioButton && n.label() == Some(label))
            .cloned()
            .unwrap_or_else(|| panic!("the choice {label}"))
    };
    assert_eq!(choice("A new library").description(), Some("1 of 2"));
    assert_eq!(choice("My library, empty").description(), Some("2 of 2"));
}

/// In a library with books, "Import into" is no radio group of one radio button ("1 of 1"):
/// it is a group named "Import into a new library", and the name of the new library takes
/// the first focus. With a library that never had a book, it stays a choice of two.
#[test]
fn import_into_without_a_choice_is_no_radio_group() {
    let mut cx = TestAppContext::single();
    // No library can take the import: the fake says that each library has no books, so
    // the window has none.
    let mut books = two_books_counted();
    books.libraries = Vec::new();
    let (view, vcx) = open_with(&mut cx, books);
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    let nodes = tree(vcx);
    assert!(
        nodes
            .values()
            .all(|n| !matches!(n.role(), Role::RadioGroup | Role::RadioButton)),
        "no radio group of one choice"
    );
    assert!(
        nodes
            .values()
            .any(|n| n.role() == Role::Group && n.label() == Some("Import into a new library")),
        "the group of the new library"
    );
    let first = focused(vcx);
    assert!(
        first
            .as_ref()
            .is_some_and(|(r, _)| matches!(r, Role::TextInput | Role::SearchInput)),
        "the name of the new library takes the focus: {first:?}"
    );
    update(&view, vcx, |v, _, cx| {
        if let Some(form) = v.import_form_mut() {
            form.apply_libraries(vec![(library("empty", "My library"), 0)]);
        }
        cx.notify();
    });
    let nodes = tree(vcx);
    assert!(
        nodes.values().any(|n| n.role() == Role::RadioButton
            && n.label() == Some("A new library")
            && n.description() == Some("1 of 2")),
        "the choice of two"
    );
}

/// One import has one progress bar in the tree: the notice of the library. With a bar
/// without a name on the card of the sidebar and on the notice, Orca said each change twice
/// ("62 percent.").
#[test]
fn one_import_has_one_progress_bar() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_shelf(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.state.library.extras.jobs = vec![Job {
            id: JobId(1),
            kind: JobKind::Import,
            library: LibraryId("home".into()),
            state: JobState::Running,
            done: 5,
            total: 8,
            percent: 62,
            current: Some("Middlemarch".into()),
            step: Some(ImportStep::Converting(Format::Mobi)),
            seconds_left: Some(20),
            message: None,
            warnings: vec![],
            problem_books: 0,
            device: None,
        }];
        cx.notify();
    });
    assert!(vcx.debug_bounds("import-notice").is_some(), "the notice");
    assert!(vcx.debug_bounds("import-section").is_some(), "the card");
    let nodes = tree(vcx);
    // The bars of the import, not the reading progress of a book.
    let bars = nodes
        .values()
        .filter(|n| {
            n.role() == Role::ProgressIndicator
                && n.numeric_value().is_some_and(|v| (v - 62.).abs() < 0.01)
        })
        .count();
    assert_eq!(bars, 1);
}

/// True if the focus is in the dialog of the open sheet.
fn focus_in_a_dialog(vcx: &mut VisualTestContext) -> bool {
    let nodes = tree(vcx);
    let Some(focus) = vcx.update(|window, _| window.a11y_focus()) else {
        return false;
    };
    nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::Dialog)
        .any(|(id, _)| subtree(&nodes, *id).contains(&focus))
}

/// Draws one frame, without running the backend calls.
fn draw(vcx: &mut VisualTestContext) {
    vcx.update(|window, cx| {
        window.refresh();
        let _ = window.draw(cx);
    });
}

/// The first focus of the sheet waits for the answer of the scan. Otherwise the sheet takes
/// the focus when the search for an empty library answers, while the scan still runs, and
/// Orca says "The time shows after you choose the library." although the library is chosen.
#[test]
fn the_import_takes_its_first_focus_after_the_scan() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch());
    // The sheet opens, and no backend call has answered yet.
    vcx.update(|window, cx| {
        window.dispatch_action(Box::new(ryn_ui::menus::ImportCalibre), cx);
    });
    // The search for an empty library answered; the scan runs.
    vcx.update(|_, cx| {
        view.update(cx, |v, cx| {
            let form = v.import_form_mut().expect("the sheet is open");
            assert!(form.scanning.is_some(), "the scan runs");
            form.apply_libraries(Vec::new());
            cx.notify();
        })
    });
    draw(vcx);
    assert!(
        !focus_in_a_dialog(vcx),
        "the focus came before the scan: {:?}",
        focused(vcx)
    );
    // The scan answers (the fake has no calibre library: an error is an answer too).
    settle(vcx);
    assert!(focus_in_a_dialog(vcx), "{:?}", focused(vcx));
}

/// When the folder chooser closes and the window is active again, Orca presents the dialog
/// again. The list of what comes over is a text of the dialog when it opens, and no text of
/// it after the folder chooser: otherwise Orca says the whole list again before the focused
/// control.
#[test]
fn what_comes_over_is_no_text_of_the_dialog_after_the_folder_chooser() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch());
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    let nodes = tree(vcx);
    assert_eq!(
        read_texts(&nodes, "What comes over").len(),
        1,
        "the dialog says the list when it opens"
    );
    // `LibraryWindow::choose_import_folder` marks the sheet before the chooser of the
    // system opens; the test platform has no chooser.
    update(&view, vcx, |v, _, cx| {
        if let Some(form) = v.import_form_mut() {
            form.left_for_chooser = true;
        }
        cx.notify();
    });
    let nodes = tree(vcx);
    let texts = read_texts(&nodes, "What comes over");
    assert!(texts.is_empty(), "{texts:?}");
    assert_eq!(times_said(&nodes, "What comes over"), 0);
}

/// After the import sheet closes, Escape gives the focus to the search, not to the window
/// alone.
#[test]
fn escape_from_the_import_gives_the_focus_to_the_search() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    // The import opens from a menu that went away: the focus before the sheet was on the
    // window alone.
    update(&view, vcx, |v, window, cx| {
        window.focus(&v.focus_handle(cx))
    });
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    assert!(
        tree(vcx).values().any(|n| n.role() == Role::Dialog),
        "the import sheet is open"
    );
    press(vcx, "escape");
    settle(vcx);
    assert!(
        tree(vcx).values().all(|n| n.role() != Role::Dialog),
        "the import sheet closed"
    );
    assert!(on_a_field(vcx), "{:?}", focused(vcx));
}

/// "Import from calibre…" of Settings opens its sheet in the library window, behind
/// Settings: the library window comes to the front, so that the screen reader leaves
/// Settings for the sheet.
#[test]
fn import_from_settings_brings_the_library_window_to_the_front() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, two_books());
    vcx.deactivate_window();
    assert!(!vcx.update(|window, _| window.is_window_active()));
    vcx.update(|_, cx| ryn_ui::shared::publish(ryn_ui::shared::Change::ImportCalibre, cx));
    settle(vcx);
    assert!(vcx.update(|window, _| window.is_window_active()));
}

/// After "Add books", the file chooser of the system takes about 3 s to open: a live status
/// says that it opens, so that the screen reader does not stay silent.
#[test]
fn the_file_chooser_says_that_it_opens() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    update(&view, vcx, |v, _, cx| v.say_chooser_opens(cx));
    let words = "Opening the file chooser…".to_owned();
    assert!(said(vcx).contains(&words), "{:?}", said(vcx));
}

/// What comes over and the notice under it are one text in sentences, and the notice is no
/// text of its own: otherwise Orca reads them as one run of words, without a pause or a
/// lead-in.
#[test]
fn the_import_says_what_comes_over_and_its_notice_in_sentences() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, three_books());
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    let nodes = tree(vcx);
    let loose = loose_texts_of_dialog(&nodes);
    assert_eq!(loose.len(), 1, "one text of the dialog: {loose:?}");
    let line = &loose[0];
    assert!(
        line.starts_with(
            "What comes over: Titles, authors, series, and tags, Book files and covers, "
        ),
        "{line:?}"
    );
    assert!(
        line.contains("converted to EPUB\u{a0}3. "),
        "the list ends with a full stop: {line:?}"
    );
    assert!(
        line.ends_with("Books show up as they arrive."),
        "the notice is in it: {line:?}"
    );
}

/// The line of the scan is not live while the scan runs: otherwise Orca says "Reading the
/// library…" before the name of the dialog.
#[test]
fn the_import_does_not_say_reading_before_its_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, three_books());
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        if let Some(form) = v.import_form_mut() {
            form.scanning = Some(Default::default());
        }
        cx.notify();
    });
    settle(vcx);
    let nodes = tree(vcx);
    assert!(
        nodes
            .values()
            .any(|n| n.label() == Some("Reading the library…")),
        "the line of the scan shows"
    );
    assert!(
        !said(vcx).iter().any(|w| w == "Reading the library…"),
        "{:?}",
        said(vcx)
    );
}

/// `ImportGoodreadsNothing.dc.html`: the sheet that says "Nothing to import" is 600 px wide.
#[test]
fn the_sheet_with_nothing_to_import_is_600_px_wide() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.open_goodreads_import(window, cx)
    });
    update(&view, vcx, |v, _, cx| {
        let request = v
            .state
            .sync
            .goodreads_preview_request("/in/goodreads_library_export.csv".into())
            .expect("a request");
        v.state.apply_goodreads_preview(GoodreadsPreviewReply {
            seq: request.seq,
            outcome: Ok((
                "".into(),
                GoodreadsImportPreview {
                    not_imported: vec![ImportNotImported {
                        title: "Dune".into(),
                        author: "Frank Herbert".into(),
                        reason: ImportLeftReason::NotInLibrary,
                    }],
                    ..Default::default()
                },
                Vec::new(),
            )),
        });
        cx.notify();
    });
    settle(vcx);
    let sheet = bounds(vcx, "service-review-sheet");
    assert_eq!(f(sheet.size.width), 600., "{sheet:?}");
    assert!(vcx.debug_bounds("goodreads-not-imported").is_some());
}
