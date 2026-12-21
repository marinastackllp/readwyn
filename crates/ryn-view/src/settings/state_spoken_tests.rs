//! The words of the rows of Settings for a screen reader, and the saved name that shows at
//! once (`docs/ui/accessibility.md`, "The robots").

use std::path::PathBuf;

use super::*;

fn at(date: &str) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("{date}T12:00:00Z")).unwrap()
}

fn kobo(connected: bool) -> KnownDevice {
    KnownDevice {
        key: "kobo:1".into(),
        name: "Kobo Libra Colour".into(),
        custom_name: None,
        model: Some("Kobo Libra Colour".into()),
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: at("2026-12-01"),
        last_synced: None,
        books: 21,
        connected: connected.then(|| PathBuf::from("/media/KOBOeReader")),
    }
}

fn library(id: &str, name: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: name.into(),
        data_folder: PathBuf::from("/data"),
    }
}

/// settings-libraries-row-text: Orca read "· open now", the lines of every library run
/// together, and no name. The row says its lines in sentences, as the description of its
/// Rename button, which says the name: Orca 46 dropped the row with the name in it as too
/// like the name of the button ("Rename Home library…" and "Home library. 0 books.").
#[test]
fn a_library_row_says_its_lines_in_sentences_without_its_name() {
    let now = at("2026-12-02");
    let stats = LibraryStats {
        books: 21,
        size_bytes: 13_000_000,
        reclaimable_bytes: 120_000_000,
        compacted_at: Some(at("2026-10-12")),
        ..LibraryStats::default()
    };
    assert_eq!(
        library_lines_spoken(true, &stats, None, now),
        "Open now. 21 books, 13 MB. 120 MB to free, last freed 12\u{a0}Oct."
    );
    assert_eq!(
        library_lines_spoken(false, &stats, None, now),
        "21 books, 13 MB. 120 MB to free, last freed 12\u{a0}Oct."
    );
    let spoken = library_lines_spoken(false, &stats, Some(40), now);
    assert!(spoken.ends_with("Freeing space, 40%."), "{spoken}");
    assert!(!spoken.contains('·'), "{spoken}");
}

/// The row of a new, empty library says no compact line: "Nothing to free, never compacted"
/// is noise that a reader cannot act on, because its Compact button is no tab stop. A
/// library with something to free, or that was compacted, still says it.
#[test]
fn a_library_with_nothing_to_compact_says_no_compact_line() {
    let now = at("2026-12-02");
    let stats = LibraryStats {
        books: 21,
        size_bytes: 13_000_000,
        ..LibraryStats::default()
    };
    assert_eq!(
        library_lines_spoken(true, &stats, None, now),
        "Open now. 21 books, 13 MB."
    );
    assert_eq!(
        library_lines_spoken(false, &stats, None, now),
        "21 books, 13 MB."
    );
    let freed = LibraryStats {
        reclaimable_bytes: 120_000_000,
        ..stats.clone()
    };
    let spoken = library_lines_spoken(false, &freed, None, now);
    assert!(spoken.ends_with("120 MB to free, never freed."), "{spoken}");
    let compacted = LibraryStats {
        compacted_at: Some(at("2026-12-02")),
        ..stats.clone()
    };
    let spoken = library_lines_spoken(false, &compacted, None, now);
    assert!(
        spoken.ends_with("Nothing to free, last freed today."),
        "{spoken}"
    );
    // Removed books wait for compaction: the Compact button is on, and the line says it.
    let removed = LibraryStats {
        removed_books: 2,
        ..stats.clone()
    };
    let spoken = library_lines_spoken(false, &removed, None, now);
    assert!(
        spoken.ends_with("Nothing to free, never freed."),
        "{spoken}"
    );
}

/// The Rename button of a new library takes the focus with the row of the save, and the
/// load gives the row its figures. A library without books says no size, so the row says
/// the same words before the load, with no figures, and after it, with the figures of an
/// empty library: otherwise Orca says the row twice.
#[test]
fn a_new_library_says_the_same_row_before_and_after_the_load() {
    let now = at("2026-12-02");
    let before = library_lines_spoken(false, &LibraryStats::default(), None, now);
    let loaded = LibraryStats {
        size_bytes: 1_024,
        ..LibraryStats::default()
    };
    let after = library_lines_spoken(false, &loaded, None, now);
    assert_eq!(before, "0 books.");
    assert_eq!(after, before);
}

/// ereader-row-name-loose-text: the name of an e-reader was a loose text apart from its
/// line. The row says both in sentences.
#[test]
fn an_ereader_row_says_its_name_and_its_line_in_sentences() {
    assert_eq!(
        ereader_row_spoken(&kobo(false)),
        "Kobo Libra Colour. 21 books synced, syncing since 1\u{a0}Dec\u{a0}2026."
    );
    assert_eq!(
        ereader_row_spoken(&kobo(true)),
        "Kobo Libra Colour, connected. 21 books synced, syncing since 1\u{a0}Dec\u{a0}2026."
    );
}

/// settings-library-name-save-drops-focus, settings-ereader-name-save-drops-focus: the
/// Rename button that takes the focus after the save says the saved name at once.
#[test]
fn a_saved_name_shows_in_its_row_at_once() {
    let mut state = SettingsState {
        libraries: vec![library("home", "My library"), library("travel", "Travel")],
        ereaders: vec![kobo(false)],
        ..SettingsState::default()
    };
    state.show_saved_name(&NameRequest {
        editing: Editing::Library(LibraryId("home".into())),
        name: "Home library".into(),
    });
    let names: Vec<&str> = state.libraries.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Home library", "Travel"]);
    state.show_saved_name(&NameRequest {
        editing: Editing::Ereader("kobo:1".into()),
        name: "Bedside Kobo".into(),
    });
    assert_eq!(state.ereaders[0].name, "Bedside Kobo");
    assert_eq!(
        state.ereaders[0].custom_name.as_deref(),
        Some("Bedside Kobo")
    );
    // A new library shows its row at once, with no id, until the list loads again.
    state.show_saved_name(&NameRequest {
        editing: Editing::NewLibrary,
        name: "Poetry".into(),
    });
    let names: Vec<&str> = state.libraries.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Home library", "Travel", "Poetry"]);
    assert_eq!(state.libraries[2].id, pending_library_id());
    state.show_saved_name(&NameRequest {
        editing: Editing::NewLibrary,
        name: "Poetry".into(),
    });
    assert_eq!(state.libraries.len(), 3, "one row for each name");
}
