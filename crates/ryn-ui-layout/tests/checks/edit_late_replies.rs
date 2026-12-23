//! A reply that comes to the sheet "Edit details" after a newer choice of the user changes
//! nothing, also if the sheet that asked is closed and another one is open.

use crate::common;

use common::*;
use gpui::{ClipboardItem, Context, Entity, Image, ImageFormat, TestAppContext, Window};
use ryn_api::{MetadataLookup, SpineOrigin, SpinePreview};
use ryn_ui::LibraryWindow;

fn reopen(v: &mut LibraryWindow, window: &mut Window, cx: &mut Context<LibraryWindow>) {
    v.close_edit(window, cx);
    assert!(v.edit_form().is_none(), "the sheet closed");
    v.open_edit(window, cx);
    assert!(v.edit_form().is_some(), "another sheet is open");
}

/// The sheet of a book, with an image on the clipboard.
fn sheet_with_an_image(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut gpui::VisualTestContext) {
    let mut fake = middlemarch_on_shelves();
    fake.spine_preview = Some(SpinePreview {
        bytes: Vec::new(),
        extension: "png".into(),
        width: 96,
        height: 480,
        origin: SpineOrigin::Chosen,
    });
    fake.metadata = Some(MetadataLookup {
        page_count: Some(904),
        ..MetadataLookup::default()
    });
    let (view, vcx) = open_page(cx, fake);
    vcx.write_to_clipboard(ClipboardItem::new_image(&Image::from_bytes(
        ImageFormat::Png,
        b"png".to_vec(),
    )));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    (view, vcx)
}

#[test]
fn a_late_cover_does_not_undo_remove_cover() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_with_an_image(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.paste_cover(cx);
        v.set_cover(None, None, cx);
    });
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.edit_form().unwrap().cover, Some(None));
    });
}

#[test]
fn a_reply_to_a_closed_sheet_does_not_change_the_next_sheet_of_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_with_an_image(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.paste_cover(cx);
        reopen(v, window, cx);
        v.set_cover(None, None, cx);
    });
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.edit_form().unwrap().cover, Some(None));
    });

    update(&view, vcx, |v, window, cx| {
        v.paste_cover(cx);
        v.paste_spine(cx);
        v.fetch_into_edit(window, cx);
        reopen(v, window, cx);
    });
    settle(vcx);
    view.read_with(vcx, |v, _| {
        let form = v.edit_form().unwrap();
        assert_eq!(form.cover, None);
        assert_eq!(form.spine, None);
        assert_eq!(form.fetched, None);
        assert_eq!(form.changes(), 0);
    });
}
