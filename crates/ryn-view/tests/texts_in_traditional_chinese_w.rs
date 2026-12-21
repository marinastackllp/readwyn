//! The forms of Traditional Chinese that the code makes, the fault W15 of the second
//! Windows review (`docs/ui/text.md`, "The check of the screens in each language"): the
//! name of a direction in a sentence never breaks. The language of a process is set once,
//! before its first text, so these tests have a binary of their own.

mod directions_in_sentences;

use directions_in_sentences::{stays_whole, texts};
use ryn_api::SyncDirection;
use ryn_view::sync::direction_title;

fn traditional_chinese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "zh-Hant".to_owned(),
        wanted: "zh-Hant".to_owned(),
    });
    assert_eq!(ryn_text::language(), "zh-Hant");
}

/// W15: each message that names a direction in a sentence keeps the whole name on one line.
/// The alert of a restore broke "請先同步「裝" / "置 → Readwyn」。" (settings-ereaders-restore,
/// Linux p6).
#[test]
fn each_direction_in_a_sentence_stays_whole() {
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
