//! The sample devices and syncs of the capture screens: the reviews of a device sync, the
//! Kindle, the Kobo, and the Tolino, and the review of a sync with a reading service.

use super::*;

fn sync_row(id: u32, book: u64, title: &str, item: SyncItem, newer: bool) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: title.into(),
        item,
        target_newer: newer,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

/// A progress with its estimated page in Middlemarch, as `ryn_device_sync::device_sync` words a
/// value of the review: "22% · ~p. 196".
fn progress_on_page(percent: u8, page: u32) -> String {
    let page = ryn_api::PageNumber::Estimated { page, of: 880 };
    format!("{} · {}", ryn_text::percent(percent), page.label())
}

/// A progress with the day of its reading: "62% · read 9 Oct 2026".
fn progress_read_on(percent: u8, date: &str) -> String {
    ryn_text::text!(
        "core-sync-progress-read-on",
        progress = ryn_text::percent(percent),
        date = ryn_api::details::pubdate_shown(date)
    )
}

/// A time read: "6 h 55 min".
fn time_read(hours: u32, minutes: u32) -> String {
    ryn_text::text!("core-sync-hours-minutes", hours = hours, minutes = minutes)
}

/// A book on the device that is not in the library (`SyncDeviceOnly`).
pub(crate) fn device_book(
    title: &str,
    author: &str,
    format: &str,
    percent: Option<f32>,
    size: u64,
) -> DeviceBookInfo {
    let extension = if format == "kepub" {
        "kepub.epub"
    } else {
        "epub"
    };
    DeviceBookInfo {
        title: title.into(),
        author: Some(author.into()),
        path: format!("Books/{title}.{extension}"),
        on_card: false,
        percent_read: percent,
        in_device_database: true,
        size: Some(size),
    }
}

/// The preview of the review boards: `SyncReview` from the device, `SyncReviewTo` to
/// it. `review-long` adds a highlight whose two notes are long.
pub(crate) fn design_preview(screen: &str, direction: SyncDirection) -> SyncPreview {
    let field = |field, from: Option<String>, to: String| SyncItem::Field { field, from, to };
    let version = |note: Option<&str>, color| HighlightVersion {
        note: note.map(str::to_owned),
        color,
    };
    let rows = match direction {
        SyncDirection::FromDevice => {
            let mut rating = sync_row(
                8,
                4,
                "Persuasion",
                field(SyncField::Rating, Some("★★★★☆".into()), "★★★☆☆".into()),
                true,
            );
            rating.target_modified = Timestamp::parse_rfc3339("2026-10-09T10:00:00Z");
            // The device is ahead on Middlemarch: Readwyn → Device moves it back
            // (`SyncReviewTo`) until this progress comes in (`SyncDone`).
            let mut ahead = sync_row(
                1,
                1,
                "Middlemarch",
                field(
                    SyncField::Progress,
                    Some(ryn_text::percent(18)),
                    progress_on_page(22, 196),
                ),
                false,
            );
            ahead.device_ahead = true;
            let mut rows = vec![
                ahead,
                sync_row(
                    2,
                    1,
                    "Middlemarch",
                    field(
                        SyncField::TimeSpent,
                        Some(time_read(6, 55)),
                        time_read(7, 40),
                    ),
                    false,
                ),
                sync_row(
                    3,
                    1,
                    "Middlemarch",
                    SyncItem::AddHighlight {
                        text: ROAR.into(),
                        version: version(None, HighlightColor::Yellow),
                    },
                    false,
                ),
                sync_row(
                    4,
                    1,
                    "Middlemarch",
                    SyncItem::AddHighlight {
                        text: "well wadded with stupidity.".into(),
                        version: version(
                            Some("The joke lands harder on the second read."),
                            HighlightColor::Blue,
                        ),
                    },
                    false,
                ),
                sync_row(
                    5,
                    1,
                    "Middlemarch",
                    SyncItem::AddWord {
                        word: "forlornness".into(),
                    },
                    false,
                ),
                sync_row(
                    6,
                    2,
                    "Tomorrow, and Tomorrow, and Tomorrow",
                    // The value of the core: the progress and the day of the reading.
                    field(
                        SyncField::Progress,
                        Some(progress_read_on(62, "2026-10-09")),
                        progress_read_on(62, "2026-10-12"),
                    ),
                    false,
                ),
                sync_row(
                    7,
                    4,
                    "Persuasion",
                    field(
                        SyncField::Status,
                        Some(ReadingStatus::ToRead.label().into()),
                        ReadingStatus::CurrentlyReading.label().into(),
                    ),
                    false,
                ),
                rating,
            ];
            if screen == "review-long" {
                let note = |start: &str| {
                    format!(
                        "{start} Eliot on attention: we survive by not noticing, and the novel asks \
                         what it would cost to notice everything, the grass growing and the squirrel's \
                         heart beating. Read it aloud at book club and ask who would want to hear the \
                         roar on the other side of silence."
                    )
                };
                rows.insert(
                    0,
                    sync_row(
                        9,
                        1,
                        "Middlemarch",
                        SyncItem::UpdateHighlight {
                            text: WADDED.into(),
                            from: version(Some(note("Before:").as_str()), HighlightColor::Blue),
                            to: version(Some(note("After:").as_str()), HighlightColor::Blue),
                            new_words: false,
                        },
                        false,
                    ),
                );
            }
            rows
        }
        SyncDirection::ToDevice => {
            let mut back = sync_row(
                1,
                1,
                "Middlemarch",
                field(
                    SyncField::Progress,
                    Some(progress_on_page(22, 196)),
                    ryn_text::percent(18),
                ),
                false,
            );
            back.moves_back = true;
            back.device_ahead = true;
            vec![
                back,
                sync_row(
                    2,
                    11,
                    "Jane Eyre",
                    SyncItem::AddHighlight {
                        text: "I am no bird; and no net ensnares me: I am a free human being with an independent will.".into(),
                        version: version(None, HighlightColor::Yellow),
                    },
                    false,
                ),
                sync_row(
                    3,
                    11,
                    "Jane Eyre",
                    SyncItem::UpdateHighlight {
                        text: "Reader, I married him.".into(),
                        from: version(None, HighlightColor::Yellow),
                        to: version(
                            Some("The line everyone remembers, and it earns it."),
                            HighlightColor::Yellow,
                        ),
                        new_words: false,
                    },
                    false,
                ),
                sync_row(
                    4,
                    6,
                    "Klara and the Sun",
                    field(SyncField::Rating, None, "★★★★☆".into()),
                    false,
                ),
                sync_row(
                    5,
                    6,
                    "Klara and the Sun",
                    SyncItem::TargetOnlyWord {
                        word: "perfunctory".into(),
                    },
                    false,
                ),
                sync_row(
                    6,
                    10,
                    "Station Eleven",
                    SyncItem::AddShelf {
                        shelf: "Favourites".into(),
                    },
                    false,
                ),
            ]
        }
    };
    let mut left_out_rows = match direction {
        SyncDirection::FromDevice => vec![LeftOutRow {
            kind: LeftOutKind::Word,
            device_path: None,
            book: None,
            book_title: String::new(),
            text: Some("perfunctory".into()),
            reason: ryn_text::text!("core-word-title-not-on-device", title = "Klara and the Sun"),
        }],
        SyncDirection::ToDevice => vec![
            LeftOutRow {
                kind: LeftOutKind::Book,
                device_path: None,
                book: Some(BookId(13)),
                book_title: "Silas Marner".into(),
                text: None,
                reason: ryn_text::text!("core-sync-send-first").into(),
            },
            LeftOutRow {
                kind: LeftOutKind::Highlight,
                device_path: None,
                book: Some(BookId(5)),
                book_title: "Piranesi".into(),
                text: Some("The Beauty of the House is immeasurable.".into()),
                // The reason of the core, in its sentence.
                reason: ryn_text::text!(
                    "core-sync-no-place",
                    reason = ryn_text::text!("core-sync-no-epub")
                ),
            },
        ],
    };
    // `review-to-shelf`: a shelf with the name of a Kobo system collection stays in
    // Readwyn, as `ryn_kobo::collections::system_collection_reason` says.
    if screen == "review-to-shelf" && direction == SyncDirection::ToDevice {
        left_out_rows.push(LeftOutRow {
            kind: LeftOutKind::Shelf,
            device_path: None,
            book: Some(BookId(10)),
            book_title: "Station Eleven".into(),
            text: Some("Wishlist".into()),
            reason: ryn_text::text!("kobo-system-collection", name = "Wishlist"),
        });
    }
    SyncPreview {
        id: 1,
        direction,
        device_name: "Kobo Clara 2E".into(),
        rows,
        notes: vec![],
        left_out: vec![],
        left_out_rows,
        unread_highlights: Vec::new(),
        notice: None,
    }
}

/// The classic Kindle of `SyncKindle`: what `ryn_kindle::KindleDevice::unavailable` gives
/// for firmware 1 to 4.
pub(crate) fn kindle_info() -> DeviceInfo {
    let item = |feature, reason: &str| ryn_api::UnavailableFeature {
        feature,
        reason: reason.into(),
    };
    use ryn_api::DeviceFeature as F;
    DeviceInfo {
        name: "Kindle".into(),
        mount_point: PathBuf::from("/Volumes/Kindle"),
        model: None,
        firmware: None,
        art: Some("kindle-keyboard".into()),
        id: Some("5c2ab494".into()),
        needs_access: false,
        blocked: None,
        key: Some("kindle:5c2ab494".into()),
        connection: DeviceConnection::Usb,
        free_bytes: Some(1_427_456_000),
        capacity_bytes: Some(1_457_520_640),
        book_count: Some(5),
        writing: false,
        kind: ryn_api::DeviceKind::Kindle,
        unavailable: vec![
            item(F::Model, ryn_text::text!("kindle-lacks-model")),
            item(F::Firmware, ryn_text::text!("kindle-lacks-firmware")),
            item(F::Status, ryn_text::text!("kindle-lacks-status")),
            item(F::Rating, ryn_text::text!("kindle-lacks-rating")),
            item(F::TimeSpent, ryn_text::text!("kindle-lacks-time")),
            item(F::HighlightColors, ryn_text::text!("kindle-lacks-colours")),
            item(
                F::HighlightsToDevice,
                ryn_text::text!("kindle-lacks-classic-highlights"),
            ),
            item(F::MyWords, ryn_text::text!("kindle-lacks-classic-words")),
        ],
    }
}

/// The screens of `SyncKoboUnknownDatabase`: the top and the end of the Sync screen.
pub(crate) fn kobo_unknown_screen(screen: &str) -> bool {
    matches!(screen, "sync-kobo-unknown" | "sync-kobo-unknown-end")
}

/// The Kobo Mini of `SyncKoboUnknownDatabase`: firmware 3.4 (database version 120), older
/// than 3.19, so Readwyn writes nothing to its database. The list is what
/// `ryn_kobo::KoboDevice::unavailable` gives for that database.
pub(crate) fn kobo_mini_info() -> DeviceInfo {
    use ryn_api::DeviceFeature as F;
    let item = |feature, reason: &str| ryn_api::UnavailableFeature {
        feature,
        reason: reason.into(),
    };
    let too_old = ryn_text::text!("kobo-layout-too-old", version = 120);
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from("/Volumes/KOBOeReader"),
        model: Some("Kobo Mini".into()),
        firmware: None,
        art: Some("kobo-340".into()),
        id: Some("3e1f0a2b".into()),
        needs_access: false,
        blocked: None,
        key: Some("kobo:3e1f0a2b".into()),
        connection: DeviceConnection::Usb,
        free_bytes: Some(1_427_456_000),
        capacity_bytes: Some(2_000_000_000),
        book_count: Some(5),
        writing: false,
        kind: ryn_api::DeviceKind::Kobo,
        unavailable: vec![
            item(F::HighlightColors, ryn_text::text!("kobo-lacks-colours")),
            item(F::MyWords, ryn_text::text!("kobo-lacks-words")),
            item(F::ProgressToDevice, &too_old),
            item(F::ReadingToDevice, &too_old),
            item(F::HighlightsToDevice, &too_old),
            item(F::CollectionsToDevice, &too_old),
        ],
    }
}

/// The key of the Tolino of `SyncAndroidTolino`.
pub(crate) const ANDROID_TOLINO_KEY: &str = "tolino:7b3e91c4";

/// The Tolino of `SyncAndroidTolino`: a Tolino of the Android line, firmware 16.2.2 from
/// `device.xml`, with the parts that it lacks (`crate::tolino::unavailable` of ryn-core).
pub(crate) fn android_tolino_info() -> DeviceInfo {
    let item = |feature, reason: &str| ryn_api::UnavailableFeature {
        feature,
        reason: reason.into(),
    };
    use ryn_api::DeviceFeature as F;
    DeviceInfo {
        name: "tolino".into(),
        mount_point: PathBuf::from("/Volumes/tolino"),
        model: Some("Tolino".into()),
        firmware: Some("16.2.2".into()),
        art: None,
        id: Some("7b3e91c4".into()),
        needs_access: false,
        blocked: None,
        key: Some(ANDROID_TOLINO_KEY.into()),
        connection: DeviceConnection::Usb,
        free_bytes: Some(2_100_000_000),
        capacity_bytes: Some(4_000_000_000),
        book_count: Some(3),
        writing: false,
        kind: ryn_api::DeviceKind::AndroidTolino,
        unavailable: vec![
            item(F::Model, ryn_text::text!("core-tolino-lacks-model")),
            item(F::Progress, ryn_text::text!("core-tolino-lacks-progress")),
            item(F::Status, ryn_text::text!("core-tolino-lacks-status")),
            item(F::Rating, ryn_text::text!("core-tolino-lacks-rating")),
            item(F::TimeSpent, ryn_text::text!("core-tolino-lacks-time")),
            item(
                F::HighlightColors,
                ryn_text::text!("core-tolino-lacks-colours"),
            ),
            item(
                F::HighlightDeletions,
                ryn_text::text!("core-tolino-lacks-deletions"),
            ),
            item(
                F::HighlightsToDevice,
                ryn_text::text!("core-tolino-lacks-highlights-to-device"),
            ),
            item(F::MyWords, ryn_text::text!("core-tolino-lacks-words")),
            item(
                F::Collections,
                ryn_text::text!("core-tolino-lacks-collections"),
            ),
        ],
    }
}

/// The Kindle of `SyncKindleMtp`: a Kindle that connects over MTP and hides `system/`, so
/// the firmware version and My Words are not available. Its mount point is the folder of
/// its mirror in the app folder.
pub(crate) fn kindle_mtp_info() -> DeviceInfo {
    let item = |feature, reason: &str| ryn_api::UnavailableFeature {
        feature,
        reason: reason.into(),
    };
    use ryn_api::DeviceFeature as F;
    DeviceInfo {
        name: "Kindle".into(),
        mount_point: PathBuf::from(KINDLE_MTP_MOUNT),
        model: Some("Kindle".into()),
        firmware: None,
        art: Some("kindle".into()),
        id: Some("5c2ab494".into()),
        needs_access: false,
        blocked: None,
        key: Some("kindle:5c2ab494".into()),
        connection: DeviceConnection::Mtp,
        free_bytes: Some(12_400_000_000),
        capacity_bytes: Some(16_000_000_000),
        book_count: Some(3),
        writing: false,
        kind: ryn_api::DeviceKind::Kindle,
        unavailable: vec![
            item(F::Firmware, ryn_text::text!("kindle-mtp-lacks-firmware")),
            item(F::Status, ryn_text::text!("kindle-lacks-status")),
            item(F::Rating, ryn_text::text!("kindle-lacks-rating")),
            item(F::TimeSpent, ryn_text::text!("kindle-lacks-time")),
            item(
                F::HighlightColors,
                ryn_text::text!("kindle-lacks-modern-colours"),
            ),
            item(
                F::HighlightsToDevice,
                ryn_text::text!("kindle-lacks-modern-highlights"),
            ),
            item(F::MyWords, ryn_text::text!("kindle-mtp-lacks-words")),
            item(
                F::MyWordsToDevice,
                ryn_text::text!("kindle-lacks-modern-words"),
            ),
            item(
                F::Collections,
                ryn_text::text!("kindle-lacks-modern-collections"),
            ),
            item(
                F::ProgressToDevice,
                ryn_text::text!("kindle-lacks-modern-progress"),
            ),
        ],
    }
}

/// The folder of the mirror of the Kindle of `SyncKindleMtp`.
pub(crate) const KINDLE_MTP_MOUNT: &str =
    "/home/reader/.local/share/readwyn/MTP devices/0000000000000001/Kindle";

/// The screens of an MTP Kindle that Readwyn cannot read now: `SyncMtpBusy` and
/// `SyncMtpHeld`.
pub(crate) fn mtp_blocked_screen(screen: &str) -> bool {
    matches!(screen, "sync-mtp-busy" | "sync-mtp-held")
}

/// The Kindle of `SyncMtpBusy` (busy) or `SyncMtpHeld` (held by the file manager of Linux):
/// Readwyn knows only its name, its connection, and its space.
pub(crate) fn mtp_blocked_info(screen: &str) -> DeviceInfo {
    use ryn_api::{DeviceBlockReason, DeviceBlocked};
    let (reason, message) = if screen == "sync-mtp-busy" {
        (
            DeviceBlockReason::Busy,
            ryn_text::text!("mtp-busy", device = "Kindle"),
        )
    } else {
        (
            DeviceBlockReason::HeldByAnotherProgram,
            ryn_text::text!("mtp-held-linux", device = "Kindle"),
        )
    };
    DeviceInfo {
        name: "Kindle".into(),
        mount_point: PathBuf::from(KINDLE_MTP_MOUNT),
        model: Some("Kindle".into()),
        art: Some("kindle".into()),
        connection: DeviceConnection::Mtp,
        free_bytes: Some(12_400_000_000),
        capacity_bytes: Some(16_000_000_000),
        kind: ryn_api::DeviceKind::Kindle,
        blocked: Some(DeviceBlocked { reason, message }),
        ..DeviceInfo::default()
    }
}

/// The screens of a Kindle: `SyncKindle`, `SyncKindleMtp`, `SyncKindleCollections`, and
/// `SyncKindleCollectionsDone`.
pub(crate) fn kindle_screen(screen: &str) -> bool {
    screen == "sync-kindle" || screen == "sync-kindle-mtp" || kindle_collections_screen(screen)
}

/// The mount point of the Kindle of a screen of `kindle_screen`.
pub(crate) fn kindle_mount(screen: &str) -> PathBuf {
    if screen == "sync-kindle-mtp" {
        PathBuf::from(KINDLE_MTP_MOUNT)
    } else {
        PathBuf::from("/Volumes/Kindle")
    }
}

pub(crate) fn kindle_collections_screen(screen: &str) -> bool {
    matches!(
        screen,
        "review-kindle-collections" | "sync-kindle-collections-done"
    )
}

/// The review of `SyncKindleCollections.dc.html`: progress and shelves to a classic
/// Kindle, with the restart notice.
pub(crate) fn kindle_collections_preview(direction: SyncDirection) -> SyncPreview {
    let mut preview = design_preview("review", direction);
    preview.device_name = "Kindle".into();
    if direction == SyncDirection::FromDevice {
        return preview;
    }
    let shelf = |shelf: &str| SyncItem::AddShelf {
        shelf: shelf.into(),
    };
    preview.rows = vec![
        sync_row(
            1,
            11,
            "Jane Eyre",
            SyncItem::Field {
                field: SyncField::Progress,
                from: Some(ryn_text::percent(12)),
                to: ryn_text::percent(48),
            },
            false,
        ),
        sync_row(2, 11, "Jane Eyre", shelf("Classics"), false),
        sync_row(3, 1, "Middlemarch", shelf("Classics"), false),
        sync_row(
            4,
            1,
            "Middlemarch",
            SyncItem::TargetOnlyShelf {
                shelf: "Holiday".into(),
            },
            false,
        ),
        sync_row(5, 10, "Station Eleven", shelf("Favourites"), false),
        sync_row(6, 10, "Station Eleven", shelf("Science fiction"), false),
    ];
    preview.left_out_rows = vec![LeftOutRow {
        kind: LeftOutKind::Book,
        device_path: None,
        book: Some(BookId(6)),
        book_title: "Klara and the Sun".into(),
        text: None,
        reason: ryn_text::text!("kindle-not-opened").into(),
    }];
    preview.notice = Some(SyncNotice {
        title: ryn_text::text!("kindle-restart-title").into(),
        text: ryn_text::text!("kindle-restart-steps").into(),
        experimental: true,
    });
    preview
}

/// The report of the sync of `SyncKindleCollectionsDone.dc.html`.
pub(crate) fn kindle_collections_report() -> SyncReport {
    SyncReport {
        shelves_added: 4,
        values_set: 1,
        backup: Some(PathBuf::from(
            "/Users/admin/Library/Application Support/Readwyn/kobo-backups/2026-11-03T09-30-00Z-kindle",
        )),
        notice: Some(ryn_text::text!("kindle-restart-toast").into()),
        ..SyncReport::default()
    }
}

/// The review of a sync with Goodreads of `SyncServiceReview.dc.html` and
/// `SyncServiceReviewFrom.dc.html`. Each change stands in both tabs, and the direction that
/// the sync picked starts with a tick: four books go to Goodreads (the capture unticks the
/// rating of Piranesi and the whole of Persuasion), "Klara and the Sun" comes from
/// Goodreads, and "The Remains of the Day" was removed from Goodreads (nothing ticked).
/// Then the progress of two books, and one book left out.
pub(crate) fn service_review_sample() -> ServiceSyncPreview {
    use ryn_api::{ServiceDirection, ServiceField, ServiceLink};
    const DAY: i64 = 86_400_000;
    let today = Timestamp::now().0.div_euclid(DAY) * DAY;
    // A change of both directions between the state on Goodreads (`None`: not there) and
    // the state in the library. `picked` is the direction that starts with a tick.
    let change = |book: u64,
                  title: &str,
                  goodreads: Option<ServiceBookState>,
                  library: ServiceBookState,
                  picked: Option<ServiceDirection>| {
        let to = ServiceStateChange {
            before: goodreads.clone(),
            after: library.clone(),
        };
        let from = goodreads.as_ref().map(|g| ServiceStateChange {
            before: Some(library.clone()),
            after: g.clone(),
        });
        let mut unpicked = Vec::new();
        for (direction, d) in [
            (ServiceDirection::ToService, Some(&to)),
            (ServiceDirection::FromService, from.as_ref()),
        ] {
            if picked != Some(direction) {
                for field in d.map(ServiceStateChange::fields).unwrap_or_default() {
                    unpicked.push((direction, field));
                }
            }
        }
        ServiceChange {
            book: BookId(book),
            title: title.into(),
            remote_id: format!("{book}0042"),
            to_service: Some(to),
            from_service: from,
            remote_updated: None,
            links: Vec::new(),
            unpicked,
            removed: false,
        }
    };
    let status_with_date = |direction| ServiceLink {
        direction,
        fields: vec![ServiceField::Status, ServiceField::DateRead],
    };
    let state = |status, rating| ServiceBookState {
        status,
        rating,
        ..ServiceBookState::default()
    };
    let mut middlemarch = change(
        1,
        "Middlemarch",
        Some(state(Some(ReadingStatus::CurrentlyReading), None)),
        ServiceBookState {
            status: Some(ReadingStatus::Read),
            rating: Some(16),
            review: Some("A slow, generous novel about the ways small lives shape each other. Dorothea’s last chapter is the best ending I’ve read this year.".into()),
            read_at: Some(Timestamp(today - DAY)),
            ..ServiceBookState::default()
        },
        Some(ServiceDirection::ToService),
    );
    middlemarch.links = vec![
        status_with_date(ServiceDirection::ToService),
        status_with_date(ServiceDirection::FromService),
    ];
    let piranesi = change(
        7,
        "Piranesi",
        Some(state(Some(ReadingStatus::CurrentlyReading), None)),
        ServiceBookState {
            status: Some(ReadingStatus::CurrentlyReading),
            shelves: vec!["owned".into()],
            rating: Some(16),
            ..ServiceBookState::default()
        },
        Some(ServiceDirection::ToService),
    );
    let tomorrow = change(
        2,
        "Tomorrow, and Tomorrow, and Tomorrow",
        None,
        ServiceBookState {
            status: Some(ReadingStatus::CurrentlyReading),
            shelves: vec!["games".into()],
            ..ServiceBookState::default()
        },
        Some(ServiceDirection::ToService),
    );
    let persuasion = change(
        4,
        "Persuasion",
        Some(ServiceBookState {
            shelves: vec!["re-read".into()],
            review: Some("Quiet and sad.".into()),
            ..ServiceBookState::default()
        }),
        ServiceBookState {
            review: Some(
                "Quiet, sad, and then not sad at all. The letter is worth the whole book.".into(),
            ),
            ..ServiceBookState::default()
        },
        Some(ServiceDirection::ToService),
    );
    let mut klara = change(
        6,
        "Klara and the Sun",
        Some(ServiceBookState {
            status: Some(ReadingStatus::Read),
            rating: Some(16),
            shelves: vec!["favourites".into()],
            ..ServiceBookState::default()
        }),
        state(Some(ReadingStatus::Read), Some(12)),
        Some(ServiceDirection::FromService),
    );
    klara.remote_updated = Some(Timestamp(today - 8 * DAY));
    // On Goodreads at the last sync, and on no shelf there now.
    let read = state(Some(ReadingStatus::Read), Some(16));
    let mut remains = change(12, "The Remains of the Day", None, read.clone(), None);
    remains.from_service = Some(ServiceStateChange {
        before: Some(read),
        after: ServiceBookState::default(),
    });
    for field in [ServiceField::Status, ServiceField::Rating] {
        remains
            .unpicked
            .push((ServiceDirection::FromService, field));
    }
    remains.links = vec![ServiceLink {
        direction: ServiceDirection::ToService,
        fields: vec![ServiceField::Status, ServiceField::Rating],
    }];
    remains.removed = true;
    ServiceSyncPreview {
        changes: vec![middlemarch, piranesi, tomorrow, persuasion, klara, remains],
        left_out: vec![ServiceLeftOut {
            book: BookId(9),
            title: "Project Hail Mary".into(),
            reason: "Goodreads did not answer the search for its ISBN. The next sync tries again."
                .into(),
        }],
        progress: vec![
            service_progress_note(),
            ryn_api::ServiceProgressNote {
                book: BookId(6),
                title: "Klara and the Sun".into(),
                percent: 12,
                last_sent: None,
            },
        ],
    }
}

/// Piranesi at 43 %, with 30 % sent two days ago: a book of the group "Progress".
pub(crate) fn service_progress_note() -> ryn_api::ServiceProgressNote {
    ryn_api::ServiceProgressNote {
        book: BookId(7),
        title: "Piranesi".into(),
        percent: 43,
        last_sent: Some(ryn_api::ServiceProgressSent {
            percent: 30,
            at: Timestamp(Timestamp::now().0 - 2 * 86_400_000),
        }),
    }
}

/// The report of the sync of `SyncServiceDone.dc.html`, a sync of the tab "Readwyn →
/// Goodreads": Middlemarch, the shelf of Piranesi, and "Tomorrow, and Tomorrow, and
/// Tomorrow" sent, and "Project Hail Mary" failed.
pub(crate) fn service_sync_report_sample() -> ServiceSyncReport {
    let reviewed = service_review_sample().changes;
    let book = |n: u64| {
        reviewed
            .iter()
            .find(|c| c.book == BookId(n))
            .cloned()
            .expect("a book of the review")
    };
    // Each change that went to Goodreads.
    let sent = |n: u64| {
        let change = book(n);
        change
            .only(&change.fields(ryn_api::ServiceDirection::ToService), &[])
            .expect("a change to Goodreads")
    };
    let piranesi = book(7)
        .only(&[ryn_api::ServiceField::Shelf("owned".into())], &[])
        .expect("the shelf of Piranesi");
    ServiceSyncReport {
        pushed: vec![BookId(1), BookId(7), BookId(2)],
        done: vec![sent(1), piranesi, sent(2)],
        failed: vec![ServiceLeftOut {
            book: BookId(9),
            title: "Project Hail Mary".into(),
            reason: "Goodreads could not answer now. Try again later.".into(),
        }],
        errors: vec!["book 9: Goodreads could not answer now. Try again later.".into()],
        ..ServiceSyncReport::default()
    }
}

/// The whole review of Piranesi in the Goodreads export of `ImportGoodreadsReview`. The
/// library has its first 300 characters, as a sync with Goodreads gives them.
const PIRANESI_WHOLE: &str = "I don’t know how to describe this book without spoiling it, so I’ll just say: go in blind. It is short, strange and gentle. The House, with its endless halls of statues and its tides, is one of the most beautiful settings I have come across, and the narrator’s voice is so kind and so earnest that I fell for it on page one. The slow realisation of what is really going on is handled perfectly. Easily one of my favourite reads this year.";

/// The plan of the Goodreads export of `ImportGoodreadsReview` (`goodreads-import-review`):
/// Middlemarch found by ISBN, Piranesi by its Goodreads ID, Persuasion by its title and
/// author with its rating not ticked, Klara and the Sun not ticked, and three books not
/// imported. `ImportGoodreadsNothing` (`goodreads-import-nothing`) has no change.
pub(crate) fn goodreads_import_sample(nothing: bool) -> GoodreadsImportPreview {
    use ryn_api::{ServiceDirection, ServiceField, ServiceLink};
    let change =
        |book: u64, title: &str, before: ServiceBookState, after: ServiceBookState| ServiceChange {
            book: BookId(book),
            title: title.into(),
            remote_id: format!("{book}0042"),
            to_service: None,
            from_service: Some(ServiceStateChange {
                before: Some(before),
                after,
            }),
            remote_updated: None,
            links: Vec::new(),
            unpicked: Vec::new(),
            removed: false,
        };
    let link = |fields: [ServiceField; 2]| ServiceLink {
        direction: ServiceDirection::FromService,
        fields: fields.to_vec(),
    };
    let mut middlemarch = change(
        1,
        "Middlemarch",
        ServiceBookState::default(),
        ServiceBookState {
            status: Some(ReadingStatus::Read),
            rating: Some(17),
            // 30 May 2019.
            read_at: Some(Timestamp(1_559_174_400_000)),
            ..ServiceBookState::default()
        },
    );
    middlemarch.links = vec![link([ServiceField::Status, ServiceField::DateRead])];
    let start: String = PIRANESI_WHOLE.chars().take(300).collect();
    let piranesi = change(
        7,
        "Piranesi",
        ServiceBookState {
            status: Some(ReadingStatus::Read),
            review: Some(start.clone()),
            ..ServiceBookState::default()
        },
        ServiceBookState {
            status: Some(ReadingStatus::Read),
            review: Some(PIRANESI_WHOLE.into()),
            shelves: vec!["favorites".into()],
            ..ServiceBookState::default()
        },
    );
    let mut persuasion = change(
        4,
        "Persuasion",
        ServiceBookState {
            status: Some(ReadingStatus::Read),
            rating: Some(12),
            ..ServiceBookState::default()
        },
        ServiceBookState {
            status: Some(ReadingStatus::Read),
            rating: Some(17),
            review: Some(
                "Quiet, sad, and then not sad at all. The letter is worth the whole book.".into(),
            ),
            review_spoilers: true,
            ..ServiceBookState::default()
        },
    );
    persuasion.links = vec![link([ServiceField::Review, ServiceField::Spoilers])];
    persuasion.unpicked = vec![(ServiceDirection::FromService, ServiceField::Rating)];
    let mut klara = change(
        6,
        "Klara and the Sun",
        ServiceBookState {
            status: Some(ReadingStatus::CurrentlyReading),
            ..ServiceBookState::default()
        },
        ServiceBookState {
            status: Some(ReadingStatus::Read),
            ..ServiceBookState::default()
        },
    );
    klara.unpicked = vec![(ServiceDirection::FromService, ServiceField::Status)];
    let not_imported = vec![
        ImportNotImported {
            title: "The Remains of the Day".into(),
            author: "Kazuo Ishiguro".into(),
            reason: ImportLeftReason::NotInLibrary,
        },
        ImportNotImported {
            title: "Dune".into(),
            author: "Frank Herbert".into(),
            reason: ImportLeftReason::AnotherEdition,
        },
        ImportNotImported {
            title: "Emma".into(),
            author: "Jane Austen".into(),
            reason: ImportLeftReason::SeveralBooks(2),
        },
    ];
    if nothing {
        return GoodreadsImportPreview {
            not_imported,
            same: 209,
            ..GoodreadsImportPreview::default()
        };
    }
    GoodreadsImportPreview {
        found_by: vec![
            (BookId(1), ImportFoundBy::Isbn),
            (BookId(7), ImportFoundBy::GoodreadsId),
            (BookId(4), ImportFoundBy::TitleAndAuthor),
            (BookId(6), ImportFoundBy::Isbn),
        ],
        changes: vec![middlemarch, piranesi, persuasion, klara],
        not_imported,
        same: 204,
    }
}

/// The report of the import of the ticked changes of `goodreads_import_sample`
/// (`ImportGoodreadsDone`): each ticked change came in.
pub(crate) fn goodreads_import_report_sample(changes: &[ServiceChange]) -> ServiceSyncReport {
    ServiceSyncReport {
        pulled: changes.iter().map(|c| c.book).collect(),
        done: changes.to_vec(),
        unticked: 2,
        ..ServiceSyncReport::default()
    }
}
