//! The name of a page colour in Japanese: the fault W14 of the Windows captures
//! (`docs/ui/text.md`, "The check of the screens in each language"). The fonts of Windows
//! have other widths than the fonts of Linux, so the test takes the widths of each. The
//! language of a process is set once, before its first text, so these tests have a binary
//! of their own. Each test sets Japanese at its start: the call is a no-op after the first.

use ryn_text::text;

fn in_japanese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ja".to_owned(),
        wanted: "ja".to_owned(),
    });
    assert_eq!(ryn_text::language(), "ja", "the process is in Japanese");
}

/// The lines of the name of a page colour in its tile of the Text panel: 5 tiles and 4
/// gaps of 6 px in the 332 px inside the panel. Each kana is `kana` px wide.
fn page_name_lines(name: &str, kana: f32) -> Vec<String> {
    let tile = (ryn_ui::reader::text::TEXT_PANEL_WIDTH - 2. * 14. - 4. * 6.) / 5.;
    ryn_ui::fit::fit_lines(name, tile, usize::MAX, &mut |line| {
        line.chars().count() as f32 * kana
    })
}

/// W14: on Windows, a kana of Yu Gothic UI at 11.5 px is about 8.3 px wide, and 7 of the
/// 8 kana of "ハイコントラスト" fit the tile. The name broke as "ハイコントラス" / "ト":
/// one kana alone reads as a cut word. The last line keeps two kana. In Noto Sans CJK of
/// Linux (11.5 px a kana) the name keeps its lines.
#[test]
fn the_name_of_a_page_colour_leaves_no_kana_alone_on_its_last_line() {
    in_japanese();
    let name = text!("reader-settings-theme-high-contrast");
    assert_eq!(name, "ハイコントラスト");
    assert_eq!(page_name_lines(name, 8.3), ["ハイコントラ", "スト"]);
    assert_eq!(page_name_lines(name, 11.5), ["ハイコント", "ラスト"]);
}
