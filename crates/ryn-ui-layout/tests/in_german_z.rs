//! The book page and the library with a device in German: the faults Z2 and Z6 of the first
//! review of the other languages (`docs/ui/text.md`, "The check of the screens in each
//! language"). A German text is longer than English: each screen changes its layout, not
//! the text. The language of a process is set once, before its first text, so these tests
//! have a binary of their own. Each test sets German at its start: the call is a no-op
//! after the first.
//!
//! The text of these tests is 0.6 em a letter.

mod common;

use std::path::PathBuf;

use common::*;
use gpui::accesskit::Role;
use gpui::{Modifiers, TestAppContext};
use ryn_api::*;
use ryn_view::state::BookTab;

fn in_german() {
    ryn_text::set_language(ryn_text::Decision {
        language: "de".to_owned(),
        wanted: "de".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "de",
        "the texts of this process are German"
    );
}

/// Z2: the two actions of a ready audiobook ("In der Leseansicht anhören", "Entfernen …")
/// stay in the cover column: "Entfernen …" wraps under the first action, and its text lines
/// up with the text above it, as the text of the first action does.
#[test]
fn the_actions_of_an_audiobook_stay_in_the_cover_column() {
    in_german();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Overview, w, cx)
    });
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book is on screen");
        v.state.apply_audiobook(
            &target,
            AudiobookState::Ready {
                bytes: 290_000_000,
                voice: "natural-heart".into(),
            },
        );
        cx.notify();
    });
    let block = bounds(vcx, "book-audiobook");
    let listen = bounds(vcx, "audiobook-listen");
    let remove = bounds(vcx, "audiobook-remove");
    for action in [listen, remove] {
        assert!(
            f(action.right()) <= f(block.right()) + 0.5,
            "{action:?} in {block:?}"
        );
    }
    assert!(
        f(remove.top()) >= f(listen.bottom()) - 0.5,
        "{remove:?} under {listen:?}"
    );
    assert_eq!(
        f(remove.left()) - f(block.left()),
        -6.,
        "{remove:?} in {block:?}"
    );
}

/// Z6: the send button over a cover says where the book goes ("An Kobo senden"): a label
/// that does not fit one line wraps to a second line, and the button grows up over the
/// cover.
#[test]
fn the_send_button_over_a_cover_names_the_device() {
    in_german();
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    fake.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from("/Volumes/KOBOeReader"),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    let at = bounds(vcx, "tile 2").center();
    vcx.simulate_mouse_move(at, None, Modifiers::none());
    settle(vcx);
    let tile = bounds(vcx, "tile 2");
    let send = bounds(vcx, "tile-send 2");
    let label = ryn_text::text!("library-send-to", maker = "Kobo");
    assert!(
        names_of_role(vcx, Role::Button).contains(&label),
        "the button says “{label}”"
    );
    assert_eq!(f(send.left() - tile.left()), 8., "{send:?} in {tile:?}");
    assert_eq!(f(tile.right() - send.right()), 8., "{send:?} in {tile:?}");
    assert!(
        f(send.size.height) > 28.,
        "the label wraps to a second line: {send:?}"
    );
}
