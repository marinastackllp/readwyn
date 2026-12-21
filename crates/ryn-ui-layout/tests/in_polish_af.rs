//! Polish: the faults AF1, AF2, and AF3 of the fourth review of the other languages
//! (`docs/ui/text.md`, "The check of the screens in each language"). Each is a text that
//! broke inside a word. A Polish text is longer than English: each widget changes its
//! layout, not the text. The language of a process is set once, before its first text, so
//! these tests have a binary of their own. Each test sets Polish at its start: the call is
//! a no-op after the first.
//!
//! The text of these tests is 0.6 em a letter.

mod common;

use std::sync::Arc;

use common::*;
use gpui::{Bounds, LineFragment, Pixels, TestAppContext, px, size};
use ryn_api::*;
use ryn_text::text;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

fn in_polish() {
    ryn_text::set_language(ryn_text::Decision {
        language: "pl".to_owned(),
        wanted: "pl".to_owned(),
    });
    assert_eq!(
        ryn_text::language(),
        "pl",
        "the texts of this process are Polish"
    );
}

/// The width of `text` at `size` px in the text system of the tests.
fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

/// True if `inner` is inside `outer` from side to side, with half a pixel of play.
fn across(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    f(inner.left()) + 0.5 >= f(outer.left()) && f(inner.right()) <= f(outer.right()) + 0.5
}

/// AF1: the name of a style ("Kompaktowy") is wider than its tile. It gets smaller and
/// stays one line inside the tile: it does not break inside the word ("Kompaktow" / "y").
#[test]
fn a_style_name_wider_than_its_tile_gets_smaller_and_stays_whole() {
    in_polish();
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx)
    });
    let compact = ReaderStyle::ALL
        .iter()
        .position(|s| *s == ReaderStyle::Compact)
        .expect("the style Compact");
    let label = ReaderStyle::Compact.label();
    let tile = bounds(vcx, leak(format!("reader-choice Style {compact}")));
    // The room of the name: the tile without its borders and the padding of the name.
    let room = f(tile.size.width) - 2. - 8.;
    assert!(
        width_of(label, 11.5) > room,
        "{label:?} is wider than the room of its tile ({room} px), as in the font of Linux"
    );
    for n in 0..ReaderStyle::ALL.len() {
        let tile = bounds(vcx, leak(format!("reader-choice Style {n}")));
        let name = bounds(vcx, leak(format!("reader-style-name {n}")));
        assert!(across(name, tile), "style {n}: {name:?} in {tile:?}");
        assert!(
            f(name.size.height) <= 15.5,
            "style {n}: the one word of the name is one line: {name:?}"
        );
    }
}

/// AF2: an upper-case kicker ("TWOJA NAJSZYBCIEJ UKOŃCZONA KSIĄŻKA" of the story) has hair
/// spaces between its letters (`theme::tracked`). Its lines break only after a space, at
/// each width that holds its widest word and the spacing after the word: never inside a
/// word ("KSIĄŻK" / "A"). A hair space is 0.6 em here.
#[test]
fn a_tracked_kicker_breaks_only_after_a_space() {
    in_polish();
    let cx = TestAppContext::single();
    let kicker = ryn_ui::theme::KICKER;
    let set = kicker.set(text!("stats-rules-your-fastest-finish"));
    let plain = set.replace(['\u{200A}', '\u{2060}'], "");
    assert!(plain.contains("KSIĄŻKA"), "{plain:?}");
    let widest = plain
        .split(' ')
        .map(|word| kicker.set(word))
        .map(|word| word.chars().filter(|c| *c != '\u{2060}').count() as f32)
        .fold(0., f32::max)
        * 0.6
        * kicker.size;
    cx.update(|cx| {
        let font = gpui::font(kicker.family);
        let mut wrapper = cx.text_system().line_wrapper(font, px(kicker.size));
        // The spacing after a word: two gaps of `tracked` before the space.
        let after = ryn_ui::theme::tracked("A B", kicker.tracking)
            .matches('\u{200A}')
            .count();
        let mut width = (widest + after as f32 * 0.6 * kicker.size).ceil();
        let mut wrapped = false;
        while width < widest * 4. {
            let boundaries: Vec<_> = wrapper
                .wrap_line(&[LineFragment::text(&set)], px(width))
                .collect();
            for boundary in &boundaries {
                let before = set[..boundary.ix].chars().last();
                assert_eq!(
                    before,
                    Some(' '),
                    "at {width} px a line starts with {:?}",
                    set[boundary.ix..].replace(['\u{200A}', '\u{2060}'], "")
                );
            }
            wrapped |= !boundaries.is_empty();
            width += 7.;
        }
        assert!(wrapped, "the kicker wraps at some width");
    });
}

/// AF3: the label of the menu of the page turn is at least as wide as its widest word and
/// wraps only at a space; the menu button and the list of the animations follow it. The
/// fault showed with "Przewracanie stron", wider than the 72 px of the label; the word fix
/// P8 of round 4 renamed the label "Animacja", so the test keeps the rule for any label.
#[test]
fn the_label_of_the_page_turn_menu_keeps_its_words() {
    in_polish();
    let mut cx = TestAppContext::single();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(two_books());
    let (_view, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Reading, window, cx));
    vcx.simulate_resize(size(px(880.), px(1000.)));
    settle(vcx);
    let label_text = text!("settings-reading-animation");
    let widest = label_text
        .split(' ')
        .map(|word| width_of(word, 12.5))
        .fold(0., f32::max);
    let label = bounds(vcx, "settings-turn-label");
    assert!(
        f(label.size.width) + 0.5 >= widest,
        "the label {label:?} holds its widest word ({widest} px)"
    );
    assert!(
        f(label.size.height) <= 2. * 17. + 0.5,
        "the label wraps at its space only: {label:?}"
    );
    let list = bounds(vcx, "settings-turn-animations");
    assert!(
        f(list.left()) >= f(label.right()),
        "the list {list:?} follows the label {label:?}"
    );
}
