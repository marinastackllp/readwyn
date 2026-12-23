use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::state::BookTab;

fn shares(vcx: &mut VisualTestContext) -> bool {
    labeled(&tree(vcx), Role::Dialog, "Share your review").is_some()
}

#[test]
fn the_key_of_another_library_closes_the_sheet_share_your_review() {
    let mut cx = TestAppContext::single();
    let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
    book.review = Some("A calm book.".into());
    let mut fake = Fake::new(vec![book]);
    fake.libraries.push(library("work", "Work library"));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 1200.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, w, cx| {
        v.set_book_tab(BookTab::Review, w, cx)
    });
    click_on(vcx, "book-review-share");
    assert!(shares(vcx));
    for (key, library) in [("cmd-2", "work"), ("cmd-1", "home")] {
        press(vcx, &shortcut(key));
        settle(vcx);
        assert_eq!(
            view.read_with(vcx, |v, _| v.state.library.current.clone()),
            Some(LibraryId(library.into())),
            "the window keeps the keyboard focus"
        );
        assert!(!shares(vcx), "the sheet stays over {library}");
    }
}
