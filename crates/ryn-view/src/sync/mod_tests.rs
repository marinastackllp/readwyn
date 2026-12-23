use super::*;
use ryn_api::ChangeKind;
use ryn_api::{BookId, DeviceConnection, HighlightVersion, LeftOutRow, SyncField};

fn at(s: &str) -> Timestamp {
    Timestamp::parse_rfc3339(s).unwrap()
}

fn counts(from: (u32, u32), to: (u32, u32)) -> SyncCounts {
    SyncCounts {
        from_device: ChangeCount {
            changes: from.0,
            books: from.1,
        },
        to_device: ChangeCount {
            changes: to.0,
            books: to.1,
        },
    }
}

fn row(item: SyncItem) -> SyncRow {
    SyncRow {
        id: 1,
        book: BookId(1),
        book_title: "Middlemarch".into(),
        item,
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

/// The facts of the cards of a device of `maker` that lacks `lacks`, with the open
/// library "the library".
fn facts<'a>(maker: &'a str, lacks: &'a [DeviceFeature]) -> CardFacts<'a> {
    CardFacts {
        maker,
        known_maker: true,
        kind: match maker {
            "Kindle" => ryn_api::DeviceKind::Kindle,
            "Tolino" => ryn_api::DeviceKind::AndroidTolino,
            _ => ryn_api::DeviceKind::Kobo,
        },
        lacks,
        library: "the library",
        adding: false,
        shares_no_book: false,
    }
}

fn clara() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: "/Volumes/KOBOeReader".into(),
        model: Some("Kobo Clara 2E".into()),
        firmware: Some("4.41.23145".into()),
        art: Some("kobo-386".into()),
        key: Some("kobo:1".into()),
        connection: DeviceConnection::Usb,
        free_bytes: Some(11_200_000_000),
        capacity_bytes: Some(16_000_000_000),
        book_count: Some(34),
        ..Default::default()
    }
}

#[test]
fn the_direction_cards_count_their_changes_before_a_review() {
    let now = at("2026-10-17T09:12:00Z");
    let [from, to] = direction_cards(Some(counts((8, 3), (5, 4))), None, &facts("Kobo", &[]), now);
    assert_eq!(from.title, "Device → Readwyn");
    assert_eq!(
        from.text,
        "Bring progress, status, rating, time read, highlights, notes, shelves and My Words from the Kobo into the library."
    );
    assert_eq!(from.button, "Review 8 changes");
    assert!(!from.done && !from.next);
    assert_eq!(to.button, "Review 5 changes");
    assert_eq!(
        to.text,
        "Send progress, status, rating, time read, highlights, notes, shelves and My Words from the library to the Kobo."
    );
    let [from, _] = direction_cards(None, None, &facts("Kobo", &[]), now);
    assert_eq!((from.count, from.button.as_str()), (None, "Review"));
    assert_eq!(changes_text(1), "1 change");
    assert_eq!(in_books_text(1), "in 1 book");
    assert_eq!(in_books_text(3), "in 3 books");
}

/// "Review changes" of the sidebar opens the review of the first direction with changes,
/// not the Sync screen.
#[test]
fn review_changes_reviews_the_first_direction_with_changes() {
    let now = at("2026-10-17T09:12:30Z");
    let cards = direction_cards(Some(counts((8, 3), (5, 4))), None, &facts("Kobo", &[]), now);
    assert_eq!(direction_to_review(&cards), Some(SyncDirection::FromDevice));
    let cards = direction_cards(Some(counts((0, 0), (5, 4))), None, &facts("Kobo", &[]), now);
    assert_eq!(direction_to_review(&cards), Some(SyncDirection::ToDevice));
    let cards = direction_cards(None, None, &facts("Kobo", &[]), now);
    assert_eq!(
        direction_to_review(&cards),
        Some(SyncDirection::FromDevice),
        "a card that still counts"
    );
    let cards = direction_cards(Some(counts((0, 0), (0, 0))), None, &facts("Kobo", &[]), now);
    assert_eq!(direction_to_review(&cards), None, "up to date");
    let applied = AppliedSync {
        library: LibraryId("main".into()),
        device: "/Volumes/KOBOeReader".into(),
        direction: SyncDirection::FromDevice,
        changes: 7,
        unticked: 0,
        at: at("2026-10-17T09:12:00Z"),
        forward: Vec::new(),
    };
    let cards = direction_cards(
        Some(counts((1, 1), (4, 3))),
        Some(&applied),
        &facts("Kobo", &[]),
        now,
    );
    assert_eq!(
        direction_to_review(&cards),
        Some(SyncDirection::ToDevice),
        "the direction that was applied is up to date"
    );
}

#[test]
fn after_an_apply_its_card_is_up_to_date_and_the_other_comes_next() {
    let now = at("2026-10-17T09:12:30Z");
    let applied = AppliedSync {
        library: LibraryId("main".into()),
        device: "/Volumes/KOBOeReader".into(),
        direction: SyncDirection::FromDevice,
        changes: 7,
        unticked: 1,
        at: at("2026-10-17T09:12:00Z"),
        forward: Vec::new(),
    };
    let [from, to] = direction_cards(
        Some(counts((1, 1), (4, 3))),
        Some(&applied),
        &facts("Kobo", &[]),
        now,
    );
    assert!(from.done && !from.next);
    assert_eq!(from.text, "Applied 7 changes just now. 1 left unticked.");
    assert_eq!(from.button, "Review again");
    assert!(to.next && !to.done);
    assert_eq!(to.text, "Counted again after the last sync.");
    // The books whose progress came forward no longer move back (`SyncDone`).
    let forward = AppliedSync {
        forward: vec!["Middlemarch".into()],
        ..applied.clone()
    };
    let [_, to] = direction_cards(
        Some(counts((1, 1), (4, 3))),
        Some(&forward),
        &facts("Kobo", &[]),
        now,
    );
    assert_eq!(
        to.text,
        "Counted again after the last sync: Middlemarch no longer moves back."
    );
    let two = AppliedSync {
        forward: vec!["Middlemarch".into(), "Emma".into()],
        ..applied.clone()
    };
    let [_, to] = direction_cards(
        Some(counts((1, 1), (4, 3))),
        Some(&two),
        &facts("Kobo", &[]),
        now,
    );
    assert_eq!(
        to.text,
        "Counted again after the last sync: Middlemarch and Emma no longer move back."
    );
    assert_eq!(to.button, "Review 4 changes");
    let [_, to] = direction_cards(
        Some(counts((0, 0), (0, 0))),
        Some(&applied),
        &facts("Kobo", &[]),
        now,
    );
    assert!(to.done && !to.next);
    assert_eq!(to.button, "Review");
}

#[test]
fn the_device_box_names_the_device_and_its_facts() {
    let registered = RegisteredDevice {
        key: "kobo:1".into(),
        model: Some("Kobo Clara 2E".into()),
        volume: "KOBOeReader".into(),
        first_seen: at("2024-03-14T10:00:00Z"),
    };
    let well = device_well(&clara(), Some(&registered), None, 0);
    assert_eq!(well.title, "Kobo Clara 2E");
    assert_eq!(well.connection, "Connected over USB");
    assert_eq!(
        well.facts,
        "34 books on the device · 11.2 GB free · firmware 4.41 · syncing since 14\u{a0}Mar\u{a0}2024"
    );
    assert_eq!(
        device_well(&clara(), None, None, 0).facts,
        "34 books on the device · 11.2 GB free · firmware 4.41"
    );
    // In the App Sandbox, before the user gives access.
    let locked = DeviceInfo {
        needs_access: true,
        blocked: None,
        model: None,
        firmware: None,
        book_count: None,
        ..clara()
    };
    let well = device_well(&locked, None, None, 0);
    assert_eq!(well.title, "KOBOeReader");
    assert_eq!(well.connection, "Connected");
    assert_eq!(
        well.facts,
        "Readwyn can see the model and your books after you give access."
    );
    assert_eq!(free_text(820_000_000), "820 MB");
}

#[test]
fn a_book_only_on_the_device_shows_its_format_size_and_reading() {
    let mut book = DeviceBookInfo {
        title: "Emma".into(),
        author: Some("Jane Austen".into()),
        path: "Books/Emma.kepub.epub".into(),
        on_card: false,
        percent_read: Some(62.0),
        in_device_database: true,
        size: Some(1_100_000),
    };
    assert_eq!(
        device_book_facts(&book),
        "KEPUB · 1.1 MB · 62% read on the device"
    );
    book.percent_read = None;
    book.path = "Books/Daniel Deronda.epub".into();
    book.size = Some(2_000_000);
    assert_eq!(device_book_facts(&book), "EPUB · 2.0 MB · not opened");
    book.in_device_database = false;
    assert_eq!(
        device_book_facts(&book),
        "EPUB · 2.0 MB · not yet added by the device"
    );
    assert_eq!(initial("Emma"), "E");
    assert_eq!(initial("“The Kobo sampler”"), "T");
    assert_eq!(
        device_only_head(3, "Kobo Clara 2E", "Home library"),
        (
            "3 books on Kobo Clara 2E are not in Home library".to_owned(),
            0..7
        )
    );
    assert_eq!(device_only_head(1, "X", "Y").0, "1 book on X is not in Y");
}

#[test]
fn a_sync_time_is_local_and_as_near_as_it_is() {
    let now = at("2026-10-17T10:00:00Z");
    let offset = 2 * 3600;
    assert_eq!(
        sync_time(at("2026-10-17T07:12:00Z"), now, offset),
        "Today, 09:12"
    );
    assert_eq!(
        sync_time(at("2026-10-16T16:40:00Z"), now, offset),
        "Yesterday, 18:40"
    );
    assert_eq!(
        sync_time(at("2026-10-12T10:00:00Z"), now, offset),
        "12\u{a0}Oct"
    );
    // 23:30 UTC is already tomorrow two hours east.
    assert_eq!(
        sync_time(at("2026-10-16T23:30:00Z"), now, offset),
        "Today, 01:30"
    );
    assert_eq!(sync_day(at("2026-10-16T12:00:00Z"), now, 0), "yesterday");
}

#[test]
fn a_known_device_shows_its_books_and_its_syncs() {
    let now = at("2026-10-17T10:00:00Z");
    let device = KnownDevice {
        key: "kobo:1".into(),
        name: "Kobo Clara 2E".into(),
        custom_name: None,
        model: Some("Kobo Clara 2E".into()),
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: at("2024-03-14T10:00:00Z"),
        last_synced: Some(at("2026-10-17T09:12:00Z")),
        books: 34,
        connected: None,
    };
    assert_eq!(
        known_device_line(&device, now, 0),
        "34 books synced · syncing since 14\u{a0}Mar\u{a0}2024 · last synced today, 09:12"
    );
    assert_eq!(
        no_device_line(std::slice::from_ref(&device), at("2026-10-17T11:12:00Z")),
        "Last: Kobo Clara 2E, 2 h ago"
    );
    assert_eq!(
        no_device_line(&[], now),
        "Connect a Kobo or a Kindle with a USB cable"
    );
    assert_eq!(
        service_line(Some(at("2026-10-16T10:00:00Z")), now, 0),
        "Shelves, ratings, reviews and dates read · last synced yesterday"
    );
}

#[test]
fn a_recent_sync_shows_its_time_its_direction_and_its_result() {
    let now = at("2026-10-17T10:00:00Z");
    let mut record = SyncRecord {
        at: at("2026-10-17T09:10:00Z"),
        peer: "kobo:1".into(),
        name: "Kobo Clara 2E".into(),
        direction: Some(SyncDirection::FromDevice),
        changes: 4,
        unticked: 0,
        left_out: 1,
    };
    assert_eq!(
        recent_row(&record, now, 0),
        (
            "Today, 09:10".to_owned(),
            "Device → Readwyn".to_owned(),
            "4 changes applied · 1 left out".to_owned()
        )
    );
    record.direction = None;
    record.name = "Goodreads".into();
    record.changes = 2;
    record.at = at("2026-10-12T10:00:00Z");
    assert_eq!(
        recent_row(&record, now, 0),
        (
            "12\u{a0}Oct".to_owned(),
            "Readwyn ⇄ Goodreads".to_owned(),
            "2 books changed".to_owned()
        )
    );
}

#[test]
fn the_sidebar_card_counts_the_changes_of_both_directions() {
    assert_eq!(
        device_card_line(false, Some(counts((8, 3), (5, 4))), 0),
        "Connected · 13 changes to review"
    );
    assert_eq!(
        device_card_line(false, Some(counts((0, 0), (0, 0))), 0),
        "Connected · up to date"
    );
    assert_eq!(device_card_line(false, None, 0), "Connected");
    assert_eq!(device_card_line(true, None, 3), "Connected · needs access");
}

#[test]
fn a_device_with_books_that_the_library_lacks_is_not_up_to_date() {
    assert_eq!(
        device_card_line(false, Some(counts((0, 0), (0, 0))), 22),
        "Connected · 22 books not in this library"
    );
    assert_eq!(
        device_card_line(false, Some(counts((0, 0), (0, 0))), 1),
        "Connected · 1 book not in this library"
    );
    // The changes come first: they wait for a review.
    assert_eq!(
        device_card_line(false, Some(counts((2, 1), (0, 0))), 22),
        "Connected · 2 changes to review"
    );
}

#[test]
fn the_device_card_opens_sync_when_there_is_nothing_to_review() {
    assert_eq!(
        device_card_button(Some(counts((0, 0), (0, 0)))),
        "Open Sync"
    );
    assert_eq!(
        device_card_button(Some(counts((1, 1), (0, 0)))),
        "Review changes"
    );
    assert_eq!(device_card_button(None), "Review changes");
}

#[test]
fn review_changes_opens_the_direction_with_changes() {
    assert_eq!(review_direction(Some(counts((0, 0), (0, 0))), None), None);
    assert_eq!(review_direction(None, None), None);
    assert_eq!(
        review_direction(Some(counts((2, 1), (3, 1))), None),
        Some(SyncDirection::FromDevice)
    );
    assert_eq!(
        review_direction(Some(counts((0, 0), (3, 1))), None),
        Some(SyncDirection::ToDevice)
    );
    // After Device → Readwyn, Readwyn → Device comes next.
    let applied = AppliedSync {
        library: ryn_api::LibraryId("home".into()),
        device: "/Volumes/KOBOeReader".into(),
        direction: SyncDirection::FromDevice,
        changes: 7,
        unticked: 0,
        at: at("2026-10-17T09:12:00Z"),
        forward: Vec::new(),
    };
    assert_eq!(
        review_direction(Some(counts((1, 1), (3, 1))), Some(&applied)),
        Some(SyncDirection::ToDevice)
    );
    assert_eq!(
        review_direction(Some(counts((1, 1), (0, 0))), Some(&applied)),
        Some(SyncDirection::FromDevice)
    );
}

#[test]
fn an_up_to_date_card_still_says_what_it_carries() {
    let now = at("2026-10-17T09:12:00Z");
    let lacks = [
        DeviceFeature::Model,
        DeviceFeature::Status,
        DeviceFeature::Rating,
        DeviceFeature::TimeSpent,
        DeviceFeature::HighlightsToDevice,
        DeviceFeature::MyWords,
    ];
    let [from, to] = direction_cards(
        Some(counts((0, 0), (0, 0))),
        None,
        &facts("Kindle", &lacks),
        now,
    );
    assert!(from.done && to.done);
    assert_eq!(
        to.text,
        "Send progress and shelves from the library to the Kindle."
    );
    assert_eq!(
        from.text,
        "Bring progress, highlights, notes and shelves from the Kindle into the library."
    );
}

#[test]
fn the_cards_name_the_open_library() {
    let now = at("2026-10-17T09:12:00Z");
    let facts = CardFacts {
        library: "Calibre Library",
        ..facts("Kobo", &[])
    };
    let [from, to] = direction_cards(Some(counts((8, 3), (5, 4))), None, &facts, now);
    assert_eq!(
        from.text,
        "Bring progress, status, rating, time read, highlights, notes, shelves and My Words from the Kobo into Calibre Library."
    );
    assert_eq!(
        to.text,
        "Send progress, status, rating, time read, highlights, notes, shelves and My Words from Calibre Library to the Kobo."
    );
}

#[test]
fn readwyn_to_device_waits_while_the_kobo_adds_books() {
    let now = at("2026-10-17T09:12:00Z");
    let facts = CardFacts {
        adding: true,
        ..facts("Kobo", &[])
    };
    let [from, to] = direction_cards(Some(counts((8, 3), (5, 4))), None, &facts, now);
    assert!(from.enabled);
    assert!(!to.enabled && !to.next);
    assert_eq!(
        to.text,
        "The Kobo adds the books you sent when you eject it. Eject it, let it finish, and connect it again to send these changes."
    );
    // Without changes there is nothing to wait for.
    let [_, to] = direction_cards(Some(counts((8, 3), (0, 0))), None, &facts, now);
    assert!(to.enabled && to.done);
}

#[test]
fn the_device_box_names_the_books_that_wait_for_the_eject() {
    assert_eq!(
        device_well(&clara(), None, None, 1).facts,
        "34 books on the device · 1 sent, added after you eject · 11.2 GB free · firmware 4.41"
    );
    assert_eq!(
        device_well(&clara(), None, None, 3).facts,
        "34 books on the device · 3 sent, added after you eject · 11.2 GB free · firmware 4.41"
    );
}

#[test]
fn a_change_names_its_kind_and_its_field() {
    let version = |note: Option<&str>| HighlightVersion {
        note: note.map(str::to_owned),
        color: HighlightColor::Blue,
    };
    let label = |item| row(item).change(true);
    assert_eq!(
        label(SyncItem::AddHighlight {
            text: "well wadded".into(),
            version: version(Some("The joke lands")),
        }),
        (ChangeKind::Add, "Note")
    );
    assert_eq!(
        label(SyncItem::AddHighlight {
            text: "well wadded".into(),
            version: version(None),
        }),
        (ChangeKind::Add, "Highlight")
    );
    assert_eq!(
        label(SyncItem::UpdateHighlight {
            text: "I am no bird".into(),
            from: version(None),
            to: version(Some("The line everyone remembers")),
            new_words: false,
        }),
        (ChangeKind::Add, "Note")
    );
    assert_eq!(
        label(SyncItem::UpdateHighlightDate {
            text: "I am no bird".into(),
            from: None,
            to: Timestamp(1_790_000_000_000),
        }),
        (ChangeKind::Update, "Date")
    );
    assert_eq!(
        label(SyncItem::AddShelf {
            shelf: "Favourites".into()
        }),
        (ChangeKind::Add, "Shelf")
    );
    assert_eq!(
        label(SyncItem::TargetOnlyWord {
            word: "perfunctory".into()
        }),
        (ChangeKind::Keep, "Word")
    );
    assert_eq!(
        row(SyncItem::TargetOnlyWord {
            word: "perfunctory".into()
        })
        .change(false),
        (ChangeKind::Delete, "Word")
    );
    assert_eq!(
        label(SyncItem::Field {
            field: SyncField::Rating,
            from: None,
            to: "★★★★☆".into(),
        }),
        (ChangeKind::Add, "Rating")
    );
    assert_eq!(
        label(SyncItem::Field {
            field: SyncField::TimeSpent,
            from: Some("6 h 55 min".into()),
            to: "7 h 40 min".into(),
        }),
        (ChangeKind::Update, "Time read")
    );
}

#[test]
fn merging_keeps_a_note_that_only_the_target_has() {
    let version = |note: Option<&str>, color| HighlightVersion {
        note: note.map(str::to_owned),
        color,
    };
    let update = |color, new_words| {
        row(SyncItem::UpdateHighlight {
            text: "I am no bird".into(),
            from: version(Some("Mine"), HighlightColor::Blue),
            to: version(None, color),
            new_words,
        })
    };
    let content = |row: &SyncRow, merge| row_content(row, merge, SyncDirection::FromDevice, "Kobo");
    let hint = |row: &SyncRow| {
        let now = Timestamp(1_790_000_000_000);
        row_hint(row, true, SyncDirection::FromDevice, "Kobo", now)
    };

    // Only the note differs: the row is no change, unless the sync replaces.
    let mut note_only = update(HighlightColor::Blue, false);
    note_only.target_newer = true;
    assert_eq!(note_only.change(true), (ChangeKind::Keep, "Note"));
    assert_eq!(
        content(&note_only, true),
        RowContent::Quote {
            text: "I am no bird".into(),
            color: HighlightColor::Blue,
            note: Some("Mine".into()),
            quiet: true
        }
    );
    let stays = "Stays in Readwyn; merging deletes nothing.";
    assert_eq!(hint(&note_only), Some(RowHint::Under(stays.into())));
    assert_eq!(review_kinds_spoken(&[note_only.clone()], true), "");
    assert_eq!(note_only.change(false), (ChangeKind::Delete, "Note"));

    // The colour changes, and the review says nothing of the note.
    let colour = update(HighlightColor::Pink, false);
    assert_eq!(colour.change(true), (ChangeKind::Update, "Colour"));
    assert_eq!(
        content(&colour, true),
        RowContent::Values {
            old: "Blue".into(),
            new: "Pink".into(),
            stars: false
        }
    );
    // New words are a change too.
    let words = update(HighlightColor::Blue, true);
    assert_eq!(words.action(true), ryn_api::SyncAction::Update);
}

#[test]
fn a_change_shows_its_values_its_highlight_or_what_merging_keeps() {
    let content = |item, merge, direction| row_content(&row(item), merge, direction, "Kobo");
    assert_eq!(
        content(
            SyncItem::Field {
                field: SyncField::Rating,
                from: None,
                to: "★★★★☆".into(),
            },
            true,
            SyncDirection::ToDevice
        ),
        RowContent::Values {
            old: "None".into(),
            new: "★★★★☆".into(),
            stars: true
        }
    );
    assert_eq!(
        content(
            SyncItem::UpdateHighlight {
                text: "I am no bird".into(),
                from: HighlightVersion {
                    note: None,
                    color: HighlightColor::Blue
                },
                to: HighlightVersion {
                    note: Some("The line everyone remembers, and it earns it.".into()),
                    color: HighlightColor::Blue
                },
                new_words: false,
            },
            true,
            SyncDirection::ToDevice
        ),
        RowContent::Note("“The line everyone remembers, and it earns it.”".into())
    );
    assert_eq!(
        content(
            SyncItem::UpdateHighlightDate {
                text: "I am no bird".into(),
                from: Some(Timestamp::parse_rfc3339("2026-10-18T12:00:00Z").unwrap()),
                to: Timestamp::parse_rfc3339("2026-03-02T12:00:00Z").unwrap(),
            },
            true,
            SyncDirection::ToDevice
        ),
        RowContent::Values {
            old: "18\u{a0}Oct\u{a0}2026".into(),
            new: "2\u{a0}Mar\u{a0}2026".into(),
            stars: false
        }
    );
    assert_eq!(
        content(
            SyncItem::TargetOnlyWord {
                word: "perfunctory".into()
            },
            true,
            SyncDirection::ToDevice
        ),
        RowContent::Kept("“perfunctory” stays on the device; merging deletes nothing.".into())
    );
    // A kept shelf is a sentence in the UI face, and it names the device
    // (SyncKindleCollections board).
    assert_eq!(
        content(
            SyncItem::TargetOnlyShelf {
                shelf: "Holiday".into()
            },
            true,
            SyncDirection::ToDevice
        ),
        RowContent::KeptNote(
            "The book stays in “Holiday” on the Kobo; merging deletes nothing.".into()
        )
    );
    assert_eq!(
        content(
            SyncItem::TargetOnlyShelf {
                shelf: "Holiday".into()
            },
            true,
            SyncDirection::FromDevice
        ),
        RowContent::KeptNote(
            "The book stays in “Holiday” in Readwyn; merging deletes nothing.".into()
        )
    );
    assert_eq!(
        content(
            SyncItem::AddShelf {
                shelf: "Favourites".into()
            },
            true,
            SyncDirection::ToDevice
        ),
        RowContent::Shelf {
            name: "Favourites".into(),
            tail: "a collection on the Kobo".into()
        }
    );
    assert_eq!(stars("★★★☆☆"), (3, 0, 2));
    assert_eq!(stars("★★★¾☆"), (3, 3, 1));
}

#[test]
fn a_change_hints_at_a_newer_target_and_at_values_that_move_back() {
    let now = at("2026-10-17T10:00:00Z");
    let mut progress = row(SyncItem::Field {
        field: SyncField::Progress,
        from: Some("22% · ~p. 196".into()),
        to: "18%".into(),
    });
    progress.moves_back = true;
    assert_eq!(
        row_hint(&progress, true, SyncDirection::ToDevice, "Kobo", now),
        Some(RowHint::Warn(
            "The Kobo is ahead. This moves it back to 18%. Run Device → Readwyn first to keep 22%."
                .into()
        ))
    );
    let mut time = row(SyncItem::Field {
        field: SyncField::TimeSpent,
        from: Some("7 h 40 min".into()),
        to: "6 h 55 min".into(),
    });
    time.moves_back = true;
    assert_eq!(
        row_hint(&time, true, SyncDirection::ToDevice, "Kobo", now),
        Some(RowHint::Warn(
            "The Kobo is ahead. This moves it back to 6 h 55 min. Run Device → Readwyn first to keep 7 h 40 min."
                .into()
        ))
    );
    let mut rating = row(SyncItem::Field {
        field: SyncField::Rating,
        from: Some("★★★★☆".into()),
        to: "★★★☆☆".into(),
    });
    rating.target_newer = true;
    rating.target_modified = Some(at("2026-10-09T10:00:00Z"));
    assert_eq!(
        row_hint(&rating, true, SyncDirection::FromDevice, "Kobo", now),
        Some(RowHint::After("· changed here later, on 9\u{a0}Oct".into()))
    );
    assert_eq!(
        row_hint(&rating, true, SyncDirection::ToDevice, "Kobo", now),
        Some(RowHint::After(
            "· changed on the Kobo later, on 9\u{a0}Oct".into()
        ))
    );
    let word = row(SyncItem::AddWord { word: "w".into() });
    assert_eq!(
        row_hint(&word, true, SyncDirection::ToDevice, "Kobo", now),
        None
    );
}

#[test]
fn a_book_of_the_review_counts_its_changes() {
    assert_eq!(group_summary(5, 5, 0), "5 changes");
    assert_eq!(group_summary(1, 2, 0), "2 changes · 1 ticked");
    assert_eq!(group_summary(0, 1, 0), "1 change · not ticked");
    assert_eq!(group_summary(1, 1, 1), "1 change · 1 kept by merging");
    assert_eq!(group_summary(0, 0, 2), "2 kept by merging");
    assert_eq!(ticked_summary(7, 8), "7 of 8 changes ticked");
    assert_eq!(ticked_summary(1, 1), "1 of 1 change ticked");
}

#[test]
fn left_out_names_the_word_the_book_or_the_highlight() {
    let preview = SyncPreview {
        id: 1,
        direction: SyncDirection::ToDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: vec![],
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: vec![
            LeftOutRow {
                kind: LeftOutKind::Book,
                device_path: None,
                book: Some(BookId(7)),
                book_title: "Silas Marner".into(),
                text: None,
                reason: "Not on the device. Send it from its book page first.".into(),
            },
            LeftOutRow {
                kind: LeftOutKind::Highlight,
                device_path: None,
                book: Some(BookId(5)),
                book_title: "Piranesi".into(),
                text: Some("The Beauty of the House".into()),
                reason: "Has no place in the copy on the device.".into(),
            },
            LeftOutRow {
                kind: LeftOutKind::Word,
                device_path: None,
                book: None,
                book_title: String::new(),
                text: Some("perfunctory".into()),
                reason: "Its book, “Klara and the Sun”, is not on the device.".into(),
            },
        ],
        unread_highlights: Vec::new(),
        notice: None,
    };
    let labels: Vec<String> = left_out(&preview).into_iter().map(|(l, _)| l).collect();
    assert_eq!(
        labels,
        [
            "Silas Marner",
            "Highlight · Piranesi",
            "Word · “perfunctory”"
        ]
    );
}

#[test]
fn the_toast_after_a_sync_names_the_device_and_the_backup() {
    assert_eq!(
        applied_message(
            SyncDirection::FromDevice,
            7,
            "Kobo Clara 2E",
            Some(ryn_api::DeviceKind::Kobo),
            None
        ),
        "Applied 7 changes from Kobo Clara 2E. The device database is backed up."
    );
    assert_eq!(
        applied_message(SyncDirection::ToDevice, 1, "Kobo Clara 2E", None, None),
        "Applied 1 change to Kobo Clara 2E."
    );
    assert_eq!(maker_of(&clara()), "Kobo");
    let unknown = DeviceInfo {
        model: None,
        ..clara()
    };
    assert_eq!(maker_of(&unknown), "device");
    // The texts that say "this { $maker }" have their own message for "this device".
    assert_eq!(named_maker(&unknown), None);
    assert_eq!(unavailable_title(&unknown), "Not available on this device");
    assert_eq!(
        pick_once_text(&unknown),
        "macOS asks you to pick the device once. Readwyn remembers it, so you won’t see this again for this device."
    );
    assert_eq!(unavailable_title(&clara()), "Not available on this Kobo");
}

#[test]
fn a_kindle_card_names_only_what_the_kindle_carries() {
    use DeviceFeature as F;
    let now = Timestamp(1_790_000_000_000);
    let classic = [
        F::Model,
        F::Firmware,
        F::Status,
        F::Rating,
        F::TimeSpent,
        F::HighlightColors,
        F::HighlightsToDevice,
        F::MyWords,
    ];
    let [from, to] = direction_cards(None, None, &facts("Kindle", &classic), now);
    assert_eq!(
        from.text,
        "Bring progress, highlights, notes and shelves from the Kindle into the library."
    );
    assert_eq!(
        to.text,
        "Send progress and shelves from the library to the Kindle."
    );
    let modern = [
        F::Model,
        F::Status,
        F::Rating,
        F::TimeSpent,
        F::HighlightColors,
        F::HighlightsToDevice,
        F::MyWordsToDevice,
        F::Collections,
        F::ProgressToDevice,
    ];
    let [from, to] = direction_cards(None, None, &facts("Kindle", &modern), now);
    assert_eq!(
        from.text,
        "Bring progress, highlights, notes and My Words from the Kindle into the library."
    );
    assert_eq!(
        to.text,
        "Nothing goes from the library to this Kindle. The list below tells why."
    );
}

#[test]
fn a_kindle_is_named_by_its_kind_and_lists_what_it_lacks() {
    let kindle = DeviceInfo {
        kind: ryn_api::DeviceKind::Kindle,
        model: None,
        unavailable: vec![ryn_api::UnavailableFeature {
            feature: DeviceFeature::Status,
            reason: "A Kindle keeps no reading status.".into(),
        }],
        ..clara()
    };
    assert_eq!(maker_of(&kindle), "Kindle");
    assert_eq!(maker_of(&clara()), "Kobo");
    assert_eq!(unavailable_title(&kindle), "Not available on this Kindle");
    assert_eq!(
        unavailable_rows(&kindle),
        vec![(
            "Reading status",
            "A Kindle keeps no reading status.".to_owned()
        )]
    );
    assert!(unavailable_rows(&clara()).is_empty());
    assert_eq!(
        applied_message(
            SyncDirection::ToDevice,
            1,
            "Kindle",
            Some(ryn_api::DeviceKind::Kindle),
            None
        ),
        "Applied 1 change to Kindle. The Kindle’s files are backed up."
    );
    assert_eq!(
        applied_message(
            SyncDirection::ToDevice,
            5,
            "Kindle",
            Some(ryn_api::DeviceKind::Kindle),
            Some("Restart the Kindle to see the collections.")
        ),
        "Applied 5 changes to Kindle. The Kindle’s files are backed up. Restart the Kindle to see the collections."
    );
    assert_eq!(
        writing_alert_title("Kobo"),
        "Readwyn is still writing to the Kobo"
    );
}

#[test]
fn the_kepub_option_shows_only_for_a_kobo() {
    let options = DeviceOptions {
        skip_finished_when_reopened: true,
        convert_to_kepub: false,
        merge: true,
        kindle_content_type: ryn_api::KindleContentType::Ebok,
    };
    let kobo = DeviceInfo::default();
    let rows = device_option_rows(&kobo, Some(options));
    assert_eq!(
        rows.iter().map(|r| (r.option, r.on)).collect::<Vec<_>>(),
        [
            (DeviceOption::Kepub, false),
            (DeviceOption::KeepFinished, true),
            (DeviceOption::Merge, true),
        ]
    );
    assert!(rows.iter().all(|r| r.ready));
    // While the options of the device load, every switch is off and takes no click.
    assert!(
        device_option_rows(&kobo, None)
            .iter()
            .all(|r| !r.on && !r.ready)
    );
    assert_eq!(rows[0].title, "Convert EPUB to KEPUB when sending");
    assert_eq!(rows[1].title, "Keep finished books");
    assert_eq!(rows[2].title, "Merge highlights, notes and words");
    assert_eq!(
        rows[2].hint,
        "Off replaces them, so each book on the target ends up exactly like the source."
    );

    let kindle = DeviceInfo {
        kind: ryn_api::DeviceKind::Kindle,
        ..Default::default()
    };
    let rows = device_option_rows(&kindle, Some(options));
    assert_eq!(
        rows.iter().map(|r| (r.option, r.on)).collect::<Vec<_>>(),
        [
            (DeviceOption::KindlePersonalDocuments, false),
            (DeviceOption::KeepFinished, true),
            (DeviceOption::Merge, true),
        ]
    );
    assert_eq!(rows[0].title, "Send books as personal documents");
    assert_eq!(
        rows[0].hint,
        "The Kindle lists them under Documents, not Books."
    );
    let personal = DeviceOptions {
        kindle_content_type: ryn_api::KindleContentType::Pdoc,
        ..options
    };
    assert!(device_option_rows(&kindle, Some(personal))[0].on);
    // A Kobo has no row of the content type of a Kindle.
    assert!(
        device_option_rows(&kobo, Some(personal))
            .iter()
            .all(|r| r.option != DeviceOption::KindlePersonalDocuments)
    );
}

#[test]
fn a_service_row_follows_its_three_states() {
    let now = at("2026-10-17T10:00:00Z");
    let mut service = ServiceInfo {
        id: "readwise".to_owned(),
        name: "Readwise".to_owned(),
        connected: true,
        last_synced: Some(at("2026-10-16T10:00:00Z")),
        developer_key: ryn_api::DeveloperKeyState::NotNeeded,
    };
    assert_eq!(
        service_row(&service, false, now, 0),
        ServiceRow {
            line: "Shelves, ratings, reviews and dates read · last synced yesterday".to_owned(),
            label: "Readwyn ⇄ Readwise".to_owned(),
        }
    );
    // A connected service ignores a connection that is still open.
    assert_eq!(
        service_row(&service, true, now, 0).label,
        "Readwyn ⇄ Readwise"
    );

    service.connected = false;
    assert_eq!(
        service_row(&service, true, now, 0),
        ServiceRow {
            line: "Allow access in the browser, then finish connecting.".to_owned(),
            label: "Finish connecting Readwise".to_owned(),
        }
    );
    assert_eq!(
        service_row(&service, false, now, 0),
        ServiceRow {
            line: "Not connected".to_owned(),
            label: "Connect Readwise".to_owned(),
        }
    );
}

#[test]
fn the_review_sheet_names_the_device_the_change_and_the_note() {
    assert_eq!(
        review_subtitle("Kobo Clara 2E"),
        "Kobo Clara 2E · tick what to change. Nothing is written until you apply."
    );
    assert_eq!(
        change_label(ChangeKind::Update, "Progress"),
        "Update · Progress"
    );
    assert_eq!(change_label(ChangeKind::Keep, "Word"), "Keep · Word");
    assert_eq!(quote_note_line("Yes"), "Note: “Yes”");
}

/// A line of the review says its kind, what changes, and its hint: not a highlight cut
/// after two lines, and not a rating as five star signs.
#[test]
fn a_line_of_the_review_says_its_change_and_its_hint() {
    let values = RowContent::Values {
        old: "18%".into(),
        new: "22% · ~p. 196".into(),
        stars: false,
    };
    assert_eq!(
        review_change_spoken(ChangeKind::Update, "Progress", &values, None),
        "Progress, changed: 18% to 22%, about page 196"
    );
    let rating = RowContent::Values {
        old: "★☆☆☆☆".into(),
        new: "★★★★☆".into(),
        stars: true,
    };
    let later = RowHint::After("· changed here later".into());
    assert_eq!(
        review_change_spoken(ChangeKind::Update, "Rating", &rating, Some(&later)),
        "Rating, changed: 1 star to 4 stars. changed here later"
    );
    let quote = RowContent::Quote {
        text: "I am no bird".into(),
        color: HighlightColor::Yellow,
        note: Some("Yes".into()),
        quiet: false,
    };
    assert_eq!(
        review_change_spoken(ChangeKind::Add, "Highlight", &quote, None),
        "Highlight, new: I am no bird. Note: “Yes”"
    );
    // A quote that ends with a full stop has one full stop before its note.
    let sentence = RowContent::Quote {
        text: "I am no bird.".into(),
        color: HighlightColor::Yellow,
        note: Some("Yes".into()),
        quiet: false,
    };
    assert_eq!(
        review_change_spoken(ChangeKind::Add, "Note", &sentence, None),
        "Note, new: I am no bird. Note: “Yes”"
    );
    // A quote that ends a sentence in another way keeps its end, and an ellipsis of the
    // user stays three full stops.
    for (text, spoken) in [
        ("Am I a bird?", "Note, new: Am I a bird? Note: “Yes”"),
        ("I am no bird...", "Note, new: I am no bird... Note: “Yes”"),
        (
            "She said “no bird.”",
            "Note, new: She said “no bird.” Note: “Yes”",
        ),
        ("鳥ではない．", "Note, new: 鳥ではない． Note: “Yes”"),
    ] {
        let quote = RowContent::Quote {
            text: text.into(),
            color: HighlightColor::Yellow,
            note: Some("Yes".into()),
            quiet: false,
        };
        assert_eq!(
            review_change_spoken(ChangeKind::Add, "Note", &quote, None),
            spoken,
            "{text}"
        );
    }
    assert_eq!(
        review_book_spoken("Middlemarch", "2 changes · 1 kept"),
        "Middlemarch, 2 changes · 1 kept"
    );
    assert_eq!(review_book_spoken("Middlemarch", ""), "Middlemarch");
}

/// A change of the review says its kind and field, the new value alone if the target has
/// none, and each page in words. The middle dot, "None", and "~p." of "Add · Progress: None
/// to 0% · ~p. 1" mean little when they are spoken.
#[test]
fn a_line_of_the_review_says_its_values_in_words() {
    let first = row(SyncItem::Field {
        field: SyncField::Progress,
        from: None,
        to: "0% · ~p. 1".into(),
    });
    let content = row_content(&first, true, SyncDirection::FromDevice, "Kindle");
    assert_eq!(
        review_change_spoken(ChangeKind::Add, "Progress", &content, None),
        "Progress, new: 0%, about page 1"
    );
    let printed = RowContent::Values {
        old: "18% · p. 12".into(),
        new: "22% · p. 30".into(),
        stars: false,
    };
    assert_eq!(
        review_change_spoken(ChangeKind::Update, "Progress", &printed, None),
        "Progress, changed: 18%, page 12 to 22%, page 30"
    );
    // A value that only looks like a page stays as it is.
    let note = RowContent::Values {
        old: "p. the end".into(),
        new: "~p.".into(),
        stars: false,
    };
    assert_eq!(
        review_change_spoken(ChangeKind::Update, "Note", &note, None),
        "Note, changed: p. the end to ~p."
    );
}

/// An Android Tolino shows as `SyncAndroidTolino.dc.html` shows it: its maker, the facts of
/// its storage, and the card Readwyn → Device that tells that a send puts the books on it.
#[test]
fn an_android_tolino_shows_its_storage_and_sends_books_only() {
    let tolino = DeviceInfo {
        name: "tolino".into(),
        mount_point: "/Volumes/tolino".into(),
        model: Some("Tolino".into()),
        firmware: Some("16.2.2".into()),
        free_bytes: Some(2_100_000_000),
        capacity_bytes: Some(4_000_000_000),
        kind: ryn_api::DeviceKind::AndroidTolino,
        ..Default::default()
    };
    assert_eq!(maker_of(&tolino), "Tolino");
    let well = device_well(&tolino, None, None, 0);
    assert_eq!(well.title, "Tolino");
    assert_eq!(well.connection, "Connected over USB");
    assert_eq!(well.facts, "2.1 GB free · firmware 16.2");
    use DeviceFeature as F;
    let lacks = [
        F::Model,
        F::Progress,
        F::Status,
        F::Rating,
        F::TimeSpent,
        F::HighlightColors,
        F::HighlightDeletions,
        F::HighlightsToDevice,
        F::MyWords,
        F::Collections,
    ];
    let now = at("2026-10-17T09:12:00Z");
    let [from, to] = direction_cards(
        Some(counts((2, 1), (0, 0))),
        None,
        &facts("Tolino", &lacks),
        now,
    );
    assert_eq!(
        from.text,
        "Bring highlights and notes from the Tolino into the library."
    );
    assert!(to.carries_nothing && !to.done);
    assert_eq!(
        to.text,
        "Send and remove books on their book pages: EPUB, PDF, and TXT go into the folder \
         Books, and a book of a shelf into a folder of the shelf. Nothing else goes to this \
         Tolino. The list below tells why."
    );
}

/// An MTP Kindle that Readwyn cannot read now gets the panel of `SyncMtpBusy.dc.html` and
/// `SyncMtpHeld.dc.html`: a title for each reason, the message of the backend with the steps,
/// and its own line in the sidebar.
#[test]
fn a_blocked_mtp_kindle_names_its_reason_in_the_panel_and_the_sidebar() {
    use ryn_api::{DeviceBlockReason, DeviceBlocked, DeviceConnection};
    let kindle = |reason| DeviceInfo {
        name: "Kindle".into(),
        mount_point: "/data/MTP devices/0000000000000001/Kindle".into(),
        model: Some("Kindle".into()),
        free_bytes: Some(12_400_000_000),
        connection: DeviceConnection::Mtp,
        kind: ryn_api::DeviceKind::Kindle,
        blocked: Some(DeviceBlocked {
            reason,
            message: "The steps.".into(),
        }),
        ..Default::default()
    };
    let cases = [
        (
            DeviceBlockReason::Busy,
            "The Kindle is busy",
            "Connected · busy",
        ),
        (
            DeviceBlockReason::HeldByAnotherProgram,
            "Another program uses the Kindle",
            "Connected · in use",
        ),
        (
            DeviceBlockReason::NoPermission,
            "Readwyn cannot open the Kindle",
            "Connected · no permission",
        ),
    ];
    for (reason, title, line) in cases {
        let device = kindle(reason);
        assert!(!device.readable(), "{reason:?}");
        assert_eq!(
            blocked_message(&device),
            Some((title.to_owned(), "The steps.".to_owned())),
            "{reason:?}"
        );
        assert_eq!(
            blocked_card_line(device.blocked.as_ref().unwrap()),
            line,
            "{reason:?}"
        );
        let well = device_well(&device, None, None, 0);
        assert_eq!(well.connection, "Connected over USB (MTP)");
    }
    assert_eq!(blocked_message(&clara()), None);
    assert!(clara().readable());
}

/// A direction that carries nothing to the device says why, shows "No changes", and
/// cannot be reviewed, also when its count is 0 (`SyncKoboUnknownDatabase.dc.html`): it is
/// not "up to date".
#[test]
fn a_direction_that_carries_nothing_says_why_and_cannot_be_reviewed() {
    use DeviceFeature as F;
    let now = Timestamp(1_790_000_000_000);
    let too_old = [
        F::HighlightColors,
        F::MyWords,
        F::ProgressToDevice,
        F::ReadingToDevice,
        F::HighlightsToDevice,
        F::CollectionsToDevice,
    ];
    let [from, to] = direction_cards(
        Some(counts((3, 2), (0, 0))),
        None,
        &facts("Kobo", &too_old),
        now,
    );
    assert!(!from.carries_nothing);
    assert_eq!(from.button, "Review 3 changes");
    assert!(to.carries_nothing);
    assert!(!to.done);
    assert!(!to.next);
    assert_eq!(
        to.text,
        "Nothing goes from the library to this Kobo. The list below tells why."
    );
    assert_eq!(to.button, "Review");
    // The count of the card is hidden from a screen reader: its button says "No changes",
    // not "0 changes in 0 books".
    assert_eq!(
        direction_spoken(&to),
        "No changes. Nothing goes from the library to this Kobo. The list below tells why."
    );
    // A Kobo without a model name is "this device".
    let unknown = CardFacts {
        maker: "device",
        known_maker: false,
        ..facts("Kobo", &too_old)
    };
    let [_, to] = direction_cards(Some(counts((3, 2), (0, 0))), None, &unknown, now);
    assert_eq!(
        to.text,
        "Nothing goes from the library to this device. The list below tells why."
    );
    // A device that takes something is up to date at 0 changes.
    let [_, to] = direction_cards(Some(counts((3, 2), (0, 0))), None, &facts("Kobo", &[]), now);
    assert!(!to.carries_nothing);
    assert!(to.done);
}

#[test]
fn a_service_without_a_developer_key_asks_for_one() {
    let service = ServiceInfo {
        id: "goodreads".to_owned(),
        name: "Goodreads".to_owned(),
        connected: false,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Missing,
    };
    let row = ServiceRow {
        line: "Needs a developer key · Settings › Reading services".to_owned(),
        label: "Add key…".to_owned(),
    };
    let now = at("2026-10-17T10:00:00Z");
    assert_eq!(service_row(&service, false, now, 0), row);
    assert_eq!(service_row(&service, true, now, 0), row);
}

/// Without a shared book, a card without changes says so in place of "Up to date", and the
/// Sync screen offers the library to send a first book.
#[test]
fn the_cards_say_that_no_book_is_on_both_sides() {
    let now = at("2026-10-17T09:12:00Z");
    let none_shared = CardFacts {
        shares_no_book: true,
        ..facts("Kobo", &[])
    };
    let none = Some(counts((0, 0), (0, 0)));
    let cards = direction_cards(none, None, &none_shared, now);
    for card in &cards {
        assert!(card.none_shared && !card.done && !card.next && card.enabled);
        assert!(
            direction_spoken(card).starts_with("No book is on both sides yet. "),
            "{}",
            direction_spoken(card)
        );
    }
    assert!(offers_a_first_send(&cards, 1));
    assert!(!offers_a_first_send(&cards, 0), "an empty library has none");
    assert_eq!(direction_to_review(&cards), None);

    // A shared book, or counts that did not come yet: the cards say what they said before.
    let shared = direction_cards(none, None, &facts("Kobo", &[]), now);
    assert!(shared.iter().all(|c| c.done && !c.none_shared));
    assert!(!offers_a_first_send(&shared, 1));
    let counting = direction_cards(None, None, &none_shared, now);
    assert!(counting.iter().all(|c| !c.none_shared && !c.done));
    assert!(!offers_a_first_send(&counting, 1));
}
