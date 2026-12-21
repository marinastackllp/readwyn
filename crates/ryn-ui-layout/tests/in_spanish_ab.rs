//! Settings › Libraries in Spanish: the fault AB1 of the second review of the check of the
//! languages (`docs/ui/text.md`, "The check of the screens in each language"). A Spanish
//! text is longer than English: the screen changes its layout, not the text. The language
//! of a process is set once, before its first text, so these tests have a binary of their
//! own. Each test sets Spanish at its start: the call is a no-op after the first.
//!
//! The text of these tests is 0.6 em a letter.

mod common;

use std::sync::Arc;

use common::*;
use gpui::{TestAppContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

fn in_spanish() {
    ryn_text::set_language(ryn_text::Decision {
        language: "es".to_owned(),
        wanted: "es".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "es",
        "the texts of this process are Spanish"
    );
}

fn date(day: &str) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("{day}T12:00:00Z")).unwrap()
}

/// AB1: the buttons of a row of a library go to a line of their own before the text column
/// beside them gets narrower than 128 px (`settings::libraries::TEXT_MIN`). Before, the
/// buttons of the row Kids kept the line of the name while the column was as narrow as its
/// widest word, "liberación:", and the line "Nada que liberar · última liberación: 14 ago"
/// wrapped to one word a line. The rows of the capture `settings-libraries`, in each
/// width of the window from 860 px to 1240 px.
#[test]
fn the_buttons_of_a_library_go_under_a_text_column_that_gets_too_narrow() {
    in_spanish();
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    backend.libraries = vec![
        library("home", "Home library"),
        library("fiction", "Fiction archive"),
        library("kids", "Kids"),
    ];
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(backend);
    let (view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Libraries, window, cx)
    });
    vcx.simulate_resize(size(px(880.), px(900.)));
    settle(vcx);
    view.update_in(vcx, |view, _, cx| {
        let stats = [
            (
                "home",
                LibraryStats {
                    books: 412,
                    size_bytes: 18_400_000_000,
                    reclaimable_bytes: 140_000_000,
                    removed_books: 3,
                    compacted_at: Some(date("2026-09-02")),
                    volume: None,
                    had_books: true,
                },
            ),
            (
                "fiction",
                LibraryStats {
                    books: 1206,
                    size_bytes: 41_000_000_000,
                    reclaimable_bytes: 2_100_000_000,
                    removed_books: 40,
                    compacted_at: Some(date("2026-06-30")),
                    volume: Some("Shelf".into()),
                    had_books: true,
                },
            ),
            (
                "kids",
                LibraryStats {
                    books: 58,
                    size_bytes: 1_200_000_000,
                    compacted_at: Some(date("2026-08-14")),
                    had_books: true,
                    ..LibraryStats::default()
                },
            ),
        ];
        for (id, stats) in stats {
            view.state.stats.insert(LibraryId(id.into()), stats);
        }
        cx.notify();
    });
    settle(vcx);
    let rows = [
        ("library-text-0", "library-rename-0"),
        ("library-text-1", "library-rename-1"),
        ("library-text-2", "library-rename-2"),
    ];
    let mut beside = 0;
    for width in (860..=1240).step_by(20) {
        vcx.simulate_resize(size(px(width as f32), px(900.)));
        settle(vcx);
        for (text, rename) in rows {
            let (text, rename) = (bounds(vcx, text), bounds(vcx, rename));
            if f(rename.top()) >= f(text.bottom()) {
                continue;
            }
            beside += 1;
            assert!(
                f(text.size.width) >= 128. - 0.5,
                "a window of {width} px: the column {text:?} beside {rename:?}"
            );
        }
    }
    assert!(beside > 0, "a row keeps its buttons beside its text");
}
