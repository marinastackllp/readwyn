use crate::common::*;

use gpui::TestAppContext;
use gpui::accesskit::Role;
use ryn_api::{Appearance, LibraryId};

use crate::library3d::with_two_libraries;

#[test]
fn a_damaged_library_says_so_and_another_library_opens() {
    let mut cx = TestAppContext::single();
    let mut fake = with_two_libraries();
    fake.unreadable_library = Some(LibraryId("home".into()));
    let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), 1280., 800.);
    let damaged = ryn_text::text!("core-library-damaged");
    let said = ryn_text::text!("library-list-not-updated", reason = damaged);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.library.current, Some(LibraryId("home".into())));
        assert_eq!(v.state.notices.message.as_deref(), Some(said.as_str()));
        assert!(!v.state.shows_welcome(), "it does not show as empty");
    });
    bounds(vcx, "toast-dismiss");

    click_on(vcx, "library-switcher");
    let nodes = tree(vcx);
    let (other, _) = nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::MenuItemRadio)
        .find(|(_, node)| name(&nodes, node).contains("Work library"))
        .expect("the switcher has the other library");
    a11y_press(vcx, *other);
    settle(vcx);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.library.current, Some(LibraryId("work".into())));
        assert!(!v.state.library.rows.is_empty(), "its books show");
    });
}
