use std::sync::Arc;

use crate::common::*;
use gpui::TestAppContext;
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

#[test]
fn the_separator_dot_of_open_now_stays_on_the_line_of_the_name() {
    ryn_test_rules::own_process!();
    in_language("de");
    for width in [880., 700.] {
        let mut cx = TestAppContext::single();
        let mut backend = Fake::new(vec![]);
        backend.libraries = vec![library("home", "Home library"), library("kids", "Kids")];
        cx.update(|cx| {
            ryn_ui::install(cx);
            ryn_ui::theme::apply(Appearance::default(), cx);
            ryn_ui::shared::publish(
                ryn_ui::shared::Change::CurrentLibrary(Some(LibraryId("home".into()))),
                cx,
            );
        });
        let backend = Arc::new(backend);
        let (_view, vcx) = open_view(
            &mut cx,
            gpui::size(gpui::px(width), gpui::px(900.)),
            false,
            move |window, cx| SettingsWindow::new(backend, Tab::Libraries, window, cx),
        );
        let name = bounds(vcx, "library-name-text-0");
        let dot = bounds(vcx, "library-open-now-dot-0");
        let note = bounds(vcx, "library-open-now-0");
        assert!(
            f(dot.top()) < f(name.bottom()) && f(dot.left()) >= f(name.right()),
            "{width}: the dot {dot:?} after the name {name:?}"
        );
        assert!(
            f(note.top()) >= f(dot.bottom()) || f(note.left()) >= f(dot.right()),
            "{width}: the note {note:?} after the dot {dot:?}"
        );
    }
}
