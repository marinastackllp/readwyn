use super::*;
use crate::book::BookState;
use crate::server::ServerState;
use ryn_api::PageNumber;
use ryn_api::{
    AddReport, Annotation, DeviceContents, DeviceInfo, DeviceOptions, FacetValue, Format,
    HighlightColor, HighlightVersion, LibraryId, ReadingStatus, StatusFilter, SyncChoices,
    SyncDirection, SyncField, SyncItem, SyncPreview, SyncRow, Timestamp,
};

#[test]
fn a_list_date_says_today_yesterday_or_the_day() {
    let now = Timestamp::parse_rfc3339("2026-10-17T12:30:00Z").unwrap();
    let at = |s: &str| Some(Timestamp::parse_rfc3339(s).unwrap());
    assert_eq!(short_date(at("2026-10-17T12:00:00Z"), now), "Today");
    assert_eq!(short_date(at("2026-10-16T12:00:00Z"), now), "Yesterday");
    assert_eq!(short_date(at("2026-10-09T00:00:00Z"), now), "9\u{a0}Oct");
    assert_eq!(
        short_date(at("2025-12-02T00:00:00Z"), now),
        "2\u{a0}Dec\u{a0}2025"
    );
    assert_eq!(short_date(None, now), "–");
}

#[test]
fn a_library_tile_shows_the_initials_of_its_name() {
    assert_eq!(initials("Fiction archive"), "FA");
    assert_eq!(initials("Kids"), "K");
    assert_eq!(initials("தமிழ் நூல்கள்"), "தந");
    assert_eq!(initials(""), "");
}

#[test]
fn the_switcher_line_counts_the_books_or_names_the_other_device() {
    let here = ryn_api::Connection::this_mac("Sid's iMac");
    assert_eq!(switcher_line(&here, Some(412), false), "412 books");
    assert_eq!(switcher_line(&here, Some(1), false), "1 book");
    assert_eq!(switcher_line(&here, Some(1206), false), "1,206 books");
    assert_eq!(switcher_line(&here, Some(0), false), "No books yet");
    let mut there = here.clone();
    there.target = ryn_api::Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    there.level = Some(Level::Reading);
    assert_eq!(switcher_line(&there, Some(412), false), "Sid's iMac · Read");
}

#[test]
fn the_status_card_puts_a_request_first_and_the_device_last() {
    let mut state = ViewState::default();
    assert_eq!(
        card_sections(&state),
        vec![CardSection::NoDevice {
            line: "Connect a Kobo or a Kindle with a USB cable".into()
        }]
    );
    state.server.macs.requests.push(ryn_api::PairRequest {
        id: "r1".into(),
        name: "Sid's MacBook Air".into(),
        address: "192.168.1.21".into(),
        number: "418203".into(),
        at: Timestamp(0),
    });
    state.sync.set_devices(vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: "/Volumes/KOBOeReader".into(),
        model: Some("Kobo Clara 2E".into()),
        firmware: None,
        art: None,
        id: None,
        needs_access: true,
        blocked: None,
        ..Default::default()
    }]);
    let sections = card_sections(&state);
    assert!(
        matches!(&sections[0], CardSection::Request { name, .. } if name == "Sid's MacBook Air")
    );
    assert!(
        matches!(
            &sections[0],
            CardSection::Request { number, same_number, .. }
                if number == "418 203"
                    && same_number == "Allow only if Sid's MacBook Air shows the same number."
        ),
        "{:?}",
        sections[0]
    );
    assert_eq!(
        sections[1],
        CardSection::Device {
            title: "Kobo Clara 2E".into(),
            line: "Connected · needs access".into(),
            needs_access: true,
            hints: vec![],
        }
    );
    let mut device = state.sync.devices[0].clone();
    device.needs_access = false;
    state.sync.set_devices(vec![device]);
    let count = |changes| ryn_api::ChangeCount { changes, books: 1 };
    state.sync.counts = Some((
        "/Volumes/KOBOeReader".into(),
        ryn_api::SyncCounts {
            from_device: count(8),
            to_device: count(5),
        },
    ));
    assert!(matches!(
        &card_sections(&state)[1],
        CardSection::Device { line, .. } if line == "Connected · 13 changes to review"
    ));
}

#[test]
fn the_status_card_names_a_blocked_mtp_kindle_without_a_review() {
    let mut state = ViewState::default();
    state.sync.set_devices(vec![DeviceInfo {
        name: "Kindle".into(),
        mount_point: "/data/MTP devices/0000000000000001/Kindle".into(),
        model: Some("Kindle".into()),
        connection: ryn_api::DeviceConnection::Mtp,
        kind: ryn_api::DeviceKind::Kindle,
        blocked: Some(ryn_api::DeviceBlocked {
            reason: ryn_api::DeviceBlockReason::HeldByAnotherProgram,
            message: "The steps.".into(),
        }),
        ..Default::default()
    }]);
    assert_eq!(
        card_sections(&state),
        vec![CardSection::Blocked {
            title: "Kindle".into(),
            line: "Connected · in use".into(),
            hints: vec![],
        }]
    );
    assert!(state.sync.device().is_some());
    assert!(state.sync.eject_request().is_some());
}
#[test]
fn after_an_add_the_library_shows_every_book_newest_first_with_the_new_ones_marked() {
    let mut state = ViewState::default();
    state.library.query.filter.text = Some("eliot".into());
    state.library.query.sort = SortKey::Title;
    state.sync.only_on_device = true;
    state.show_added(
        vec![BookId(7), BookId(8)],
        "Added 2 books to Home library.".into(),
    );
    assert_eq!(state.library.query.filter, ryn_api::Filter::default());
    assert_eq!(state.library.query.sort, SortKey::DateAdded);
    assert!(state.library.query.descending);
    assert!(!state.sync.only_on_device);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Added 2 books to Home library.")
    );
    assert_eq!(state.just_added(), Some(&[BookId(7), BookId(8)][..]));
    state.library.choose_sort(SortKey::Title);
    assert_eq!(state.just_added(), None);
    state.library.choose_sort(SortKey::DateAdded);
    assert_eq!(state.just_added(), Some(&[BookId(7), BookId(8)][..]));
    state.checked("Applied 7 changes from Kobo Clara 2E.".into());
    assert_eq!(
        state.library.extras.checked_message.as_deref(),
        Some("Applied 7 changes from Kobo Clara 2E.")
    );
    assert_eq!(state.just_added(), None);
    state.notices.info("Copied.");
    assert_eq!(state.just_added(), None);
    state.notices.message = None;
    assert_eq!(state.just_added(), None);
}

#[test]
fn the_sort_of_the_user_comes_back_when_the_added_view_ends() {
    let mut state = ViewState::default();
    state.library.query.sort = SortKey::LastRead;
    state.library.query.descending = true;
    state.show_added(vec![BookId(7)], "Added 1 book to Home library.".into());
    state.show_added(vec![BookId(8)], "Added 1 book to Home library.".into());
    assert!(!state.end_added(), "the toast still shows");
    assert_eq!(state.library.query.sort, SortKey::DateAdded);

    state.notices.message = None;
    assert!(state.end_added());
    assert_eq!(state.library.query.sort, SortKey::LastRead);
    assert!(state.library.query.descending);
    assert!(state.library.extras.added.is_none());
    assert!(!state.end_added());

    state.show_added(vec![BookId(9)], "Added 1 book to Home library.".into());
    state
        .library
        .set_status_tab(Some(StatusFilter::Is(ReadingStatus::Read)));
    assert!(state.end_added());
    assert_eq!(state.library.query.sort, SortKey::LastRead);

    state.show_added(vec![BookId(10)], "Added 1 book to Home library.".into());
    state.library.choose_sort(SortKey::Title);
    assert!(!state.end_added());
    assert_eq!(state.library.query.sort, SortKey::Title);
}

#[test]
fn a_guest_mac_has_no_sync_and_shows_its_access() {
    let mut state = ViewState::default();
    assert_eq!(sync_place(&state), SyncPlace::Shown);
    assert!(state.shows_reading_history());
    state.server.connection = ryn_api::Connection {
        target: ryn_api::Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: ryn_api::LinkState::Connected,
        name: "Sid's iMac".into(),
        level: Some(Level::Guest),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
        guest_sees: Default::default(),
    };
    assert_eq!(sync_place(&state), SyncPlace::Hidden);
    assert!(!state.shows_reading_history());
    assert_eq!(
        card_sections(&state),
        vec![CardSection::Guest {
            name: "Sid's iMac".into(),
            connected: true
        }]
    );
    state.server.connection.level = Some(Level::Reading);
    state.server.connection.state = ryn_api::LinkState::Unreachable;
    assert_eq!(
        sync_place(&state),
        SyncPlace::Disabled("Sync needs Sid's iMac".into())
    );
}
use std::path::{Path, PathBuf};

#[test]
fn a_count_groups_its_thousands() {
    assert_eq!(grouped(1_234_567), "1,234,567");
    assert_eq!(grouped(999), "999");
    assert_eq!(grouped(1000), "1,000");
}

fn library(id: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: id.into(),
        data_folder: PathBuf::from(id),
    }
}

fn row(id: u64) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec![],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec![],
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

#[test]
fn a_search_typed_before_the_first_library_applies_to_it() {
    let mut state = ViewState::default();
    state.type_search("dune");
    state.set_libraries(vec![library("a"), library("b")]);
    let text = |state: &ViewState| state.library.query.filter.text.clone();
    assert_eq!(text(&state).as_deref(), Some("dune"));
    state.set_libraries(vec![]);
    assert_eq!(text(&state), None);
    state.set_libraries(vec![library("b")]);
    assert_eq!(text(&state), None);
}

#[test]
fn the_first_library_is_selected_and_kept() {
    let mut state = ViewState::default();
    state.set_libraries(vec![library("a"), library("b")]);
    assert_eq!(state.library.current, Some(LibraryId("a".into())));
    state.select_library(LibraryId("b".into()));
    state.set_libraries(vec![library("a"), library("b"), library("c")]);
    assert_eq!(state.library.current, Some(LibraryId("b".into())));
    state.set_libraries(vec![]);
    assert_eq!(state.library.current, None);
}

#[test]
fn reloading_the_libraries_keeps_the_book_screen() {
    let mut state = ViewState::default();
    state.set_libraries(vec![library("a"), library("b")]);
    state.library.toggle_facet(FacetKind::Author, "X");
    state.open_book(BookId(1));
    state.set_libraries(vec![library("a"), library("b")]);
    assert_eq!(state.screen, Screen::Book);
    assert_eq!(state.book.selected, Some(BookId(1)));
    assert!(state.library.has_filters(), "the filters stay");
    state.set_libraries(vec![library("b")]);
    assert_eq!(state.library.current, Some(LibraryId("b".into())));
    assert_eq!(state.screen, Screen::Library);
    assert_eq!(state.book.selected, None);
}

#[test]
fn switching_library_clears_filters_and_selection() {
    let mut state = ViewState::default();
    state.set_libraries(vec![library("a"), library("b")]);
    state.library.toggle_facet(FacetKind::Author, "X");
    state.book.selected = Some(BookId(1));
    state.select_library(LibraryId("b".into()));
    assert!(!state.library.has_filters());
    assert_eq!(state.book.selected, None);
}

#[test]
fn switching_library_clears_the_selection_of_many_books() {
    let mut state = ViewState::default();
    state.set_libraries(vec![library("a"), library("b")]);
    state.set_rows(vec![row(1), row(2)], Facets::default());
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    state.select_library(LibraryId("b".into()));
    assert!(state.selection.is_empty());
    state.set_rows(vec![row(1), row(2)], Facets::default());
    assert!(state.selection.is_empty());
}

#[test]
fn new_rows_keep_a_large_selection_quickly() {
    let rows: Vec<BookRow> = (1..=60_000).map(row).collect();
    let mut state = ViewState::default();
    state.set_rows(rows.clone(), Facets::default());
    let order: Vec<BookId> = rows.iter().map(|r| r.id).collect();
    state.selection.select_all(&order);
    let ((), spent) =
        ryn_test_rules::cpu::measure(|| state.set_rows(rows[..59_999].to_vec(), Facets::default()));
    assert!(
        spent < std::time::Duration::from_secs(1),
        "the new rows took {spent:?} of CPU time"
    );
    assert_eq!(state.selection.len(), 59_999);
}

#[test]
fn filters_toggle() {
    let mut state = ViewState::default();
    state
        .library
        .toggle_status(StatusFilter::Is(ReadingStatus::Read));
    assert_eq!(
        state.library.query.filter.status,
        Some(StatusFilter::Is(ReadingStatus::Read))
    );
    state
        .library
        .toggle_status(StatusFilter::Is(ReadingStatus::Read));
    assert_eq!(state.library.query.filter.status, None);
    state.library.toggle_facet(FacetKind::Shelf, "owned");
    state.library.toggle_facet(FacetKind::Language, "tam");
    assert!(state.library.facet_active(FacetKind::Shelf, "owned"));
    assert_eq!(state.library.query.filter.language.as_deref(), Some("tam"));
    state.library.toggle_facet(FacetKind::Shelf, "favorites");
    assert_eq!(
        state.library.query.filter.chosen_shelves(),
        ["owned", "favorites"]
    );
    state.library.set_search("  dune ");
    state.library.clear_filters();
    assert!(!state.library.has_filters());
    assert_eq!(state.library.query.filter.text.as_deref(), Some("dune"));
}

#[test]
fn the_format_filter_chooses_comics_or_ebooks_and_shows_a_chip() {
    let mut state = ViewState::default();
    state.library.toggle_facet(FacetKind::Format, "comic");
    assert_eq!(
        state.library.query.filter.kind,
        Some(ryn_api::BookKind::Comic)
    );
    assert!(state.library.facet_active(FacetKind::Format, "comic"));
    assert_eq!(state.library.filter_chips()[0].label, "Format: Comics");
    assert_eq!(state.filter_count(), 1);
    state.library.toggle_facet(FacetKind::Format, "ebook");
    assert_eq!(
        state.library.query.filter.kind,
        Some(ryn_api::BookKind::Ebook)
    );
    state.library.toggle_facet(FacetKind::Format, "ebook");
    assert_eq!(state.library.query.filter.kind, None);
    state.library.toggle_facet(FacetKind::Format, "comic");
    state.clear_panel_filters();
    assert_eq!(state.library.query.filter.kind, None);
}

#[test]
fn sort_choice_and_direction() {
    let mut state = ViewState::default();
    assert_eq!(
        (state.library.query.sort, state.library.query.descending),
        (SortKey::Recent, true)
    );
    state.library.choose_sort(SortKey::Rating);
    assert_eq!(
        (state.library.query.sort, state.library.query.descending),
        (SortKey::Rating, true)
    );
    state.library.choose_sort(SortKey::Rating);
    assert!(!state.library.query.descending);
    state.library.choose_sort(SortKey::Title);
    assert!(!state.library.query.descending);
}

#[test]
fn selection_clears_when_the_book_leaves_the_list() {
    let mut state = ViewState {
        book: BookState {
            selected: Some(BookId(2)),
            ..BookState::default()
        },
        ..ViewState::default()
    };
    state.set_rows(vec![row(1), row(2)], Facets::default());
    assert_eq!(state.book.selected, Some(BookId(2)));
    state.set_rows(vec![row(1)], Facets::default());
    assert_eq!(state.book.selected, None);
    assert!(state.library.loaded);
}

#[test]
fn an_open_book_keeps_its_page_when_a_new_status_takes_it_out_of_the_tab() {
    let mut state = ViewState {
        book: BookState {
            selected: Some(BookId(2)),
            ..BookState::default()
        },
        ..ViewState::default()
    };
    state.go(Screen::Book);
    state.set_rows(vec![row(1)], Facets::default());
    assert_eq!(state.book.selected, Some(BookId(2)));
    state.go(Screen::Library);
    state.set_rows(vec![row(1)], Facets::default());
    assert_eq!(state.book.selected, None);
}

#[test]
fn the_list_can_show_only_the_books_on_the_device() {
    let mut state = ViewState::default();
    state.set_rows(vec![row(1), row(2), row(3)], Facets::default());
    let kobo = DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from("/Volumes/KOBOeReader"),
        model: None,
        firmware: None,
        art: None,
        id: None,
        needs_access: false,
        blocked: None,
        ..Default::default()
    };
    assert!(state.sync.set_devices(vec![kobo.clone()]));
    assert!(!state.sync.set_devices(vec![kobo]));
    state.sync.device_contents = Some(DeviceContents {
        in_library: vec![BookId(1), BookId(3)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    assert!(state.sync.on_device(BookId(3)));
    assert!(!state.sync.on_device(BookId(2)));
    assert_eq!(state.visible_rows().len(), 3);
    state.sync.only_on_device = true;
    let ids: Vec<u64> = state.visible_rows().iter().map(|r| r.id.0).collect();
    assert_eq!(ids, [1, 3]);
    state.sync.show_device_extras = true;
    assert!(state.sync.set_devices(vec![]));
    assert!(!state.sync.only_on_device);
    assert!(state.sync.device_contents.is_none());
    assert!(!state.sync.show_device_extras);
    assert_eq!(state.visible_rows().len(), 3);
}

fn sync_row(id: u32, book: u64, title: &str, item: SyncItem) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: title.into(),
        item,
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

fn version(note: Option<&str>, color: HighlightColor) -> HighlightVersion {
    HighlightVersion {
        note: note.map(str::to_owned),
        color,
    }
}

fn preview() -> SyncPreview {
    SyncPreview {
        id: 7,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Libra Colour".into(),
        rows: vec![
            sync_row(
                1,
                1,
                "Dune",
                SyncItem::AddHighlight {
                    text: "Fear is the mind-killer.".into(),
                    version: version(Some("The litany"), HighlightColor::Pink),
                },
            ),
            sync_row(
                2,
                1,
                "Dune",
                SyncItem::TargetOnlyHighlight {
                    text: "The spice must flow.".into(),
                    version: version(None, HighlightColor::Yellow),
                },
            ),
            sync_row(
                3,
                2,
                "Emma",
                SyncItem::Field {
                    field: SyncField::Progress,
                    from: Some("80 % · last read 2027-01-15".into()),
                    to: "30 % · last read 2026-01-01".into(),
                },
            ),
        ],
        notes: vec![],
        left_out: vec![],
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        placed_highlights: 0,
        notice: None,
    }
}

#[test]
fn an_apply_names_the_ticked_books_whose_progress_comes_forward() {
    let mut preview = preview();
    preview.rows[2].device_ahead = true;
    preview.rows.push(SyncRow {
        device_ahead: true,
        ..sync_row(
            4,
            3,
            "Middlemarch",
            SyncItem::Field {
                field: SyncField::Progress,
                from: Some("18%".into()),
                to: "22%".into(),
            },
        )
    });
    let mut dialog = SyncDialog::new(preview.clone());
    assert_eq!(dialog.forward_books(), ["Emma", "Middlemarch"]);
    dialog.toggle_row(3);
    assert_eq!(dialog.forward_books(), ["Middlemarch"]);
    preview.direction = SyncDirection::ToDevice;
    assert!(SyncDialog::new(preview).forward_books().is_empty());
}

#[test]
fn an_apply_does_not_name_a_book_with_a_value_that_still_moves_back() {
    let mut preview = preview();
    preview.rows[2].device_ahead = true;
    preview.rows[2].target_newer = true;
    preview.rows.push(SyncRow {
        device_ahead: true,
        ..sync_row(
            4,
            2,
            "Emma",
            SyncItem::Field {
                field: SyncField::TimeSpent,
                from: Some("1 h".into()),
                to: "2 h".into(),
            },
        )
    });
    let mut dialog = SyncDialog::new(preview);
    assert!(!dialog.is_checked(3) && dialog.is_checked(4));
    assert!(dialog.forward_books().is_empty());
    dialog.toggle_row(3);
    assert_eq!(dialog.forward_books(), ["Emma"]);
    dialog.toggle_row(4);
    assert!(dialog.forward_books().is_empty());
}

#[test]
fn a_word_group_shows_its_pronunciation_between_slashes() {
    assert_eq!(pronunciation_text("fəˈlɔːn"), "/fəˈlɔːn/");
    assert_eq!(pronunciation_text("pəˈfʌŋkt(ə)ri"), "/pəˈfʌŋkt(ə)ri/");
    assert_eq!(pronunciation_text("/fʊt/"), "/fʊt/");
    assert_eq!(pronunciation_text("[fʊt]"), "[fʊt]");
}

#[test]
fn a_word_group_shows_its_date_its_first_sense_and_its_remove_action() {
    let at = |text: &str| Timestamp::parse_rfc3339(text).unwrap();
    let now = at("2026-10-11T12:00:00Z");
    assert_eq!(word_date(at("2026-10-09T08:00:00Z"), now), "9\u{a0}Oct");
    assert_eq!(
        word_date(at("2025-03-12T08:00:00Z"), now),
        "12\u{a0}Mar\u{a0}2025"
    );
    assert_eq!(word_date(now, now), "Today");
    assert_eq!(word_date(Timestamp(now.0 - 86_400_000), now), "Yesterday");
    assert_eq!(remove_words_label(1), "Remove");
    assert_eq!(remove_words_label(2), "Remove 2 words");
    let entry = ryn_api::Entry {
        headword: "forlorn".into(),
        parts: vec![ryn_api::PartOfSpeech {
            name: "adjective".into(),
            senses: vec![ryn_api::Sense {
                text: "sad and lonely, as if left behind by everyone".into(),
                ..Default::default()
            }],
            ..Default::default()
        }],
        ..Default::default()
    };
    assert_eq!(
        first_sense(&entry),
        Some((
            "adjective".to_owned(),
            "sad and lonely, as if left behind by everyone.".to_owned()
        ))
    );
    let mut state = ViewState::default();
    assert!(!state.notebook.word_group_open("Forlorn"));
    state.notebook.toggle_word_group("forlorn");
    assert!(state.notebook.word_group_open("Forlorn"));
    state.notebook.toggle_word_group("FORLORN");
    assert!(!state.notebook.word_group_open("forlorn"));
}

#[test]
fn the_sync_dialog_applies_the_checked_rows_and_merges_by_default() {
    let mut dialog = SyncDialog::new(preview());
    assert!(dialog.merge);
    assert_eq!(dialog.selected_count(), 2);
    assert!(!dialog.checkable(&dialog.preview.rows[1]));
    dialog.toggle_row(3);
    assert!(!dialog.is_checked(3));
    assert_eq!(dialog.selected_count(), 1);
    assert_eq!(
        dialog.choices(),
        SyncChoices {
            merge: true,
            unchecked: vec![3]
        }
    );
    dialog.toggle_merge();
    assert!(dialog.checkable(&dialog.preview.rows[1]));
    assert_eq!(dialog.selected_count(), 2);
    assert!(!dialog.choices().merge);
    dialog.toggle_row(3);
    assert_eq!(dialog.selected_count(), 3);
    let groups: Vec<(&str, usize)> = dialog
        .groups()
        .into_iter()
        .map(|(title, rows)| (title, rows.len()))
        .collect();
    assert_eq!(groups, [("Dune", 2), ("Emma", 1)]);
}

#[test]
fn every_connected_device_is_listed_and_the_first_one_has_the_contents() {
    let mut state = ViewState::default();
    let device = |name: &str| DeviceInfo {
        name: name.into(),
        mount_point: PathBuf::from(format!("/Volumes/{name}")),
        model: None,
        firmware: None,
        art: None,
        id: None,
        needs_access: false,
        blocked: None,
        ..Default::default()
    };
    assert!(state.sync.set_devices(vec![device("A"), device("B")]));
    assert!(!state.sync.set_devices(vec![device("A"), device("B")]));
    assert_eq!(state.sync.device().unwrap().name, "A");
    state.sync.device_contents = Some(DeviceContents::default());
    assert!(state.sync.set_devices(vec![device("B")]));
    assert!(state.sync.device_contents.is_none());
}

fn annotation(text: &str, note: Option<&str>, chapter: Option<&str>) -> Annotation {
    Annotation {
        id: text.into(),
        source: "kobo".into(),
        color: HighlightColor::Yellow,
        kind: if note.is_some() {
            ryn_api::AnnotationKind::Note
        } else {
            ryn_api::AnnotationKind::Highlight
        },
        text: text.into(),
        note: note.map(str::to_owned),
        chapter_title: chapter.map(str::to_owned),
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: None,
    }
}

#[test]
fn context_shows_paragraphs_apart_and_marks_the_highlight() {
    let mut highlight = annotation("Fear is the mind-killer.", None, None);
    assert_eq!(context_display(&highlight), None);
    highlight.context = Some(ryn_api::AnnotationContext {
        before: "First paragraph.\nI must not fear. ".into(),
        after: "\nNext.".into(),
        notes: vec![],
    });
    let shown = context_display(&highlight).unwrap();
    assert_eq!(
        shown.lead,
        "First paragraph.\n\nI must not fear. Fear is the mind-killer.\n\nNext."
    );
    assert_eq!(&shown.lead[shown.marked], "Fear is the mind-killer.");
    assert_eq!(shown.rest, None);
    highlight.context.as_mut().unwrap().notes = vec![
        ryn_api::Footnote {
            label: "⁴⁷".into(),
            text: "Vale was tall.".into(),
            place: None,
        },
        ryn_api::Footnote {
            label: "*".into(),
            text: "More than anyone counted.".into(),
            place: None,
        },
    ];
    let shown = context_display(&highlight).unwrap();
    assert!(shown.lead.ends_with("Next."), "{}", shown.lead);
    assert_eq!(
        shown
            .footnotes
            .iter()
            .map(|n| n.label.as_str())
            .collect::<Vec<_>>(),
        ["⁴⁷", "*"]
    );
}

#[test]
fn with_a_note_the_context_breaks_after_the_highlight_for_the_note() {
    let mut note = annotation("the mind-killer", Some("The litany."), None);
    note.context = Some(ryn_api::AnnotationContext {
        before: "First paragraph.\nI must not fear. Fear is ".into(),
        after: ".¹ Fear is the little-death.\nNext.".into(),
        notes: vec![ryn_api::Footnote {
            label: "¹".into(),
            text: "A footnote.".into(),
            place: Some(ryn_api::LabelPlace::After(1)),
        }],
    });
    let shown = context_display(&note).unwrap();
    assert_eq!(
        shown.lead,
        "First paragraph.\n\nI must not fear. Fear is the mind-killer.¹"
    );
    assert_eq!(&shown.lead[shown.marked], "the mind-killer");
    assert_eq!(
        shown.rest.as_deref(),
        Some("Fear is the little-death.\n\nNext.")
    );
    assert_eq!(shown.footnotes.len(), 1);
    note.context = Some(ryn_api::AnnotationContext {
        before: String::new(),
        after: String::new(),
        notes: vec![],
    });
    let shown = context_display(&note).unwrap();
    assert_eq!(shown.lead, "the mind-killer");
    assert_eq!(shown.rest, None);
}

#[test]
fn the_context_gives_the_places_of_its_footnote_labels() {
    use ryn_api::LabelPlace::{After, Before};
    let footnote = |label: &str, place| ryn_api::Footnote {
        label: label.into(),
        text: "A footnote.".into(),
        place: Some(place),
    };
    let mut note = annotation("the mind-killer", Some("The litany."), None);
    note.context = Some(ryn_api::AnnotationContext {
        before: "In 1871 Vale⁴⁷ said: Fear is ".into(),
        after: ".1¹ Fear is the little-death.* Next.".into(),
        notes: vec![
            footnote("⁴⁷", Before(12)),
            footnote("1", After(2)),
            footnote("*", After(30)),
        ],
    });
    let shown = context_display(&note).unwrap();
    let lead: Vec<&str> = shown
        .labels
        .iter()
        .map(|r| &shown.lead[r.clone()])
        .collect();
    assert_eq!(lead, ["⁴⁷", "¹"]);
    assert_eq!(&shown.lead[shown.labels[1].clone()], "¹");
    assert!(shown.lead[..shown.labels[1].start].ends_with(".1"));
    let rest = shown.rest.as_deref().unwrap();
    let after: Vec<&str> = shown.rest_labels.iter().map(|r| &rest[r.clone()]).collect();
    assert_eq!(after, ["*"]);

    note.note = None;
    let shown = context_display(&note).unwrap();
    let lead: Vec<&str> = shown
        .labels
        .iter()
        .map(|r| &shown.lead[r.clone()])
        .collect();
    assert_eq!(lead, ["⁴⁷", "¹", "*"]);
    assert!(shown.rest_labels.is_empty());
}

#[test]
fn a_footnote_label_of_a_letter_is_at_its_reference() {
    use ryn_api::LabelPlace::{After, Before, Marked};
    let footnote = |label: &str, place| ryn_api::Footnote {
        label: label.into(),
        text: "A footnote.".into(),
        place,
    };
    let mut passage = annotation("beginningb of all", None, None);
    passage.context = Some(ryn_api::AnnotationContext {
        before: "At last\nWhat was saida in the ".into(),
        after: "c was good.\nAnd so ond.".into(),
        notes: vec![
            footnote("a", Some(Before(21))),
            footnote("b", Some(Marked(9))),
            footnote("c", Some(After(0))),
            footnote("d", Some(After(21))),
            footnote("o", None),
        ],
    });
    let around = |text: &str, ranges: &[std::ops::Range<usize>]| -> Vec<(String, String)> {
        ranges
            .iter()
            .map(|r| {
                let word = text[..r.start].rsplit(char::is_whitespace).next();
                (word.unwrap_or_default().into(), text[r.clone()].into())
            })
            .collect()
    };
    let label = |word: &str, label: &str| (word.to_owned(), label.to_owned());
    let shown = context_display(&passage).unwrap();
    let expected = [
        label("said", "a"),
        label("beginning", "b"),
        label("all", "c"),
        label("on", "d"),
    ];
    assert_eq!(around(&shown.lead, &shown.labels), expected);
    assert!(shown.rest_labels.is_empty());

    passage.note = Some("A note.".into());
    let shown = context_display(&passage).unwrap();
    assert_eq!(around(&shown.lead, &shown.labels), expected[..3]);
    let rest = shown.rest.unwrap();
    assert_eq!(around(&rest, &shown.rest_labels), expected[3..]);
}

#[test]
fn pages_show_printed_estimated_or_as_a_percentage() {
    assert_eq!(PageNumber::Print("xii".into()).label(), "p. xii");
    assert_eq!(
        PageNumber::Estimated { page: 142, of: 380 }.label(),
        "~p. 142"
    );
    assert_eq!(PageNumber::Percent(37).label(), "~37%");
}

#[test]
fn each_highlight_colour_has_its_own_dialog_colour() {
    let shown: std::collections::HashSet<u32> = HighlightColor::ALL
        .iter()
        .map(|c| highlight_rgb(*c))
        .collect();
    assert_eq!(shown.len(), 4);
    assert_eq!(highlight_rgb(HighlightColor::Pink), 0xe8649e);
}

#[test]
fn formatting() {
    assert_eq!(
        stars(Some(15)),
        [Star::FULL, Star::FULL, Star::FULL, Star(3), Star::EMPTY]
    );
    assert_eq!(stars(Some(14))[3], Star(2));
    assert_eq!(stars(None), [Star::EMPTY; 5]);
    assert_eq!(stars(Some(20)), [Star::FULL; 5]);
    assert!(Star(1).is_part() && !Star::FULL.is_part() && !Star::EMPTY.is_part());
    assert_eq!(Star(3).share(), 0.75);
    assert_eq!(percent(Some(45.0)), "45%");
    assert_eq!(percent(Some(12.5)), "12.5%");
    assert_eq!(duration(Some(36300)), "10 h 5 min");
    assert_eq!(duration(Some(600)), "10 min");
}

#[test]
fn the_app_opens_on_the_library_grid_sorted_by_recent() {
    let state = ViewState::default();
    assert_eq!(state.screen, Screen::Library);
    assert_eq!(state.library.layout, Layout::Grid);
    assert_eq!(
        (state.library.query.sort, state.library.query.descending),
        (SortKey::Recent, true)
    );
    assert_eq!(state.appearance, ryn_api::Appearance::default());
}

#[test]
fn a_book_opens_on_its_overview_and_goes_back_to_the_library() {
    let mut state = ViewState {
        book: BookState {
            book_tab: BookTab::Details,
            ..BookState::default()
        },
        ..ViewState::default()
    };
    state.open_book(BookId(4));
    assert_eq!(
        (state.screen, state.book.book_tab),
        (Screen::Book, BookTab::Overview)
    );
    assert_eq!(state.book.selected, Some(BookId(4)));
    state.go(Screen::Sync);
    assert_eq!(state.screen, Screen::Sync);
    state.go(Screen::Library);
    assert_eq!(state.screen, Screen::Library);
    state.go(Screen::Notebook);
}

#[test]
fn the_status_tabs_choose_one_status_and_count_from_the_facets() {
    let mut state = ViewState {
        library: LibraryState {
            facets: Facets {
                total: 412,
                statuses: vec![
                    (ReadingStatus::CurrentlyReading, 3),
                    (ReadingStatus::Read, 241),
                ],
                ..Facets::default()
            },
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    let labels: Vec<&str> = status_tabs().iter().map(|(label, _)| *label).collect();
    assert_eq!(
        labels,
        [
            "All",
            "Reading",
            "Next up",
            "To read",
            "Read",
            "Did not finish"
        ]
    );
    assert!(state.library.status_tab_on(None));
    assert_eq!(state.status_tab_count(None), 412);
    let reading = Some(StatusFilter::Is(ReadingStatus::CurrentlyReading));
    assert_eq!(state.status_tab_count(reading), 3);
    assert_eq!(
        state.status_tab_count(Some(StatusFilter::Is(ReadingStatus::NextUp))),
        0
    );
    state.library.set_status_tab(reading);
    assert!(state.library.status_tab_on(reading));
    state.library.set_status_tab(reading);
    assert_eq!(state.library.query.filter.status, reading);
    state.library.set_status_tab(None);
    assert_eq!(state.library.query.filter.status, None);
}

#[test]
fn shelves_and_authors_take_several_values_and_each_value_is_a_chip() {
    let mut state = ViewState::default();
    state.library.toggle_facet(FacetKind::Shelf, "Victorian");
    state.library.toggle_facet(FacetKind::Shelf, "Favourites");
    state
        .library
        .toggle_facet(FacetKind::Author, "George Eliot");
    state.library.toggle_facet(FacetKind::Series, "Barsetshire");
    state.library.toggle_facet(FacetKind::Series, "Palliser");
    let f = &state.library.query.filter;
    assert_eq!(f.chosen_shelves(), ["Victorian", "Favourites"]);
    assert_eq!(f.chosen_authors(), ["George Eliot"]);
    assert_eq!(f.series.as_deref(), Some("Palliser"));
    assert!(state.library.facet_active(FacetKind::Shelf, "Favourites"));
    assert_eq!(
        state
            .library
            .filter_chips()
            .iter()
            .map(|c| c.label.as_str())
            .collect::<Vec<_>>(),
        [
            "Shelf: Victorian",
            "Shelf: Favourites",
            "Author: George Eliot",
            "Series: Palliser"
        ]
    );
    assert_eq!(state.filter_count(), 4);
    state.library.toggle_facet(FacetKind::Shelf, "Victorian");
    assert_eq!(state.library.query.filter.chosen_shelves(), ["Favourites"]);
}

#[test]
fn the_status_counts_follow_the_filters_and_the_total_is_the_library() {
    let mut state = ViewState {
        library: LibraryState {
            facets: Facets {
                total: 412,
                ..Facets::default()
            },
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    state.library.query_facets = Some(Facets {
        total: 4,
        statuses: vec![(ReadingStatus::Read, 1)],
        ..Facets::default()
    });
    assert_eq!(state.status_tab_count(None), 4);
    assert_eq!(
        state.status_tab_count(Some(StatusFilter::Is(ReadingStatus::Read))),
        1
    );
    assert_eq!(state.library.library_total(), 412);
}

#[test]
fn each_library_in_the_switcher_menu_tells_its_books() {
    let mut state = ViewState {
        library: LibraryState {
            libraries: vec![library("home"), library("kids")],
            current: Some(LibraryId("home".into())),
            loaded: true,
            facets: Facets {
                total: 412,
                ..Facets::default()
            },
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    assert_eq!(
        state.library.library_line(&LibraryId("home".into())),
        "412 books"
    );
    assert_eq!(state.library.library_line(&LibraryId("kids".into())), "");
    state
        .library
        .library_books
        .insert(LibraryId("kids".into()), 0);
    assert_eq!(
        state.library.library_line(&LibraryId("kids".into())),
        "No books yet"
    );
    state
        .library
        .library_had_books
        .insert(LibraryId("kids".into()));
    assert_eq!(
        state.library.library_line(&LibraryId("kids".into())),
        "No books"
    );
    state
        .library
        .library_books
        .insert(LibraryId("kids".into()), 58);
    assert_eq!(
        state.library.library_line(&LibraryId("kids".into())),
        "58 books"
    );
}

fn values(pairs: &[(&str, u32)]) -> Vec<FacetValue> {
    pairs
        .iter()
        .map(|(value, count)| FacetValue {
            value: (*value).into(),
            count: *count,
        })
        .collect()
}

fn smart_shelf(id: &str, name: &str, count: u32) -> ryn_api::SmartShelf {
    ryn_api::SmartShelf {
        id: id.into(),
        name: name.into(),
        count,
        ..ryn_api::SmartShelf::default()
    }
}

#[test]
fn a_smart_shelf_is_a_row_of_the_shelf_section_and_a_chip_by_its_name() {
    let mut state = ViewState {
        library: LibraryState {
            facets: Facets {
                shelves: values(&[("Book club", 6), ("Victorian", 18)]),
                smart_shelves: vec![
                    smart_shelf("b", "Long weekend", 7),
                    smart_shelf("a", "Short reads", 23),
                ],
                ..Facets::default()
            },
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    let names = |state: &ViewState| -> (Vec<String>, Option<String>) {
        let (rows, link) = state.library.filter_shelf_rows();
        (rows.iter().map(|v| v.name.to_owned()).collect(), link)
    };
    assert_eq!(
        names(&state),
        (
            vec!["Long weekend".to_owned(), "Short reads".to_owned()],
            Some("Show all 4 shelves".to_owned())
        )
    );
    state.library.toggle_facet(FacetKind::Shelf, "Victorian");
    state.library.toggle_facet(FacetKind::SmartShelf, "a");
    assert_eq!(state.library.query.filter.smart_shelves, ["a"]);
    assert!(state.library.facet_active(FacetKind::SmartShelf, "a"));
    assert!(!state.library.facet_active(FacetKind::SmartShelf, "b"));
    assert!(state.library.has_filters());
    assert_eq!(state.filter_count(), 2);
    let chips: Vec<String> = state
        .library
        .filter_chips()
        .into_iter()
        .map(|c| c.label)
        .collect();
    assert_eq!(chips, ["Shelf: Victorian", "Shelf: Short reads"]);
    let (rows, _) = state.library.filter_shelf_rows();
    assert_eq!(rows[0].name, "Short reads");
    assert_eq!(rows[1].name, "Victorian");
    state.clear_panel_filters();
    assert!(state.library.query.filter.smart_shelves.is_empty());
}

#[test]
fn a_smart_shelf_that_went_leaves_the_filter() {
    let mut state = ViewState {
        library: LibraryState {
            facets: Facets {
                smart_shelves: vec![smart_shelf("a", "Short reads", 23)],
                ..Facets::default()
            },
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    state.library.toggle_facet(FacetKind::SmartShelf, "a");
    state.library.toggle_facet(FacetKind::SmartShelf, "b");
    assert!(state.library.drop_gone_smart_shelves());
    assert_eq!(state.library.query.filter.smart_shelves, ["a"]);
    assert!(!state.library.drop_gone_smart_shelves());
}

#[test]
fn a_guest_and_an_unreachable_mac_get_no_action_of_a_smart_shelf() {
    let mut state = ViewState::default();
    assert!(state.can_edit_smart_shelves());
    state.server.connection = remote(ryn_api::LinkState::Connected, Level::Reading);
    assert!(state.can_edit_smart_shelves());
    state.server.connection = remote(ryn_api::LinkState::Connected, Level::Guest);
    assert!(!state.can_edit_smart_shelves());
    state.server.connection = remote(ryn_api::LinkState::Unreachable, Level::Admin);
    assert!(!state.can_edit_smart_shelves());
}

#[test]
fn the_filter_panel_shows_the_chosen_shelves_first_then_by_name() {
    let mut state = ViewState {
        library: LibraryState {
            facets: Facets {
                shelves: values(&[
                    ("Owned", 300),
                    ("Victorian", 18),
                    ("Book club 2026", 6),
                    ("Favourites", 41),
                    ("Lent out", 2),
                ]),
                ..Facets::default()
            },
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    let names = |state: &ViewState| -> (Vec<String>, Option<String>) {
        let (rows, link) = state.library.filter_shelf_rows();
        (rows.iter().map(|v| v.value.to_owned()).collect(), link)
    };
    assert_eq!(
        names(&state),
        (
            vec!["Book club 2026".into(), "Favourites".into()],
            Some("Show all 5 shelves".into())
        )
    );
    state.library.toggle_facet(FacetKind::Shelf, "Victorian");
    assert_eq!(names(&state).0, ["Victorian", "Book club 2026"]);
    state.library.filter_panel.all_shelves = true;
    assert_eq!(names(&state).0.len(), 5);
    assert_eq!(names(&state).1, None);
}

fn series_row(id: u64, books: &[u64]) -> BookRow {
    let mut head = row(id);
    head.series_group = Some(Box::new(ryn_api::SeriesGroup {
        name: "Barsetshire".into(),
        rows: books.iter().map(|b| row(*b)).collect(),
        size: None,
        read: None,
    }));
    head
}

#[test]
fn the_list_query_asks_for_groups_while_the_switch_is_on() {
    let mut state = ViewState::default();
    assert!(!state.list_query().group_series);
    state.appearance.group_series = true;
    assert!(state.list_query().group_series);
    assert_eq!(state.list_query().sort, state.library.query.sort);
    state.sync.only_on_device = true;
    assert!(!state.list_query().group_series);
    state.sync.only_on_device = false;
    state.library.extras.only_offline = true;
    assert!(!state.list_query().group_series);
}

#[test]
fn the_counts_over_the_list_count_books_and_not_rows() {
    let mut state = ViewState {
        library: LibraryState {
            facets: Facets {
                total: 412,
                ..Facets::default()
            },
            rows: vec![series_row(2, &[1, 2, 3]), row(4)],
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    assert_eq!(state.visible_books(), 4);
    assert_eq!(state.showing_line(), "Showing 4 of 412 books:");
    state.library.rows.pop();
    assert_eq!(state.showing_line(), "Showing 3 of 412 books:");
}

#[test]
fn a_selected_book_stays_if_a_series_row_holds_it() {
    let mut state = ViewState {
        book: BookState {
            selected: Some(BookId(3)),
            ..BookState::default()
        },
        ..ViewState::default()
    };
    state.selection.toggle(BookId(3));
    state.set_rows(vec![series_row(2, &[1, 2, 3])], Facets::default());
    assert_eq!(state.book.selected, Some(BookId(3)));
    assert!(state.selection.contains(BookId(3)));
    state.set_rows(vec![row(9)], Facets::default());
    assert_eq!(state.book.selected, None);
    assert!(!state.selection.contains(BookId(3)));
}

#[test]
fn a_series_row_is_selected_only_with_all_its_books() {
    let mut state = ViewState::default();
    let series = series_row(2, &[1, 2]);
    state.selection.toggle(BookId(1));
    assert!(!state.row_selected(&series));
    state.selection.toggle(BookId(2));
    assert!(state.row_selected(&series));
}

#[test]
fn a_book_of_the_page_of_a_series_goes_back_to_the_page() {
    let mut state = ViewState::default();
    state.open_series("Barsetshire");
    assert_eq!(state.screen, Screen::Series);
    state.open_book_from_series(BookId(3));
    assert_eq!(state.screen, Screen::Book);
    assert_eq!(state.back_target(), Screen::Series);
    state.set_rows(vec![row(9)], Facets::default());
    assert_eq!(state.book.selected, Some(BookId(3)));
    state.go(state.back_target());
    assert_eq!(state.screen, Screen::Series);
    assert_eq!(state.back_target(), Screen::Library);
}

#[test]
fn another_library_closes_the_page_of_a_series() {
    let mut state = ViewState {
        library: LibraryState {
            current: Some(LibraryId("home".into())),
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    state.open_series("Barsetshire");
    state.select_library(LibraryId("work".into()));
    assert_eq!(state.screen, Screen::Library);
    assert_eq!(state.series.name, None);
}

#[test]
fn the_order_rows_of_author_read_a_to_z_first() {
    assert_eq!(
        sort_order_rows(SortKey::Author),
        [("A to Z", false), ("Z to A", true)]
    );
    assert_eq!(
        sort_order_rows(SortKey::LastRead),
        [("Newest first", true), ("Oldest first", false)]
    );
    assert_eq!(
        sort_order_rows(SortKey::Rating),
        [("Highest first", true), ("Lowest first", false)]
    );
}

#[test]
fn author_sorts_a_to_z_when_it_is_chosen_and_stands_first_in_the_menu() {
    let mut state = ViewState::default();
    state.library.sort_by(SortKey::Author);
    assert_eq!(state.library.query.sort, SortKey::Author);
    assert!(!state.library.query.descending);
    assert_eq!(SORT_KEYS[0], SortKey::Author);
}

#[test]
fn the_genre_section_shows_six_chips_and_the_chosen_genre_comes_first() {
    let mut state = ViewState {
        library: LibraryState {
            facets: Facets {
                genres: values(&[
                    ("other", 90),
                    ("literary-fiction", 58),
                    ("fantasy", 44),
                    ("mystery-thriller", 37),
                    ("romance", 29),
                    ("science-fiction", 26),
                    ("history", 21),
                    ("poetry", 3),
                ]),
                ..Facets::default()
            },
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    let (chips, more) = state.library.filter_genre_rows();
    let labels: Vec<&str> = chips.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Literary fiction 58",
            "Fantasy 44",
            "Mystery & thriller 37",
            "Romance 29",
            "Science fiction 26",
            "History 21"
        ]
    );
    assert_eq!(more.as_deref(), Some("All 8"));
    state.library.toggle_facet(FacetKind::Genre, "poetry");
    assert_eq!(state.library.filter_genre_rows().0[0].label, "Poetry 3");
    state.library.filter_panel.all_genres = true;
    let (chips, more) = state.library.filter_genre_rows();
    assert_eq!(chips.len(), 8);
    assert_eq!(chips.last().unwrap().value, "other");
    assert_eq!(more, None);
}

#[test]
fn a_library_without_genres_has_no_genre_section() {
    let state = ViewState {
        library: LibraryState {
            facets: Facets {
                genres: values(&[("other", 12)]),
                ..Facets::default()
            },
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    assert!(state.library.filter_genre_rows().0.is_empty());
}

#[test]
fn the_top_genre_of_stats_and_the_genre_section_are_one_filter() {
    let mut state = ViewState::default();
    state.library_with(FacetKind::Genre, "fantasy");
    assert!(state.library.facet_active(FacetKind::Genre, "fantasy"));
    assert_eq!(state.filter_count(), 1);
    state.library.toggle_facet(FacetKind::Genre, "romance");
    assert_eq!(state.library.query.filter.genre.as_deref(), Some("romance"));
    assert_eq!(state.filter_count(), 1);
}

#[test]
fn find_a_tag_narrows_the_tags_and_the_chosen_come_first() {
    let mut state = ViewState {
        library: LibraryState {
            facets: Facets {
                tags: values(&[
                    ("19th century", 31),
                    ("Gift from Mum", 7),
                    ("Reread", 12),
                    ("Short", 2),
                    ("Signed", 5),
                ]),
                ..Facets::default()
            },
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    let names = |state: &ViewState| -> Vec<String> {
        state
            .library
            .filter_tag_rows()
            .iter()
            .map(|v| v.value.clone())
            .collect()
    };
    assert_eq!(names(&state), ["19th century", "Gift from Mum", "Reread"]);
    state.library.toggle_facet(FacetKind::Tag, "Short");
    assert_eq!(names(&state)[0], "Short");
    assert_eq!(state.library.filter_chips()[0].label, "Tag: Short");
    state.library.filter_panel.tag_find = "  s ".into();
    assert_eq!(names(&state), ["Short", "Signed"]);
    state.library.toggle_facet(FacetKind::Tag, "Short");
    assert!(state.library.query.filter.tags.is_empty());
}

#[test]
fn the_chips_follow_the_order_of_the_panel() {
    let mut state = ViewState::default();
    state
        .library
        .toggle_facet(FacetKind::Author, "George Eliot");
    state.library.toggle_facet(FacetKind::Tag, "19th century");
    state
        .library
        .toggle_facet(FacetKind::Genre, "literary-fiction");
    state.library.toggle_facet(FacetKind::Shelf, "Victorian");
    let labels: Vec<String> = state
        .library
        .filter_chips()
        .into_iter()
        .map(|c| c.label)
        .collect();
    assert_eq!(
        labels,
        [
            "Shelf: Victorian",
            "Genre: Literary fiction",
            "Tag: 19th century",
            "Author: George Eliot"
        ]
    );
    assert_eq!(state.filter_count(), 4);
}

#[test]
fn with_filters_on_a_status_tab_without_books_goes() {
    let reading = Some(StatusFilter::Is(ReadingStatus::CurrentlyReading));
    let next = Some(StatusFilter::Is(ReadingStatus::NextUp));
    let mut state = ViewState {
        library: LibraryState {
            query_facets: Some(Facets {
                statuses: vec![(ReadingStatus::CurrentlyReading, 1)],
                ..Facets::default()
            }),
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    assert!(
        state.status_tab_shows(next),
        "without a filter every tab shows"
    );
    state.library.toggle_facet(FacetKind::Tag, "19th century");
    assert!(state.status_tab_shows(None));
    assert!(state.status_tab_shows(reading));
    assert!(!state.status_tab_shows(next));
    state.library.set_status_tab(next);
    assert!(state.status_tab_shows(next), "the chosen tab stays");
}

#[test]
fn find_an_author_narrows_the_authors_and_the_chosen_come_first() {
    let mut state = ViewState {
        library: LibraryState {
            facets: Facets {
                authors: values(&[
                    ("Jane Austen", 6),
                    ("George Eliot", 4),
                    ("Kazuo Ishiguro", 2),
                    ("Ann Leckie", 3),
                ]),
                ..Facets::default()
            },
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    let names = |state: &ViewState| -> Vec<String> {
        state
            .library
            .filter_author_rows()
            .iter()
            .map(|v| v.value.clone())
            .collect()
    };
    assert_eq!(names(&state), ["Jane Austen", "George Eliot", "Ann Leckie"]);
    state
        .library
        .toggle_facet(FacetKind::Author, "Kazuo Ishiguro");
    assert_eq!(names(&state)[0], "Kazuo Ishiguro");
    state.library.filter_panel.author_find = "  ELI ".into();
    assert_eq!(names(&state), ["George Eliot"]);
}

#[test]
fn clear_all_keeps_the_status_and_the_search() {
    let mut state = ViewState {
        library: LibraryState {
            libraries: vec![library("home")],
            current: Some(LibraryId("home".into())),
            facets: Facets {
                total: 412,
                ..Facets::default()
            },
            rows: (1..=4).map(row).collect(),
            ..LibraryState::default()
        },
        ..ViewState::default()
    };
    assert_eq!(state.showing_line(), "Showing 4 of 412 books:");
    state.library.set_search("eliot");
    state
        .library
        .set_status_tab(Some(StatusFilter::Is(ReadingStatus::Read)));
    state.library.toggle_facet(FacetKind::Shelf, "Victorian");
    state.sync.only_on_device = true;
    state.clear_panel_filters();
    assert!(state.library.filter_chips().is_empty());
    assert!(!state.sync.only_on_device);
    assert_eq!(state.library.query.filter.text.as_deref(), Some("eliot"));
    assert_eq!(
        state.library.query.filter.status,
        Some(StatusFilter::Is(ReadingStatus::Read))
    );
}

#[test]
fn the_filter_badge_counts_the_filters_behind_it() {
    let mut state = ViewState::default();
    assert_eq!(state.filter_count(), 0);
    state.library.toggle_facet(FacetKind::Shelf, "owned");
    state.library.toggle_facet(FacetKind::Language, "tam");
    state
        .library
        .set_status_tab(Some(StatusFilter::Is(ReadingStatus::Read)));
    assert_eq!(state.filter_count(), 2);
    state.sync.only_on_device = true;
    assert_eq!(state.filter_count(), 3);
}

#[test]
fn a_book_checkbox_is_mixed_when_some_of_its_rows_are_unchecked() {
    let mut dialog = SyncDialog::new(preview());
    let dune = BookId(1);
    assert_eq!(dialog.group_check(dune), GroupCheck::On);
    dialog.toggle_merge();
    dialog.toggle_row(2);
    assert_eq!(dialog.group_check(dune), GroupCheck::Mixed);
    dialog.toggle_group(dune);
    assert_eq!(dialog.group_check(dune), GroupCheck::On);
    dialog.toggle_group(dune);
    assert_eq!(dialog.group_check(dune), GroupCheck::Off);
    assert!(!dialog.is_checked(1) && !dialog.is_checked(2));
    assert!(dialog.is_checked(3));
    assert_eq!(dialog.group_counts(dune), (0, 2));
}

#[test]
fn the_restart_notice_shows_only_while_a_collection_row_writes() {
    let notice = ryn_api::SyncNotice {
        title: "Restart the Kindle to see the collections".into(),
        text: "After you apply, eject the Kindle.".into(),
        experimental: true,
    };
    let kept = sync_row(
        1,
        1,
        "Dune",
        SyncItem::TargetOnlyShelf {
            shelf: "Sci-fi".into(),
        },
    );
    let preview = SyncPreview {
        direction: SyncDirection::ToDevice,
        rows: vec![kept.clone()],
        unread_highlights: Vec::new(),
        placed_highlights: 0,
        notice: Some(notice.clone()),
        ..preview()
    };
    let mut dialog = SyncDialog::new(preview.clone());
    assert_eq!(dialog.notice(), None);
    dialog.toggle_merge();
    assert_eq!(dialog.notice(), Some(&notice));
    let added = sync_row(
        2,
        1,
        "Dune",
        SyncItem::AddShelf {
            shelf: "Favourites".into(),
        },
    );
    let preview = SyncPreview {
        rows: vec![kept, added],
        ..preview
    };
    assert_eq!(SyncDialog::new(preview).notice(), Some(&notice));
}

#[test]
fn the_review_opens_with_the_device_options_and_newer_targets_unticked() {
    let mut preview = preview();
    preview.rows[2].target_newer = true;
    let options = DeviceOptions {
        merge: false,
        skip_finished_when_reopened: true,
        ..DeviceOptions::default()
    };
    let dialog = SyncDialog::new(preview).with_options(options);
    assert!(!dialog.merge);
    assert!(dialog.keep_finished);
    assert!(!dialog.is_checked(3));
    assert!(dialog.is_checked(1));
    let dialog = SyncDialog::new(super::tests::preview());
    assert_eq!(dialog.group_kept(BookId(1)), 1);
    assert_eq!(dialog.group_kept(BookId(2)), 0);
}

#[test]
fn the_sync_screen_keeps_the_counts_and_the_last_sync_of_the_device() {
    let mut state = ViewState::default();
    let kobo = PathBuf::from("/Volumes/KOBOeReader");
    let device = DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: kobo.clone(),
        ..Default::default()
    };
    state.sync.set_devices(vec![device.clone()]);
    let counts = ryn_api::SyncCounts::default();
    state.sync.counts = Some((kobo.clone(), counts));
    assert_eq!(state.sync.counts_of(&kobo), Some(counts));
    assert_eq!(state.sync.counts_of(Path::new("/Volumes/Other")), None);
    state.library.current = Some(LibraryId("main".into()));
    state.sync.last = Some(crate::sync::AppliedSync {
        library: LibraryId("main".into()),
        device: kobo.clone(),
        direction: SyncDirection::FromDevice,
        changes: 7,
        unticked: 1,
        placed_highlights: 0,
        at: Timestamp(0),
        forward: Vec::new(),
    });
    assert!(state.applied_sync(&kobo).is_some());
    assert!(state.applied_sync(Path::new("/Volumes/Other")).is_none());
    state.sync.set_devices(vec![DeviceInfo {
        mount_point: PathBuf::from("/Volumes/Other"),
        ..device
    }]);
    assert_eq!(state.sync.counts_of(&kobo), None);
}

#[test]
fn the_notebook_filters_by_colour() {
    let mut state = ViewState::default();
    let yellow = annotation("One.", None, None);
    let mut pink = annotation("Two.", None, None);
    pink.color = HighlightColor::Pink;
    assert!(state.notebook.notebook_shows(&yellow) && state.notebook.notebook_shows(&pink));
    state.notebook.toggle_notebook_color(HighlightColor::Pink);
    assert!(!state.notebook.notebook_shows(&yellow) && state.notebook.notebook_shows(&pink));
    state.notebook.toggle_notebook_color(HighlightColor::Pink);
    assert_eq!(state.notebook.color, None);
}

#[test]
fn the_book_facts_are_year_pages_language_and_device() {
    assert_eq!(pages(Some(880), true), Some("~880 pages".to_owned()));
    assert_eq!(pages(Some(912), false), Some("912 pages".to_owned()));
    assert_eq!(language_name("eng"), "English");
    assert_eq!(language_name("tam"), "Tamil");
    assert_eq!(language_name("xx"), "xx");
    assert_eq!(own_language_name("eng"), "English");
    assert_eq!(own_language_name("tam"), "தமிழ்");
    assert_eq!(own_language_name("fra"), "Français");
    assert_eq!(own_language_name("deu"), "Deutsch");
    assert_eq!(own_language_name("xx"), "xx");
    assert_eq!(time_read(Some(28200)), Some("7 h 50 min read".to_owned()));
    assert_eq!(time_left(Some(97200)), Some("about 27 h left".to_owned()));
    assert_eq!(time_left(Some(1500)), Some("about 25 min left".to_owned()));
    assert_eq!(time_left(None), None);
    assert_eq!(whole_percent(Some(22.4)), "22%");
    assert_eq!(whole_percent(None), "0%");
}

#[test]
fn a_book_in_progress_shows_its_progress_line() {
    let mut book = row(1);
    assert!(!book.in_progress());
    book.percent_read = Some(22.0);
    assert!(book.in_progress());
    book.percent_read = Some(100.0);
    assert!(!book.in_progress());
    assert_eq!(read_label(&book), "Read");
    book.percent_read = Some(40.0);
    assert_eq!(read_label(&book), "Continue reading");
}

#[test]
fn the_book_screen_goes_back_to_the_3d_library_that_opened_it() {
    let mut state = ViewState::default();
    state.go(Screen::Library3d);
    state.open_book_from_3d(BookId(7));
    assert_eq!(state.screen, Screen::Book);
    assert_eq!(state.book.selected, Some(BookId(7)));
    assert_eq!(state.back_target(), Screen::Library3d);
    state.go(state.back_target());
    assert_eq!(state.screen, Screen::Library3d);
    state.go(Screen::Library);
    state.open_book(BookId(8));
    assert_eq!(state.back_target(), Screen::Library);
    state.open_book_from_3d(BookId(7));
    state.go(Screen::Notebook);
    assert_eq!(state.back_target(), Screen::Library);
}

#[test]
fn the_rail_names_the_device_by_its_kind() {
    let mut kobo = DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from("/Volumes/KOBOeReader"),
        model: Some("Kobo Libra Colour".into()),
        firmware: None,
        art: None,
        id: None,
        needs_access: false,
        blocked: None,
        ..Default::default()
    };
    assert_eq!(device_label(Some(&kobo)), "Kobo");
    let kindle = DeviceInfo {
        kind: ryn_api::DeviceKind::Kindle,
        model: None,
        ..kobo.clone()
    };
    assert_eq!(device_label(Some(&kindle)), "Kindle");
    kobo.model = None;
    assert_eq!(device_label(Some(&kobo)), "Device");
    assert_eq!(device_label(None), "Device");
}

#[test]
fn reads_are_ordinals_and_dates_are_months() {
    assert_eq!(ordinal(1), "1st");
    assert_eq!(ordinal(2), "2nd");
    assert_eq!(ordinal(3), "3rd");
    assert_eq!(ordinal(11), "11th");
    assert_eq!(ordinal(22), "22nd");
    let at = Timestamp::parse_rfc3339("2024-01-15T10:00:00Z").unwrap();
    assert_eq!(month_year(at), "Jan\u{a0}2024");
    assert_eq!(day_month_year(at), "15\u{a0}Jan\u{a0}2024");
}

#[test]
fn adding_books_tells_the_counts_and_the_first_failure() {
    let report = AddReport {
        added: vec![BookId(1), BookId(2)],
        duplicates: vec![(PathBuf::from("/in/Emma.epub"), BookId(3))],
        failed: vec![],
        skipped: vec![],
        ..AddReport::default()
    };
    assert_eq!(
        add_message(&report, Some("Home library"), 0),
        (
            "Added 2 books to Home library. 1 already in the library.".to_owned(),
            false
        )
    );
    let report = AddReport {
        added: vec![BookId(1)],
        duplicates: vec![],
        failed: vec![(
            PathBuf::from("/in/Notes.epub"),
            "the file is not a valid EPUB.".into(),
        )],
        skipped: vec![],
        ..AddReport::default()
    };
    assert_eq!(
        add_message(&report, None, 0),
        (
            "Added 1 book. Notes.epub failed: the file is not a valid EPUB.".to_owned(),
            false
        )
    );
}

#[test]
fn an_upload_that_the_other_device_refuses_for_space_is_a_red_toast() {
    let full = "Sid’s iMac is almost out of space.".to_owned();
    let report = AddReport {
        failed: vec![
            (PathBuf::from("/in/Daniel Deronda.epub"), full.clone()),
            (PathBuf::from("/in/Romola.epub"), full.clone()),
            (PathBuf::from("/in/Silas Marner.epub"), full),
        ],
        ..AddReport::default()
    };
    assert_eq!(
        add_message(&report, Some("Home library"), 0),
        (
            "No books added. Daniel Deronda.epub failed: Sid’s iMac is almost out of space. 2 more failed."
                .to_owned(),
            true
        )
    );
}

#[test]
fn a_comic_without_pages_is_skipped_with_its_reason() {
    let report = AddReport {
        added: vec![BookId(1)],
        duplicates: vec![],
        failed: vec![],
        skipped: vec![(
            PathBuf::from("/in/no-pages.cbz"),
            ryn_api::SkipReason::NoPages,
        )],
        ..AddReport::default()
    };
    assert_eq!(
        add_message(&report, Some("Home library"), 0),
        (
            "Added 1 book to Home library. Skipped “no-pages.cbz”: it has no page images."
                .to_owned(),
            false
        )
    );
}

#[test]
fn the_toast_of_a_drop_counts_the_skipped_files() {
    let report = AddReport {
        added: vec![BookId(1), BookId(2)],
        duplicates: vec![],
        failed: vec![],
        skipped: vec![],
        ..AddReport::default()
    };
    assert_eq!(
        add_message(&report, Some("Home library"), 1).0,
        "Added 2 books to Home library. 1 file skipped."
    );
    assert_eq!(
        add_message(&report, Some("Home library"), 3).0,
        "Added 2 books to Home library. 3 files skipped."
    );
    let none = AddReport {
        added: vec![],
        duplicates: vec![(PathBuf::from("/in/Emma.epub"), BookId(3))],
        failed: vec![],
        skipped: vec![],
        ..AddReport::default()
    };
    assert_eq!(
        add_message(&none, Some("Home library"), 0).0,
        "No books added. 1 already in the library."
    );
}

fn remote(state: ryn_api::LinkState, level: Level) -> ryn_api::Connection {
    ryn_api::Connection {
        target: ryn_api::Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state,
        name: "Sid’s iMac".into(),
        level: Some(level),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
        guest_sees: Default::default(),
    }
}

fn import_job(library: &str) -> ryn_api::Job {
    ryn_api::Job {
        id: ryn_api::JobId(7),
        kind: ryn_api::JobKind::Import,
        library: LibraryId(library.into()),
        state: ryn_api::JobState::Running,
        done: 214,
        total: 1206,
        percent: 18,
        current: Some("Middlemarch".into()),
        step: None,
        seconds_left: Some(360),
        message: None,
        warnings: vec![],
        problem_books: 0,
        device: None,
    }
}

#[test]
fn the_status_card_stacks_the_import_the_changes_and_the_device() {
    let mut state = ViewState {
        server: ServerState {
            connection: remote(ryn_api::LinkState::Connected, Level::Admin),
            ..ServerState::default()
        },
        ..ViewState::default()
    };
    state.library.extras.jobs = vec![import_job("home")];
    state.library.extras.pending = ryn_api::PendingChanges {
        books: 1,
        highlights: 2,
        bookmarks: 0,
        words: 0,
    };
    state.library.extras.pending_peak = 5;
    state.sync.set_devices(vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: "/Volumes/KOBOeReader".into(),
        model: Some("Kobo Clara 2E".into()),
        ..Default::default()
    }]);
    let sections = card_sections(&state);
    assert_eq!(sections.len(), 3);
    assert!(
        matches!(&sections[0], CardSection::Import { line, percent: 18, .. }
        if line == "214 of 1,206 · 6 min left")
    );
    assert_eq!(
        sections[1],
        CardSection::Sending {
            title: "Sending to Sid’s iMac".into(),
            line: "2 of 5 changes from offline".into(),
        }
    );
    assert!(matches!(&sections[2], CardSection::Device { title, .. } if title == "Kobo Clara 2E"));
}

#[test]
fn an_import_alone_shows_its_percent_and_no_empty_device() {
    let mut state = ViewState::default();
    state.library.extras.jobs = vec![import_job("calibre")];
    assert_eq!(
        card_sections(&state),
        vec![CardSection::Import {
            title: "Importing from calibre".into(),
            percent: 18,
            line: "214 of 1,206 · 6 min left".into(),
            note: "About 6 min left".into(),
        }]
    );
}

#[test]
fn a_device_that_is_not_paired_yet_does_not_show_as_connected() {
    for link in [
        ryn_api::LinkState::NeedsPairing,
        ryn_api::LinkState::Waiting,
        ryn_api::LinkState::Removed,
        ryn_api::LinkState::NoAnswer,
    ] {
        let mut connection = remote(link.clone(), Level::Guest);
        connection.level = None;
        let mut state = ViewState {
            server: ServerState {
                connection: connection.clone(),
                ..ServerState::default()
            },
            ..ViewState::default()
        };
        state.server.macs.requests = vec![ryn_api::PairRequest {
            id: "c".into(),
            name: "Mac C".into(),
            address: "192.168.1.30".into(),
            number: "418203".into(),
            at: ryn_api::Timestamp(0),
        }];
        assert_eq!(
            switcher_line(&connection, Some(0), false),
            "No books yet",
            "{link:?}"
        );
        assert_eq!(state.level(), Level::Admin, "{link:?}");
        assert_eq!(sync_place(&state), SyncPlace::Shown, "{link:?}");
        let sections = card_sections(&state);
        assert!(
            !sections
                .iter()
                .any(|s| matches!(s, CardSection::Guest { .. })),
            "{link:?} {sections:?}"
        );
        assert!(
            matches!(&sections[0], CardSection::Request { name, .. } if name == "Mac C"),
            "{link:?} {sections:?}"
        );
    }
}

#[test]
fn the_changes_wait_while_the_other_device_is_away() {
    let mut state = ViewState {
        server: ServerState {
            connection: remote(ryn_api::LinkState::Unreachable, Level::Reading),
            ..ServerState::default()
        },
        ..ViewState::default()
    };
    state.library.extras.pending = ryn_api::PendingChanges {
        books: 1,
        highlights: 3,
        bookmarks: 0,
        words: 0,
    };
    state.library.extras.pending_waits = true;
    assert_eq!(
        card_sections(&state),
        vec![CardSection::Waiting {
            line: "Progress in 1 book and 3 highlights go to Sid’s iMac when it is back.".into(),
        }]
    );
}

#[test]
fn an_access_request_follows_the_requests_to_pair() {
    let mut state = ViewState::default();
    state
        .server
        .macs
        .access_requests
        .push(ryn_api::AccessRequest {
            id: "air".into(),
            name: "Sid’s MacBook Air".into(),
            current: Level::Reading,
            level: Level::Admin,
            at: Timestamp(0),
        });
    assert_eq!(
        card_sections(&state),
        vec![CardSection::Access {
            id: "air".into(),
            name: "Sid’s MacBook Air".into(),
            line: "Asks for Admin access. It has Read now.".into(),
            level: Level::Admin,
            at: Timestamp(0),
        }]
    );
}

#[test]
fn an_empty_library_shows_the_welcome() {
    let mut state = ViewState::default();
    state.set_libraries(vec![LibraryInfo {
        id: LibraryId("home".into()),
        name: "My library".into(),
        data_folder: PathBuf::from("/l"),
    }]);
    assert!(!state.shows_welcome(), "not before the books load");
    state.set_rows(vec![], Facets::default());
    assert!(state.shows_welcome());
    state.library.set_search("ishi");
    assert!(!state.shows_welcome(), "a search that finds nothing");
    state.library.set_search("");
    state.library.extras.jobs = vec![import_job("home")];
    assert!(
        !state.shows_welcome(),
        "the books of an import are on the way"
    );
    state.library.extras.jobs.clear();
    state.go(Screen::Notebook);
    assert!(!state.shows_welcome());
}

#[test]
fn a_library_whose_list_failed_after_a_switch_does_not_show_as_empty() {
    let library = |id: &str| LibraryInfo {
        id: LibraryId(id.into()),
        name: id.into(),
        data_folder: PathBuf::from("/l"),
    };
    let work = LibraryId("work".into());
    let mut state = ViewState::default();
    state.set_libraries(vec![library("home"), library("work")]);
    let one = Facets {
        total: 1,
        ..Facets::default()
    };
    state.set_rows(vec![row(1)], one.clone());
    state.library.query_facets = Some(one);
    state.library.library_books.insert(work.clone(), 412);

    state.select_library(work.clone());
    state.finish_call(
        None,
        Err::<(), _>(ryn_api::ApiError::new(
            ryn_api::ErrorKind::Other,
            "The folder is gone.",
        )),
    );

    assert!(!state.shows_welcome());
    assert_eq!(state.library.library_line(&work), "412 books");
    assert_eq!(state.switcher_line(), "");
    assert_eq!(state.status_tab_shown_count(None), None);
    let file = PathBuf::from("/b/One.epub");
    assert_eq!(
        state.queued_files(vec![file.clone()]),
        crate::server::state::QueuedFiles::Open(vec![file]),
        "a file from outside still opens"
    );
}

#[test]
fn the_library_of_an_away_device_shows_all_or_the_books_offline() {
    let mut state = ViewState::default();
    let rows = vec![row(1), row(2), row(3)];
    state.set_rows(
        rows,
        Facets {
            total: 3,
            ..Facets::default()
        },
    );
    state.library.offline = [BookId(2)].into_iter().collect();
    assert_eq!(state.library.offline_tab_counts(), (3, 1));
    state.library.extras.only_offline = true;
    let shown: Vec<BookId> = state.visible_rows().iter().map(|r| r.id).collect();
    assert_eq!(shown, vec![BookId(2)]);
}

#[test]
fn without_a_library_every_place_shows_the_welcome() {
    let mut state = ViewState::default();
    assert!(state.shows_welcome());
    state.go(Screen::Notebook);
    assert!(state.shows_welcome());
}

#[test]
fn typed_search_text_opens_the_results_from_the_first() {
    let mut state = ViewState::default();
    state.library.extras.search_index = 3;
    state.type_search(" ishi ");
    assert_eq!(state.library.query.filter.text.as_deref(), Some("ishi"));
    assert!(state.library.extras.search_open);
    assert_eq!(state.library.extras.search_index, 0);
    state.library.extras.search_index = 2;
    state.type_search("  ");
    assert_eq!(state.library.query.filter.text, None);
    assert!(!state.library.extras.search_open);
    assert_eq!(state.library.extras.search_index, 0);
}

#[test]
fn only_the_3d_library_and_the_book_screen_keep_the_3d_library_open() {
    assert!(Screen::Library3d.keeps_library_3d());
    assert!(Screen::Book.keeps_library_3d());
    for screen in [
        Screen::Library,
        Screen::Notebook,
        Screen::Sync,
        Screen::Stats,
        Screen::Health,
        Screen::Series,
    ] {
        assert!(!screen.keeps_library_3d(), "{screen:?}");
    }
}

#[test]
fn a_started_fetch_run_starts_its_kind_and_joins_the_jobs() {
    let mut state = ViewState::default();
    let mut covers = import_job("home");
    covers.kind = ryn_api::JobKind::FindCovers;
    state.library.extras.jobs = vec![covers.clone()];
    state.apply_fetch_started(covers.clone());
    let home = LibraryId("home".into());
    assert_eq!(state.covers_of(&home).job, Some(covers.id));
    assert_eq!(state.details_of(&home).job, None);
    assert_eq!(state.library.extras.jobs, vec![covers.clone()]);
    let mut details = import_job("home");
    details.id = ryn_api::JobId(8);
    details.kind = ryn_api::JobKind::FetchDetails;
    state.apply_fetch_started(details.clone());
    assert_eq!(state.details_of(&home).job, Some(details.id));
    assert_eq!(state.details_of(&home).library, Some(home.clone()));
    assert_eq!(state.covers_of(&home).job, Some(covers.id));
    assert_eq!(state.library.extras.jobs, vec![covers, details]);
}
