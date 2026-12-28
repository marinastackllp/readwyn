use crate::common::*;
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

#[test]
fn the_cover_of_the_merge_sheet_keeps_its_width_in_a_wider_column() {
    ryn_test_rules::own_process!();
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

#[test]
fn the_time_left_of_a_download_agrees_with_one_minute() {
    ryn_test_rules::own_process!();
    in_french();
    let mut cx = TestAppContext::single();
    let fake = with_source(two_books(), source_entries());
    fake.source.set_queue(book_queue(BookQueueState::Running));
    let (_view, vcx) = open_source(&mut cx, fake, LargerText::Off, 1280., 800.);
    look_at_queue(vcx);
    assert!(shows_words(vcx, "environ 1\u{a0}min restante"));
    assert!(!shows_words(vcx, "restantes"));
}
