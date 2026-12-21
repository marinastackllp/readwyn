//! The words of the Sync screen and of the review (`docs/ui/accessibility.md`, "The robots").

use super::*;
use ryn_api::{BookId, DeviceConnection, HighlightColor, HighlightVersion, SyncField};

fn at(s: &str) -> Timestamp {
    Timestamp::parse_rfc3339(s).unwrap()
}

fn row(id: u32, item: SyncItem) -> SyncRow {
    SyncRow {
        id,
        book: BookId(1),
        book_title: "A Little Life".into(),
        item,
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

fn highlight(note: Option<&str>) -> SyncItem {
    SyncItem::AddHighlight {
        text: "The text".into(),
        version: HighlightVersion {
            note: note.map(str::to_owned),
            color: HighlightColor::Yellow,
        },
    }
}

fn clara() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: "/Volumes/KOBOeReader".into(),
        model: Some("Kobo Clara 2E".into()),
        firmware: Some("4.41.23145".into()),
        key: Some("kobo:1".into()),
        connection: DeviceConnection::Usb,
        free_bytes: Some(11_200_000_000),
        book_count: Some(34),
        ..Default::default()
    }
}

/// The line of a book says the kinds of its changes, with their counts, in the order of
/// their first change, not only "A Little Life, 17 changes". A highlight that merging keeps
/// is no change.
#[test]
fn the_line_of_a_book_says_the_kinds_of_its_changes() {
    let progress = SyncItem::Field {
        field: SyncField::Progress,
        from: Some("18%".into()),
        to: "22%".into(),
    };
    let kept = SyncItem::TargetOnlyHighlight {
        text: "Only here".into(),
        version: HighlightVersion {
            note: None,
            color: HighlightColor::Blue,
        },
    };
    let rows = [
        row(1, progress),
        row(2, highlight(None)),
        row(3, highlight(Some("A note"))),
        row(4, highlight(None)),
        row(5, kept),
    ];
    let rows: Vec<&SyncRow> = rows.iter().collect();
    let kinds = group_kinds_spoken(&rows, true);
    assert_eq!(kinds, "progress, 2 highlights, 1 note");
    assert_eq!(
        review_book_line_spoken("A Little Life", "4 changes · 1 kept", &kinds),
        "A Little Life, 4 changes · 1 kept: progress, 2 highlights, 1 note"
    );
    // Without merging, the highlight that only the target has is deleted: a change.
    assert_eq!(
        group_kinds_spoken(&rows, false),
        "progress, 3 highlights, 1 note"
    );
    assert_eq!(
        review_book_line_spoken("A Little Life", "", ""),
        "A Little Life"
    );
}

/// "syncing since 2\u{a0}Dec\u{a0}2026" sounds like a sync that still runs. The drawn line keeps its
/// words; "Eject device" says the date of the first sync as a sync that happened.
#[test]
fn the_device_says_the_date_of_its_first_sync_as_a_sync_that_happened() {
    let registered = RegisteredDevice {
        key: "kobo:1".into(),
        model: Some("Kobo Clara 2E".into()),
        volume: "KOBOeReader".into(),
        first_seen: at("2024-03-14T10:00:00Z"),
    };
    let well = device_well(&clara(), Some(&registered), None, 0);
    assert!(
        well.facts.ends_with("syncing since 14\u{a0}Mar\u{a0}2024"),
        "{}",
        well.facts
    );
    let said = device_spoken(&well);
    assert!(!said.contains("syncing since"), "{said}");
    assert!(
        said.contains("synced with Readwyn since 14\u{a0}Mar\u{a0}2024"),
        "{said}"
    );
    assert!(said.contains("34 books on the device"), "{said}");
}

/// The merge option says what On and Off do, in the words of the library and of the device,
/// not only what Off does ("on the target ends up exactly like the source"), also while it
/// is on.
#[test]
fn the_merge_option_says_what_on_and_off_do_in_the_words_of_the_device() {
    for direction in [
        None,
        Some(SyncDirection::FromDevice),
        Some(SyncDirection::ToDevice),
    ] {
        let said = merge_spoken(direction, "Kobo");
        assert!(said.starts_with("On "), "{said}");
        assert!(said.contains("Off "), "{said}");
        assert!(said.contains("Kobo"), "{said}");
        assert!(said.contains("library"), "{said}");
        assert!(!said.contains("target"), "{said}");
        assert!(!said.contains("source"), "{said}");
    }
}
