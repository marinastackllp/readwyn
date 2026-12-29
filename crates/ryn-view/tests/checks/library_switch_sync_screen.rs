use std::path::PathBuf;

use ryn_api::{
    BookId, ChangeCount, DeviceContents, DeviceInfo, LibraryId, LibraryInfo, SyncCounts,
    SyncDirection, SyncRecord, SyncReport, Timestamp,
};
use ryn_view::state::ViewState;
use ryn_view::sync::{AppliedSummary, CardFacts, SyncLoaded, direction_cards};

fn novels() -> LibraryId {
    LibraryId("novels".into())
}

fn work() -> LibraryId {
    LibraryId("work".into())
}

fn kobo() -> PathBuf {
    PathBuf::from("/Volumes/KOBOeReader")
}

fn kobo_facts(library: &str) -> CardFacts<'_> {
    CardFacts {
        maker: "Kobo",
        known_maker: true,
        kind: ryn_api::DeviceKind::Kobo,
        lacks: &[],
        library,
        adding: false,
        shares_no_book: false,
        placed_highlights: 0,
        count_failed: None,
    }
}

fn info(id: LibraryId, name: &str) -> LibraryInfo {
    LibraryInfo {
        id,
        name: name.into(),
        data_folder: PathBuf::from(format!("/libraries/{name}")),
    }
}

fn novels_with_a_kobo() -> ViewState {
    let mut state = ViewState::default();
    state.library.libraries = vec![info(novels(), "Novels"), info(work(), "Work")];
    state.library.current = Some(novels());
    state.sync.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: kobo(),
        model: Some("Kobo Clara 2E".into()),
        ..Default::default()
    }];
    state
}

fn from_device_summary(state: &ViewState) -> AppliedSummary {
    AppliedSummary {
        direction: SyncDirection::FromDevice,
        changes: 7,
        unticked: 0,
        placed_highlights: 0,
        name: "Kobo Clara 2E".into(),
        device: Some(kobo()),
        forward: vec!["Middlemarch".into()],
        device_seq: state.sync.device_seq(),
    }
}

fn work_counts() -> SyncCounts {
    SyncCounts {
        from_device: ChangeCount {
            changes: 8,
            books: 3,
        },
        to_device: ChangeCount {
            changes: 2,
            books: 1,
        },
    }
}

fn record(name: &str) -> SyncRecord {
    SyncRecord {
        at: Timestamp(0),
        peer: "kobo:1".into(),
        name: name.into(),
        direction: Some(SyncDirection::FromDevice),
        changes: 7,
        unticked: 0,
        left_out: 0,
    }
}

#[test]
fn the_sync_screen_of_another_library_does_not_show_the_sync_of_the_library_before() {
    let kobo = kobo();
    let mut state = novels_with_a_kobo();

    let summary = from_device_summary(&state);
    let _ = state.apply_sync(&novels(), SyncReport::default(), summary);

    let _ = state.choose_library(work());
    state.sync.counts = Some((kobo.clone(), work_counts()));

    let [from_device, to_device] = direction_cards(
        state.sync.counts_of(&kobo),
        state.applied_sync(&kobo),
        &kobo_facts(&state.sync_library_name()),
        Timestamp::now(),
    );
    assert!(
        !from_device.done,
        "the card Device → Readwyn of \"Work\" says \"Up to date\" with the text {:?}: it \
         shows the sync that \"Novels\" applied before the switch, though \"Work\" has 8 \
         changes to bring from the device",
        from_device.text
    );
    assert!(
        !to_device.text.contains("Middlemarch"),
        "the card Readwyn → Device of \"Work\" says {:?}: it names a book of \"Novels\", \
         the library before the switch",
        to_device.text
    );
    assert!(
        !to_device.next,
        "the card Readwyn → Device of \"Work\" is the next direction after a sync of \"Novels\""
    );
}

#[test]
fn the_sync_of_a_library_shows_again_when_its_library_does() {
    let kobo = kobo();
    let mut state = novels_with_a_kobo();
    let summary = from_device_summary(&state);
    let _ = state.apply_sync(&novels(), SyncReport::default(), summary);
    let _ = state.choose_library(work());
    assert!(state.applied_sync(&kobo).is_none());

    let _ = state.choose_library(novels());
    let applied = state.applied_sync(&kobo).map(|a| (a.direction, a.changes));
    assert_eq!(applied, Some((SyncDirection::FromDevice, 7)));
}

#[test]
fn a_late_apply_of_the_library_before_marks_no_card_of_the_library_after() {
    let kobo = kobo();
    let mut state = novels_with_a_kobo();
    let _ = state.choose_library(work());
    let summary = from_device_summary(&state);
    let _ = state.apply_sync(&novels(), SyncReport::default(), summary);
    state.sync.counts = Some((kobo.clone(), work_counts()));

    let [from_device, to_device] = direction_cards(
        state.sync.counts_of(&kobo),
        state.applied_sync(&kobo),
        &kobo_facts(&state.sync_library_name()),
        Timestamp::now(),
    );
    assert!(
        !from_device.done,
        "a late apply of \"Novels\" marks the card Device → Readwyn of \"Work\": {:?}",
        from_device.text
    );
    assert!(
        !to_device.text.contains("Middlemarch"),
        "a late apply of \"Novels\" names its book on the card of \"Work\": {:?}",
        to_device.text
    );

    let _ = state.choose_library(novels());
    assert!(state.applied_sync(&kobo).is_some());
}

#[test]
fn a_switch_of_the_library_drops_the_counts_the_recent_syncs_and_the_device_contents() {
    let kobo = kobo();
    let mut state = novels_with_a_kobo();
    state.sync.counts = Some((kobo.clone(), work_counts()));
    state.sync.recent = vec![record("Kobo Clara 2E")];
    state.sync.device_contents = Some(DeviceContents {
        in_library: vec![BookId(5)],
        ..Default::default()
    });

    let _ = state.choose_library(work());

    assert_eq!(
        state.sync.counts_of(&kobo),
        None,
        "the counts of \"Novels\" show on the Sync screen and the device card of \"Work\""
    );
    assert!(
        state.sync.recent.is_empty(),
        "\"Recent syncs\" of \"Work\" lists the syncs of \"Novels\""
    );
    assert!(
        !state.sync.on_device(BookId(5)),
        "book 5 of \"Work\" is on the device because book 5 of \"Novels\" is"
    );
}

#[test]
fn a_late_load_of_the_library_before_changes_nothing_after_a_switch() {
    let kobo = kobo();
    let mut state = novels_with_a_kobo();
    let load = state.sync.load_request(Some(novels()));
    let contents = state
        .sync
        .device_contents_request(Some(novels()))
        .expect("the Kobo can answer");

    let _ = state.choose_library(work());
    state.sync.apply_load(
        &load,
        SyncLoaded {
            counts: Some((kobo.clone(), Ok(work_counts()))),
            options: None,
            recent: vec![record("Kobo Clara 2E")],
            known: Vec::new(),
        },
    );
    state.sync.apply_device_contents(
        &contents,
        DeviceContents {
            in_library: vec![BookId(5)],
            ..Default::default()
        },
    );

    assert_eq!(
        state.sync.counts_of(&kobo),
        None,
        "the late counts of \"Novels\" show on the Sync screen of \"Work\""
    );
    assert!(
        state.sync.recent.is_empty(),
        "the late recent syncs of \"Novels\" show in \"Work\""
    );
    assert!(
        !state.sync.on_device(BookId(5)),
        "the late device contents of \"Novels\" show in \"Work\""
    );
}
