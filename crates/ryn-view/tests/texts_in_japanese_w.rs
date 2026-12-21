//! The forms of Japanese that the code makes, the fault W15 of the second Windows review
//! (`docs/ui/text.md`, "The check of the screens in each language"): the name of a
//! direction in a sentence never breaks. The language of a process is set once, before its
//! first text, so these tests have a binary of their own.

mod directions_in_sentences;

use directions_in_sentences::{stays_whole, texts};
use ryn_api::{BookId, SyncDirection, SyncField, SyncItem, SyncRow, Timestamp};
use ryn_view::sync::{RowHint, direction_title, row_hint};

fn japanese() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ja".to_owned(),
        wanted: "ja".to_owned(),
    });
    assert_eq!(ryn_text::language(), "ja");
}

/// W15: the hint of a value that moves back names the direction "デバイス → Readwyn", the
/// label of its tab. On Windows the line broke inside "デバイス": the no-break spaces beside
/// "→" hold only the characters beside them. The whole name stays on one line.
#[test]
fn the_direction_in_the_hint_of_a_value_that_moves_back_stays_whole() {
    japanese();
    let row = SyncRow {
        id: 1,
        book: BookId(1),
        book_title: "Middlemarch".into(),
        item: SyncItem::Field {
            field: SyncField::Progress,
            from: Some("22% · ~p. 196".into()),
            to: "18%".into(),
        },
        target_newer: false,
        target_modified: None,
        moves_back: true,
        device_ahead: false,
    };
    let now = Timestamp::parse_rfc3339("2026-10-17T10:00:00Z").unwrap();
    let Some(RowHint::Warn(hint)) = row_hint(&row, true, SyncDirection::ToDevice, "Kobo", now)
    else {
        panic!("a value that moves back has a warning");
    };
    let name = ryn_text::text!("sync-rules-device-app");
    assert_eq!(name, "デバイス\u{a0}→\u{a0}Readwyn");
    let shown = "デ\u{2060}バ\u{2060}イ\u{2060}ス\u{a0}→\u{a0}Readwyn";
    assert!(stays_whole(shown));
    assert!(hint.contains(shown), "{hint:?} has the name {shown:?}");
}

/// W15 on Linux and Windows: each message that names a direction in a sentence keeps the
/// whole name on one line. The alert of a restore broke "先にデバイ" / "ス → Readwynの同期…"
/// (settings-ereaders-restore, Linux p6).
#[test]
fn each_direction_in_a_sentence_stays_whole() {
    japanese();
    assert_eq!(
        direction_title(SyncDirection::ToDevice),
        "Readwyn\u{a0}→\u{a0}デバイス"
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
