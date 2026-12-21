//! The merge sheet in French: the fault AD1 of the third review of the other languages
//! (`docs/ui/text.md`, "The check of the screens in each language"). A French text is
//! longer than English: each screen changes its layout, not the text. The language of a
//! process is set once, before its first text, so these tests have a binary of their own.
//! Each test sets French at its start: the call is a no-op after the first.
//!
//! The text of these tests is 0.6 em a letter.

mod common;

use common::*;
use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::*;
use ryn_text::text;
use ryn_ui::window::Menu;

fn in_french() {
    ryn_text::set_language(ryn_text::Decision {
        language: "fr".to_owned(),
        wanted: "fr".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "fr",
        "the texts of this process are French"
    );
}

/// AD1: "Changer la couverture" makes the cover column of the merge sheet wider than the
/// cover, and the cover keeps its width of 170 px: the title on a cover without an image
/// wraps inside the cover, not across the column.
#[test]
fn the_cover_of_the_merge_sheet_keeps_its_width_in_a_wider_column() {
    in_french();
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
    let change = find_node(vcx, Role::Button, label)
        .unwrap_or_else(|| panic!("no button {label:?}"))
        .bounds()
        .expect("the bounds of the button");
    assert!(
        change.x1 - change.x0 > 170.5,
        "the column is wider than the cover: {change:?}"
    );
    let cover = bounds(vcx, "merge-cover");
    assert!(
        (f(cover.size.width) - 170.).abs() < 0.5,
        "the cover is 170 px wide: {cover:?}"
    );
    assert!(
        (f(cover.left()) - change.x0 as f32).abs() < 0.5,
        "the cover stays at the left of the column: {cover:?}, {change:?}"
    );
}
