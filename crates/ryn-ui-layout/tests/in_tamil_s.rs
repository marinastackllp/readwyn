//! The sheets, the buttons, and the alerts in Tamil: the faults V14 to V18 of the third
//! review (`docs/ui/text.md`, "The check of the screens in each language"). A Tamil text is
//! longer than English: each screen changes its layout, not the text. The language of a
//! process is set once, before its first text, so these tests have a binary of their own.
//! Each test sets Tamil at its start: the call is a no-op after the first.
//!
//! The text of these tests is 0.6 em a letter, and each letter and vowel sign of Tamil
//! counts: a Tamil text is wider here than with a real face.

mod common;

use std::path::PathBuf;

use common::*;
use gpui::accesskit::{Rect, Role};
use gpui::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_text::text;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::settings::state::Tab;

fn in_tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
    assert_eq!(
        text!("stats-screen-stats"),
        "புள்ளிவிவரங்கள்",
        "the process is in Tamil"
    );
}

fn inside(part: Rect, whole: Bounds<Pixels>) -> bool {
    part.x0 >= f64::from(f(whole.left())) - 0.5
        && part.x1 <= f64::from(f(whole.right())) + 0.5
        && part.y0 >= f64::from(f(whole.top())) - 0.5
        && part.y1 <= f64::from(f(whole.bottom())) + 0.5
}

/// The bounds of the button `label`.
fn button(vcx: &mut VisualTestContext, label: &str) -> Rect {
    find_node(vcx, Role::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .bounds()
        .expect("the bounds of the button")
}

/// V14: "Change cover" of the edit sheet keeps its label on one line: the cover column
/// grows for the button.
#[test]
fn change_cover_of_the_edit_sheet_keeps_one_line() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch_on_shelves());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    let label = text!("edit-change-cover");
    let b = button(vcx, label);
    // A small button of one line is 28 px high.
    assert!(b.y1 - b.y0 <= 28.5, "{label}: {b:?}");
    let sheet = bounds(vcx, "edit-sheet");
    assert!(inside(b, sheet), "{b:?} in {sheet:?}");
}

/// V14: "Change cover" of the merge sheet keeps its label on one line. Its label wrapped
/// in the cover column of 170 px, with room to its right: the lines of a wrapped label
/// started at the left of the button.
#[test]
fn change_cover_of_the_merge_sheet_keeps_one_line() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(4)),
        Appearance::default(),
        1280.,
        880.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        v.toggle_menu(Menu::SelectionMore, cx);
    });
    update(&view, vcx, |v, _, cx| v.open_merge(cx));
    let label = text!("omnibus-change-cover");
    let b = button(vcx, label);
    // A button of one line is 32 px high.
    assert!(b.y1 - b.y0 <= 32.5, "{label}: {b:?}");
    let sheet = bounds(vcx, "merge-sheet");
    assert!(inside(b, sheet), "{b:?} in {sheet:?}");
}

/// V16: the buttons of the alert "Remove from device" keep their labels on one line: the
/// alert grows for them, as the alert "Send to device again" does.
#[test]
fn the_buttons_of_the_remove_from_device_alert_keep_one_line() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let mut books = middlemarch_on_shelves();
    books.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }];
    let file = DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount: MOUNT.into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: Some(Timestamp(1_791_000_000_000)),
    };
    books.device_files = vec![file.clone()];
    let (view, vcx) = open_page(&mut cx, books);
    update(&view, vcx, |v, window, cx| {
        v.ask_remove_from_device(file, false, window, cx)
    });
    let alert = bounds(vcx, "remove-device-alert");
    for label in [
        text!("book-remove-device-sync-first"),
        text!("book-remove-device-now"),
        text!("book-cancel"),
    ] {
        let b = button(vcx, label);
        assert!(b.y1 - b.y0 <= 32.5, "{label}: {b:?}");
        assert!(inside(b, alert), "{label}: {b:?} in {alert:?}");
    }
}

/// The buttons of the alert that restores a backup keep their labels on one line: the alert
/// grows for them, as the two alerts of a book on an e-reader do.
#[test]
fn the_buttons_of_the_restore_alert_keep_one_line() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Ereaders);
    vcx.simulate_resize(size(px(880.), px(1600.)));
    vcx.update(|_, cx| {
        ryn_ui::shared::publish(
            ryn_ui::shared::Change::CurrentLibrary(Some(LibraryId("home".into()))),
            cx,
        )
    });
    let id = "1a2b3c4d-0000-4000-8000-000000000001";
    view.update_in(vcx, |v, _, cx| {
        v.state.ereaders = vec![ryn_api::devices::KnownDevice {
            key: format!("kobo:{id}"),
            name: "Kobo Libra Colour".into(),
            custom_name: None,
            model: Some("Kobo Libra Colour".into()),
            volume: "KOBOeReader".into(),
            art: None,
            first_synced: Timestamp(1_790_000_000_000),
            last_synced: None,
            books: 21,
            connected: None,
        }];
        v.state.connected_ereaders = vec![DeviceInfo {
            name: "KOBOeReader".into(),
            mount_point: MOUNT.into(),
            model: Some("Kobo Clara 2E".into()),
            id: Some(id.into()),
            key: Some(format!("kobo:{id}")),
            ..Default::default()
        }];
        v.state.backups.apply_list(Ok(vec![DeviceBackup {
            name: "2025-11-30T12-00-00Z.1a2b3c4d".into(),
            kind: DeviceKind::Kobo,
            device: Some("1a2b3c4d".into()),
            time: "2025-11-30T12-00-00Z".into(),
            files: vec!["KoboReader.sqlite".into()],
        }]));
        cx.notify();
    });
    settle(vcx);
    click_on(vcx, "backup-restore-0-0");
    let alert = bounds(vcx, "restore-alert");
    for label in [
        text!("settings-ereaders-restore-sync-first"),
        text!("settings-ereaders-restore-now"),
        text!("settings-mod-cancel"),
    ] {
        let b = button(vcx, label);
        assert!(b.y1 - b.y0 <= 32.5, "{label}: {b:?}");
        assert!(inside(b, alert), "{label}: {b:?} in {alert:?}");
    }
}

/// V17: the note of the foot of the split sheet follows the count in one text, which wraps
/// under the count: it is no narrow column of its own beside the count.
#[test]
fn the_note_of_the_split_sheet_wraps_under_its_count() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(2));
    fake.outline = Some(SplitOutline {
        entries: ["Prelude", "Book One", "Book Two"]
            .into_iter()
            .enumerate()
            .map(|(i, label)| SplitEntry {
                label: label.into(),
                depth: 0,
                words_before: i as u64 * 25_000,
                splittable: true,
                front_page: false,
            })
            .collect(),
        words: 75_000,
        words_per_page: 250,
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    update(&view, vcx, |v, _, cx| v.open_split(cx));
    let (count, note) = view.read_with(vcx, |v, _| {
        let form = v.split_form().expect("the sheet is open");
        (form.count_line(), form.note())
    });
    let texts = read_texts(&tree(vcx), note);
    assert_eq!(texts, [format!("{count} {note}")], "one text");
}

/// The review of the Sync screen from the device, with a change of the progress and a
/// change of the time read of Middlemarch.
fn review(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_tamil();
    let mut fake = sync_fake_with_highlight();
    fake.sync = Some(preview(
        1,
        SyncDirection::FromDevice,
        vec![
            sync_row(1, 1, "Middlemarch", progress_item()),
            sync_row(
                2,
                1,
                "Middlemarch",
                SyncItem::Field {
                    field: SyncField::TimeSpent,
                    from: Some("6 h 55 min".into()),
                    to: "7 h 40 min".into(),
                },
            ),
        ],
    ));
    let (view, vcx) = open_sync_from_library(cx, fake);
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(PathBuf::from(MOUNT), SyncDirection::FromDevice, window, cx)
    });
    (view, vcx)
}

/// V18: the kind of a change of the review ("புதுப்பி · முன்னேற்றம்") stays on one line:
/// its column takes the width of the widest kind, and every change starts its content at
/// the same place.
#[test]
fn the_kind_of_a_change_of_the_review_keeps_one_line() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = review(&mut cx);
    let progress = bounds(vcx, "sync-kind 1");
    let time = bounds(vcx, "sync-kind 2");
    for kind in [progress, time] {
        // One line of 17 px under the 1.5 px that set it on the baseline of the content;
        // two lines are 35.5 px.
        assert!(f(kind.size.height) <= 18.5, "{kind:?}");
    }
    let first = bounds(vcx, "sync-content 1");
    let second = bounds(vcx, "sync-content 2");
    assert_eq!(f(first.left()), f(second.left()));
    assert!(
        f(progress.right()) <= f(first.left()),
        "{progress:?} {first:?}"
    );
}
