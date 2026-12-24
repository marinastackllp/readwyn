use crate::common;

use common::*;
use gpui::{ClipboardItem, Context, Entity, Image, ImageFormat, TestAppContext, Window};
use ryn_api::{BookId, MetadataLookup, SpineOrigin, SpinePreview};
use ryn_ui::LibraryWindow;

fn reopen(v: &mut LibraryWindow, window: &mut Window, cx: &mut Context<LibraryWindow>) {
    v.close_edit(window, cx);
    assert!(v.edit_form().is_none(), "the sheet closed");
    v.open_edit(window, cx);
    assert!(v.edit_form().is_some(), "another sheet is open");
}

fn chosen_spine() -> Option<SpinePreview> {
    Some(SpinePreview {
        bytes: Vec::new(),
        extension: "png".into(),
        width: 96,
        height: 480,
        origin: SpineOrigin::Chosen,
    })
}

fn sheet_with_an_image(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut gpui::VisualTestContext) {
    let mut fake = middlemarch_on_shelves();
    fake.spine_preview = chosen_spine();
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

#[test]
fn an_image_chosen_for_a_closed_sheet_does_not_change_the_sheet_of_the_next_book() {
    let mut cx = TestAppContext::single();
    let mut fake = two_books();
    fake.spine_preview = chosen_spine();
    let sources = fake.cover_sources.clone();
    let (view, vcx) = open_page(&mut cx, fake);
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    update(&view, vcx, |v, _, cx| v.choose_cover(cx));
    update(&view, vcx, |v, _, cx| v.choose_spine(cx));
    let first = view.read_with(vcx, |v, _| v.edit_form().unwrap().book);

    update(&view, vcx, |v, window, cx| v.close_edit(window, cx));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    vcx.simulate_paths_answer(Ok(Some(vec!["/images/cover.png".into()])));
    vcx.simulate_paths_answer(Ok(Some(vec!["/images/spine.png".into()])));
    settle(vcx);

    view.read_with(vcx, |v, _| {
        let form = v.edit_form().unwrap();
        assert_ne!(form.book, first, "the sheet of the next book is open");
        assert_eq!(form.cover, None);
        assert_eq!(form.spine, None);
    });
    assert!(sources.lock().unwrap().is_empty());
}

#[test]
fn an_image_chosen_for_the_open_sheet_is_its_new_cover() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_with_an_image(&mut cx);
    update(&view, vcx, |v, _, cx| v.choose_cover(cx));
    vcx.simulate_paths_answer(Ok(Some(vec!["/images/cover.png".into()])));
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert!(matches!(v.edit_form().unwrap().cover, Some(Some(_))));
    });
}
