use ryn_text::text;

fn in_japanese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ja".to_owned(),
        wanted: "ja".to_owned(),
    });
    assert_eq!(ryn_text::language(), "ja", "the process is in Japanese");
}

fn page_name_lines(name: &str, kana: f32) -> Vec<String> {
    let tile = (ryn_ui::reader::text::TEXT_PANEL_WIDTH - 2. * 14. - 4. * 6.) / 5.;
    ryn_ui::fit::fit_lines(name, tile, usize::MAX, &mut |line| {
        line.chars().count() as f32 * kana
    })
}

/// At 11.5 px, a kana is about 8.3 px wide in Yu Gothic UI (Windows) and 11.5 px in Noto Sans CJK
/// (Linux).
#[test]
fn the_name_of_a_page_colour_leaves_no_kana_alone_on_its_last_line() {
    ryn_test_rules::own_process!();
    in_japanese();
    let name = text!("reader-settings-theme-high-contrast");
    assert_eq!(name, "ハイコントラスト");
    assert_eq!(page_name_lines(name, 8.3), ["ハイコントラ", "スト"]);
    assert_eq!(page_name_lines(name, 11.5), ["ハイコント", "ラスト"]);
}
