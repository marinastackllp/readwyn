//! Settings › Libraries in German, the fault Y7 of the review of German (`docs/ui/text.md`,
//! "The check of the screens in each language"): "· jetzt geöffnet" after the name of the
//! open library wraps under the name, and its line started with the separator dot. The dot
//! stays on the line of the name (`docs/ui/text.md`, "Line breaks"). The language of a
//! process is set once, before its first text, so this test has a binary of its own.

mod common;

use std::sync::Arc;

use common::*;
use gpui::{TestAppContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

fn in_german() {
    ryn_text::set_language(ryn_text::Decision {
        language: "de".to_owned(),
        wanted: "de".to_owned(),
    });
    assert_eq!(ryn_text::language(), "de", "the process is in German");
}

#[test]
fn the_separator_dot_of_open_now_stays_on_the_line_of_the_name() {
    in_german();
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
        let (_view, vcx) = cx.add_window_view(move |window, cx| {
            SettingsWindow::new(backend, Tab::Libraries, window, cx)
        });
        vcx.simulate_resize(size(px(width), px(900.)));
        settle(vcx);
        let name = bounds(vcx, "library-name-text-0");
        let dot = bounds(vcx, "library-open-now-dot-0");
        let note = bounds(vcx, "library-open-now-0");
        // The dot is on the line of the name, after it.
        assert!(
            f(dot.top()) < f(name.bottom()) && f(dot.left()) >= f(name.right()),
            "{width}: the dot {dot:?} after the name {name:?}"
        );
        // The note follows the dot on its line, or starts the next line: no line starts
        // with the dot.
        assert!(
            f(note.top()) >= f(dot.bottom()) || f(note.left()) >= f(dot.right()),
            "{width}: the note {note:?} after the dot {dot:?}"
        );
    }
}
