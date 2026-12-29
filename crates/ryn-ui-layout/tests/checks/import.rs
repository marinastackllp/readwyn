use crate::common;

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{Focusable, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::sync::GoodreadsPreviewReply;
use ryn_view::sync::service_review::ServicePhase;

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
    let choose = node_of(&nodes, Role::Button, "Choose another calibre library");
    assert!(
        choose
            .description()
            .is_some_and(|d| d.starts_with("The calibre library now:")),
        "{:?}",
        choose.description()
    );
}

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

#[test]
fn the_import_asks_for_the_calibre_library_only_in_the_app_sandbox() {
    for (sandboxed, shown, absent) in [
        (
            true,
            "Choose calibre library…",
            "Choose another calibre library…",
        ),
        (
            false,
            "Choose another calibre library…",
            "Choose calibre library…",
        ),
    ] {
        let buttons = buttons_of_the_import(sandboxed);
        assert!(
            buttons.iter().any(|b| b == shown),
            "sandboxed {sandboxed}: {buttons:?}"
        );
        assert!(
            !buttons.iter().any(|b| b == absent),
            "sandboxed {sandboxed}: {buttons:?}"
        );
    }
}

#[test]
fn in_the_app_sandbox_the_import_shows_the_error_of_a_wrong_folder() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(
        &mut cx,
        Fake {
            sandboxed: true,
            ..three_books()
        },
    );
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    let chosen = std::path::PathBuf::from("/Users/sid/Books");
    update(&view, vcx, |v, _, cx| {
        let form = v.import_form_mut().expect("the sheet is open");
        form.begin_scan(Some(chosen.clone()));
        form.apply_scan(
            Err(ApiError::invalid("Not a calibre library")),
            Some(&chosen),
        );
        cx.notify();
    });
    assert!(
        find_node(vcx, Role::Status, "Not a calibre library").is_some(),
        "{:?}",
        names_of_role(vcx, Role::Status)
    );
    assert!(
        find_node(vcx, Role::Button, "Choose another calibre library…").is_some(),
        "{:?}",
        names_of_role(vcx, Role::Button)
    );
}

#[test]
fn the_choices_of_the_import_are_one_stop_that_the_arrows_home_and_end_move() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "A new library".to_owned()))
    );
    let mine = (library("empty", "My library"), Some(0));
    let second = (library("second", "Second"), Some(0));
    let offer = |vcx: &mut VisualTestContext, libraries| {
        update(&view, vcx, |v, _, cx| {
            let form = v.import_form_mut().expect("the sheet is open");
            form.apply_libraries(libraries);
            cx.notify();
        })
    };
    offer(vcx, vec![mine.clone(), second]);
    for (key, name, place) in [
        ("down", "My library, empty", "2 of 3"),
        ("up", "A new library", "1 of 3"),
        ("end", "Second, empty", "3 of 3"),
        ("home", "A new library", "1 of 3"),
    ] {
        press(vcx, key);
        assert_eq!(
            focused(vcx),
            Some((Role::RadioButton, name.to_owned())),
            "{key}"
        );
        let nodes = tree(vcx);
        let choice = node_of(&nodes, Role::RadioButton, name);
        assert_eq!(choice.toggled(), Some(Toggled::True), "{key}");
        assert_eq!(choice.description(), Some(place), "{key}");
    }
    offer(vcx, vec![mine]);
    press(vcx, "down");
    assert_eq!(
        focused(vcx),
        Some((Role::RadioButton, "My library, empty".to_owned())),
        "one library and a new one are a choice too"
    );
}

#[test]
fn import_into_without_a_choice_is_no_radio_group() {
    let mut cx = TestAppContext::single();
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
            form.apply_libraries(vec![(library("empty", "My library"), Some(0))]);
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
    let bars = nodes
        .values()
        .filter(|n| {
            n.role() == Role::ProgressIndicator
                && n.numeric_value().is_some_and(|v| (v - 62.).abs() < 0.01)
        })
        .count();
    assert_eq!(bars, 1);
}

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

fn draw(vcx: &mut VisualTestContext) {
    vcx.update(|window, cx| {
        window.refresh();
        let _ = window.draw(cx);
    });
}

#[test]
fn the_import_takes_its_first_focus_after_the_scan() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch());
    vcx.update(|window, cx| {
        window.dispatch_action(Box::new(ryn_ui::menus::ImportCalibre), cx);
    });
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
    settle(vcx);
    assert!(focus_in_a_dialog(vcx), "{:?}", focused(vcx));
}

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
    update(&view, vcx, |v, _, cx| {
        let form = v.import_form_mut().expect("the sheet is open");
        form.left_for_chooser = true;
        cx.notify();
    });
    let nodes = tree(vcx);
    let texts = read_texts(&nodes, "What comes over");
    assert!(texts.is_empty(), "{texts:?}");
    assert_eq!(times_said(&nodes, "What comes over"), 0);
}

#[test]
fn escape_from_the_import_gives_the_focus_to_the_search() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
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

#[test]
fn the_file_chooser_says_that_it_opens() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    update(&view, vcx, |v, _, cx| v.say_chooser_opens(cx));
    let words = "Opening the file chooser…".to_owned();
    assert!(said(vcx).contains(&words), "{:?}", said(vcx));
}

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
    assert!(
        !with_role(&nodes, Role::ListItem)
            .iter()
            .any(|(_, n)| n.starts_with("Titles, authors, series, and tags")),
        "an item is a node of its own"
    );
}

#[test]
fn the_import_does_not_say_reading_before_its_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, three_books());
    vcx.dispatch_action(ryn_ui::menus::ImportCalibre);
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        let form = v.import_form_mut().expect("the sheet is open");
        form.scanning = Some(Default::default());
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

#[test]
fn a_goodreads_file_chosen_for_a_closed_sheet_does_not_go_into_another_library() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.open_goodreads_import(window, cx)
    });
    click_on(vcx, "goodreads-import-choose");
    let other = LibraryId("other".into());
    update(&view, vcx, |v, _, cx| {
        assert!(v.state.sync.close_service_review());
        v.state
            .sync
            .open_goodreads_import(other.clone(), "Other".into());
        cx.notify();
    });
    vcx.simulate_paths_answer(Ok(Some(vec!["/in/goodreads_library_export.csv".into()])));
    settle(vcx);
    view.read_with(vcx, |v, _| {
        let review = v.state.sync.service_review.as_ref().unwrap();
        assert_eq!(review.library, other);
        assert_eq!(review.phase, ServicePhase::Choosing);
        let import = review.import.as_ref().unwrap();
        assert_eq!(import.error, None, "the sheet read the file");
    });
}
