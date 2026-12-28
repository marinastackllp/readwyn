use crate::common::*;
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

#[test]
fn the_pages_field_shows_the_estimate_in_the_words_of_the_language() {
    ryn_test_rules::own_process!();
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
        guest_sees: Default::default(),
    };
    let (_view, vcx) = open(cx, fake, Appearance::default(), 1280., 1400.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    vcx
}

#[test]
fn the_guest_card_puts_no_gap_after_the_colon() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let vcx = guest(&mut cx);
    let texts = read_texts(&tree(vcx), "接続先");
    assert_eq!(texts, ["接続先：Sid’s iMac"]);
}
