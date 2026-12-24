use ryn_api::BookId;

use super::*;

#[test]
fn a_word_with_an_earlier_date_shows_the_word_and_both_dates() {
    let at = |s: &str| Timestamp::parse_rfc3339(s).unwrap();
    let row = SyncRow {
        id: 1,
        book: BookId(1),
        book_title: "Klara and the Sun".into(),
        item: SyncItem::UpdateWord {
            word: "perfunctory".into(),
            from: at("2026-10-18T12:00:00Z"),
            to: at("2026-03-02T12:00:00Z"),
        },
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    };
    let content = row_content(&row, true, SyncDirection::FromDevice, "Kobo");
    let shown = format!("{content:?}").replace("\\u{a0}", " ");
    for part in ["perfunctory", "18 Oct 2026", "2 Mar 2026"] {
        assert!(shown.contains(part), "no {part:?} in {shown}");
    }
    let (kind, field) = row.change(true);
    assert_eq!(
        review_change_spoken(kind, field, &content, None).replace('\u{a0}', " "),
        "Word, changed: perfunctory, 18 Oct 2026 to 2 Mar 2026"
    );
}
