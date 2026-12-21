//! Edit details and the guest card in Japanese, the faults AC1 and AC3 of the second review
//! of the other languages (`docs/ui/text.md`, "The check of the screens in each language").
//! The language of a process is set once, before its first text, so these tests have a
//! binary of their own. Each test sets Japanese at its start: the call is a no-op after the
//! first.

mod common;

use common::*;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;

fn in_japanese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ja".to_owned(),
        wanted: "ja".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "ja",
        "the texts of this process are Japanese"
    );
}

/// AC1: the Pages field of Edit details shows an estimated count of pages as the rest of the
/// app does ("約880", not "~880"). A save that leaves the field reads it back as the same
/// count, and changes nothing.
#[test]
fn the_pages_field_shows_the_estimate_in_the_words_of_the_language() {
    in_japanese();
    let book = detail(row(1, "Middlemarch", &["George Eliot"]));
    let form = ryn_view::edit::EditForm::new(
        LibraryId("books".into()),
        &book,
        "A short description.",
        None,
    );
    assert_eq!(form.values.pages, "約880");
    assert_eq!(
        ryn_api::details::parse_page_count(&form.values.pages),
        Ok(Some(880))
    );
    let edit = form.edit().expect("the stored values read back");
    assert_eq!(edit.page_count, None, "the field is not changed");
}

/// The library of a guest of Sid's iMac, with the tree for screen readers: the guest card
/// shows in the sidebar.
fn guest(cx: &mut TestAppContext) -> &mut VisualTestContext {
    in_japanese();
    let mut fake = middlemarch_on_shelves();
    fake.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7461".into(),
        },
        state: LinkState::Connected,
        name: "Sid’s iMac".into(),
        level: Some(Level::Guest),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
    };
    let (_view, vcx) = open(cx, fake, Appearance::default(), 1280., 1400.);
    // The tree for screen readers, which holds the texts of the card.
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    vcx
}

/// AC3: the line of the server of the guest card is one text. After the full-width colon
/// of Japanese comes no gap: "接続先：Sid’s iMac", not "接続先：  Sid’s iMac".
#[test]
fn the_guest_card_puts_no_gap_after_the_colon() {
    let mut cx = TestAppContext::single();
    let vcx = guest(&mut cx);
    let texts = read_texts(&tree(vcx), "接続先");
    assert_eq!(texts, ["接続先：Sid’s iMac"]);
}
