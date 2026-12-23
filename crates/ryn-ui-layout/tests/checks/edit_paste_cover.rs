//! ⌘V (Ctrl+V) in the sheet "Edit details" while a text field has the focus: an image of the
//! clipboard is the new cover, and a text goes into the field.

use crate::common;

use common::*;
use gpui::{ClipboardItem, Image, ImageFormat, TestAppContext};
use ryn_api::CoverSource;

#[test]
fn the_paste_key_in_a_field_of_the_sheet_takes_an_image_as_the_cover() {
    let mut cx = TestAppContext::single();
    let books = middlemarch_on_shelves();
    let sources = books.cover_sources.clone();
    let (view, vcx) = open_page(&mut cx, books);
    press(vcx, &shortcut("cmd-e"));
    // The focus is in the field Title.
    vcx.simulate_input("New ");
    settle(vcx);
    let title = view.read_with(vcx, |v, _| v.edit_form().unwrap().values.title.clone());
    assert!(title.contains("New "), "{title:?}");

    // Not a real image: the backend of the test does not read it.
    let png = b"png".to_vec();
    vcx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(
        ImageFormat::Png,
        png.clone(),
    )));
    press(vcx, &shortcut("cmd-v"));
    assert_eq!(*sources.lock().unwrap(), [CoverSource::Pasted(png)]);
    view.read_with(vcx, |v, _| {
        let form = v.edit_form().unwrap();
        assert!(form.cover.is_some(), "the sheet has a new cover");
        assert_eq!(form.values.title, title);
    });
}

#[test]
fn the_paste_key_in_a_field_of_the_sheet_keeps_the_cover_for_a_text() {
    let mut cx = TestAppContext::single();
    let books = middlemarch_on_shelves();
    let sources = books.cover_sources.clone();
    let (view, vcx) = open_page(&mut cx, books);
    press(vcx, &shortcut("cmd-e"));
    // Nothing on the clipboard: the field says nothing about a missing image.
    press(vcx, &shortcut("cmd-v"));
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert_eq!(message, None);
    vcx.write_to_clipboard(ClipboardItem::new_string("A Study".into()));
    press(vcx, &shortcut("cmd-v"));
    assert!(sources.lock().unwrap().is_empty());
    view.read_with(vcx, |v, _| {
        let form = v.edit_form().unwrap();
        assert!(form.cover.is_none());
        assert!(
            form.values.title.contains("A Study"),
            "{:?}",
            form.values.title
        );
    });
}
