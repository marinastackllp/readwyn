use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::state::BookTab;

fn shape(vcx: &mut VisualTestContext, name: &str) -> Option<(Role, String)> {
    let chosen = labeled(&tree(vcx), Role::RadioButton, name)
        .is_some_and(|node| node.toggled() == Some(gpui::accesskit::Toggled::True));
    chosen.then(|| (Role::RadioButton, name.to_owned()))
}

#[test]
fn the_arrow_keys_and_escape_work_after_a_change_of_the_shape_of_a_shared_review() {
    let mut cx = TestAppContext::single();
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.review = Some("A calm book.".into());
    let (view, vcx) = open(
        &mut cx,
        Fake::new(vec![book]),
        Appearance::default(),
        1280.,
        1200.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Review, w, cx)
    });
    click_on(vcx, "book-review-share");
    assert!(tab_to_role_named(vcx, Role::RadioButton, "Portrait"));

    for (key, name) in [("right", "Wide"), ("left", "Portrait"), ("right", "Wide")] {
        press(vcx, key);
        let chosen = shape(vcx, name);
        assert!(chosen.is_some(), "{key} chooses {name}");
        assert_eq!(focused(vcx), chosen, "the focus goes with the shape");
    }
    press(vcx, "escape");
    assert!(
        labeled(&tree(vcx), Role::Dialog, "Share your review").is_none(),
        "Escape closes the sheet"
    );
}
