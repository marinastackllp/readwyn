use crate::book_quick_changes::message;
use crate::book_remove_device::nothing_of_middlemarch;
use crate::book_send_again::{a_kobo_that_holds, choose_send};
use crate::common;
use crate::common::health::panel;
use crate::common::smart_shelves::short_reads;
use crate::quit_while_a_change_of_the_library_is_open::library_with_shelves;
use crate::quit_with_a_refused_change_of_a_list::open_health;

use common::*;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use ryn_api::health::{DetailField, FixChange, FixField, FixPreview, FixRequest};
use ryn_api::{Appearance, BookId, Scheme};
use ryn_ui::LibraryWindow;
use ryn_view::health::HealthSheet;
use ryn_view::smart::SmartForm;

type View = Entity<LibraryWindow>;
type Act = fn(&View, &mut VisualTestContext);
type Change = fn(&mut LibraryWindow, &mut Context<LibraryWindow>);

const NOT_SAVED: &str = "The setting was not saved. The disk is full.";

/// The library refuses the first field and then stores the other one.
fn another_field_ends_no_failure(fake: Fake, open: Act, first: Change, other: Change) {
    let mut cx = TestAppContext::single();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    open(&view, vcx);
    for (change, is_refused, says) in [
        (first, true, Some(NOT_SAVED)),
        (other, false, Some(NOT_SAVED)),
        (first, false, None),
    ] {
        *fails.lock().unwrap() = is_refused;
        update(&view, vcx, |v, _, cx| change(v, cx));
        assert_eq!(message(&view, vcx).as_deref(), says);
    }
}

#[test]
fn another_field_of_clean_up_ends_no_failure() {
    another_field_ends_no_failure(
        panel(),
        open_health,
        |v, cx| v.toggle_health_field(DetailField::Publisher, cx),
        |v, cx| v.toggle_health_field(DetailField::Isbn, cx),
    );
}

#[test]
fn another_field_of_the_appearance_ends_no_failure() {
    another_field_ends_no_failure(
        Fake::new(numbered_books(1)),
        |_, _| {},
        |v, cx| {
            let larger = Appearance {
                larger_covers: true,
                ..Appearance::default()
            };
            v.set_appearance(larger, cx);
            // The window reads the stored value again.
            ryn_ui::theme::apply(Appearance::default(), cx);
        },
        |v, cx| {
            let dark = Appearance {
                scheme: Scheme::Dark,
                ..Appearance::default()
            };
            v.set_appearance(dark, cx);
        },
    );
}

fn a_second_try_ends_the_failure(fake: Fake, open: Act, first: Act, second: Act, says: &str) {
    let mut cx = TestAppContext::single();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open_page(&mut cx, fake);
    open(&view, vcx);
    *fails.lock().unwrap() = true;
    first(&view, vcx);
    settle(vcx);
    assert_eq!(message(&view, vcx).as_deref(), Some(says));
    *fails.lock().unwrap() = false;
    second(&view, vcx);
    settle(vcx);
    let has_failures = view.read_with(vcx, |v, _| v.state.notices.has_failures());
    assert!(!has_failures, "a success message can cover a failure");
}

const SAVE_SHELF: Act = |view, vcx| update(view, vcx, |v, _, cx| v.save_smart_shelf(cx));
const SAVE_SHELF_WITH_A_LONGER_NAME: Act = |view, vcx| {
    click_on(vcx, "smart-name");
    vcx.simulate_input("s");
    SAVE_SHELF(view, vcx);
    assert!(view.read_with(vcx, |v, _| v.smart_form().is_none()));
};

#[test]
fn a_smart_shelf_that_is_stored_with_another_name_ends_its_failure() {
    let says = "The shelf was not saved. The disk is full.";
    let opens: [Act; 2] = [
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.open_smart_form(SmartForm::with("Soon", short_reads().rules), cx);
            })
        },
        |view, vcx| update(view, vcx, |v, _, cx| v.edit_smart_shelf(&short_reads(), cx)),
    ];
    for open in opens {
        a_second_try_ends_the_failure(
            library_with_shelves(),
            open,
            SAVE_SHELF,
            SAVE_SHELF_WITH_A_LONGER_NAME,
            says,
        );
    }
}

#[test]
fn a_merge_that_is_stored_with_another_book_to_keep_ends_its_failure() {
    a_second_try_ends_the_failure(
        panel(),
        |view, vcx| {
            open_health(view, vcx);
            update(view, vcx, |v, _, cx| v.open_duplicate_merge(0, cx));
        },
        |view, vcx| update(view, vcx, |v, _, cx| v.apply_merge(cx)),
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.state.health.choose_keep(BookId(2));
                v.apply_merge(cx);
            })
        },
        "The books were not combined. The disk is full.",
    );
}

fn save_names(keep: &str, view: &View, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        let request = FixRequest::OneName {
            book: BookId(1),
            keep: Some(keep.to_owned()),
        };
        v.open_fix(request, cx);
    });
    update(view, vcx, |v, _, cx| {
        let Some(HealthSheet::Fix(sheet)) = &mut v.state.health.sheet else {
            panic!("the sheet is open");
        };
        sheet.preview = Some(FixPreview {
            changes: vec![FixChange {
                book: BookId(1),
                title: "Middlemarch".into(),
                field: FixField::Title,
                before: "Eliot, George".into(),
                after: keep.to_owned(),
                authors: Vec::new(),
                series: None,
            }],
            ..FixPreview::default()
        });
        v.apply_fix(cx);
    });
}

#[test]
fn a_fix_that_is_stored_with_another_spelling_ends_its_failure() {
    a_second_try_ends_the_failure(
        panel(),
        open_health,
        |view, vcx| save_names("George Eliot", view, vcx),
        |view, vcx| save_names("G. Eliot", view, vcx),
        "The details were not saved. The disk is full.",
    );
}

#[test]
fn a_copy_that_works_after_a_sync_ends_its_failure() {
    a_second_try_ends_the_failure(
        a_kobo_that_holds(&[BookId(1)], Some(nothing_of_middlemarch())),
        |_, _| {},
        |view, vcx| {
            choose_send(view, vcx);
            click_on(vcx, "alert-send-again-now");
        },
        |view, vcx| {
            choose_send(view, vcx);
            click_on(vcx, "alert-send-again-sync-first");
        },
        "The book was not copied to the device. The disk is full.",
    );
}
