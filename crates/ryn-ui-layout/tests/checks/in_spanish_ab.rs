use std::sync::Arc;

use crate::common::*;
use gpui::{TestAppContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

fn date(day: &str) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("{day}T12:00:00Z")).unwrap()
}

#[test]
fn the_buttons_of_a_library_go_under_a_text_column_that_gets_too_narrow() {
    ryn_test_rules::own_process!();
    in_language("es");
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
    let (view, vcx) = open_view(
        &mut cx,
        gpui::size(gpui::px(880.), gpui::px(900.)),
        false,
        move |window, cx| SettingsWindow::new(backend, Tab::Libraries, window, cx),
    );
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
    let mut beside = Vec::new();
    for width in [860., 900., 940., 980., 1000., 1020., 1240.] {
        vcx.simulate_resize(size(px(width), px(900.)));
        settle(vcx);
        for (text, rename) in rows {
            let (text, rename) = (bounds(vcx, text), bounds(vcx, rename));
            if f(rename.top()) >= f(text.bottom()) {
                continue;
            }
            beside.push(width);
            assert!(
                f(text.size.width) >= 128. - 0.5,
                "a window of {width} px: the column {text:?} beside {rename:?}"
            );
        }
    }
    assert!(
        !beside.contains(&860.) && beside.contains(&1240.),
        "the buttons are under the text in a narrow window and beside it in a wide window: {beside:?}"
    );
}
