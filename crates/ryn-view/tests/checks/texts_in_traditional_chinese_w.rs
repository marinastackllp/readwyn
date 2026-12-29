use crate::directions_in_sentences::{stays_whole, texts};
use ryn_api::SyncDirection;
use ryn_view::sync::direction_title;

fn traditional_chinese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "zh-Hant".to_owned(),
        wanted: "zh-Hant".to_owned(),
    });
    assert_eq!(ryn_text::language(), "zh-Hant");
}

#[test]
fn each_direction_in_a_sentence_stays_whole() {
    ryn_test_rules::own_process!();
    traditional_chinese();
    let name = direction_title(SyncDirection::FromDevice);
    assert_eq!(name, "裝置\u{a0}→\u{a0}Readwyn");
    assert_eq!(
        ryn_api::text_units::joined_text(name),
        "裝\u{2060}置\u{a0}→\u{a0}Readwyn"
    );
    for (key, direction, text) in texts() {
        let name = direction_title(direction);
        let shown = ryn_api::text_units::joined_text(name);
        assert!(stays_whole(&shown), "{shown:?}");
        assert!(
            text.contains(&shown),
            "{key}: {text:?} has the name {shown:?}"
        );
    }
}
