use super::*;
use crate::sync::send_offers_eject;

fn kobo() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from("/Volumes/KOBOeReader"),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }
}

fn record() -> KnownDevice {
    KnownDevice {
        key: "kobo:1".into(),
        name: "Kobo Clara 2E".into(),
        custom_name: None,
        model: Some("Kobo Clara 2E".into()),
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: Timestamp::parse_rfc3339("2024-03-14T10:00:00Z").expect("a time"),
        last_synced: None,
        books: 31,
        connected: None,
    }
}

fn sync_with_record() -> SyncState {
    SyncState {
        devices: vec![kobo()],
        known: vec![record()],
        ..SyncState::default()
    }
}

#[test]
fn rename_shows_only_for_a_device_with_a_record() {
    let mut sync = SyncState {
        devices: vec![kobo()],
        ..SyncState::default()
    };
    assert!(sync.rename_target().is_none(), "a device without a record");
    assert_eq!(sync.start_rename(), None);
    assert!(!sync.renames());
    let sync = sync_with_record();
    assert_eq!(sync.rename_target().map(|k| k.key.as_str()), Some("kobo:1"));
}

#[test]
fn a_saved_name_shows_at_once_and_closes_the_field() {
    let mut sync = sync_with_record();
    assert_eq!(sync.start_rename().as_deref(), Some("Kobo Clara 2E"));
    assert!(sync.renames());
    let request = sync.rename_request("  Bedside Kobo ");
    assert_eq!(
        request,
        Some(DeviceRename {
            key: "kobo:1".into(),
            name: "Bedside Kobo".into(),
            old_name: "Kobo Clara 2E".into(),
            old_custom_name: None,
        })
    );
    assert!(!sync.renames(), "the field closes");
    assert_eq!(sync.known[0].name, "Bedside Kobo");
    assert_eq!(sync.known[0].custom_name.as_deref(), Some("Bedside Kobo"));
    let device = kobo();
    assert_eq!(
        device.shown_name(None, sync.known_of(&device)),
        "Bedside Kobo"
    );
}

#[test]
fn a_rename_that_fails_shows_the_old_name_again_and_a_second_save_sends_it() {
    let mut state = ViewState {
        sync: sync_with_record(),
        ..ViewState::default()
    };
    state.sync.start_rename();
    let Some(request) = state.sync.rename_request("Bedside Kobo") else {
        panic!("the new name is sent");
    };
    let refused = || ApiError::other("The disk is full.");
    state.apply_rename_failed(&request, refused());
    assert_eq!(state.notices.message.as_deref(), Some("The disk is full."));
    assert_eq!(state.sync.known[0].name, "Kobo Clara 2E");
    assert_eq!(state.sync.known[0].custom_name, None);
    assert_eq!(state.sync.start_rename().as_deref(), Some("Kobo Clara 2E"));
    assert!(state.sync.rename_request("Bedside Kobo").is_some());

    state.sync.known[0].name = "Travel Kobo".into();
    state.apply_rename_failed(&request, refused());
    assert_eq!(
        state.sync.known[0].name, "Travel Kobo",
        "a later name stays"
    );
}

#[test]
fn cancel_or_an_empty_name_keeps_the_old_name() {
    let mut sync = sync_with_record();
    sync.start_rename();
    sync.cancel_rename();
    assert!(!sync.renames());
    assert_eq!(sync.rename_request("Bedside Kobo"), None, "no edit is open");
    sync.start_rename();
    assert_eq!(sync.rename_request("   "), None);
    assert!(!sync.renames());
    assert_eq!(sync.known[0].name, "Kobo Clara 2E");
}

#[test]
fn the_toast_of_a_send_offers_eject_while_it_shows() {
    let mut state = ViewState::default();
    state.sync.devices = vec![kobo()];
    state
        .notices
        .info("Copied to the device. Eject the device so it adds the book.");
    assert!(state.offer_eject(true));
    assert!(state.eject_offered());
    state
        .notices
        .info("Ejected Kobo Clara 2E. You can unplug it.");
    assert!(!state.eject_offered());
}

#[test]
fn a_send_that_copied_nothing_or_no_device_offers_no_eject() {
    let mut state = ViewState::default();
    state.sync.devices = vec![kobo()];
    state.notices.info("Already on the device.");
    assert!(!state.offer_eject(false));
    assert!(!state.eject_offered());
    let mut state = ViewState::default();
    state
        .notices
        .info("Copied to the device. Eject the device so it adds the book.");
    assert!(!state.offer_eject(true), "no device to eject");
}

#[test]
fn a_send_offers_eject_only_if_it_copied_and_skipped_nothing() {
    let copied = ryn_api::SendReport {
        copied: vec![BookId(1)],
        ..Default::default()
    };
    assert!(send_offers_eject(&copied));
    assert!(!send_offers_eject(&ryn_api::SendReport::default()));
    let skipped = ryn_api::SendReport {
        copied: vec![BookId(1)],
        skipped: vec![(BookId(2), "not an EPUB".into())],
        ..Default::default()
    };
    assert!(!send_offers_eject(&skipped));
}

#[test]
fn the_toast_of_an_eject_says_that_it_waits_while_a_write_goes_on() {
    let mut state = ViewState {
        sync: sync_with_record(),
        ..ViewState::default()
    };
    state.sync.devices[0].writing = true;
    let line = ryn_text::text!("sync-screen-ejecting-the-device");
    let request = state.sync.begin_eject().expect("a device to eject");
    state.begin_call(Some(line));
    let shown = |state: &ViewState| state.toast().expect("the toast of the eject");
    let toast = shown(&state);
    assert!(toast.busy);
    assert_eq!(
        toast.text,
        "Waiting for Readwyn to finish writing, then ejecting the device…"
    );
    assert_eq!(
        state.ask_quit(Vec::new()),
        crate::import::quit::QuitStep::Now
    );

    state.sync.devices[0].writing = false;
    assert_eq!(shown(&state).text, "Ejecting the device…");

    state.sync.devices[0].writing = true;
    state.end_call(Some(line));
    state.sync.end_eject(&request.mount);
    state.begin_call(Some("Copying to the device"));
    assert_eq!(shown(&state).text, "Copying to the device…");
}

fn load_of(sync: &mut SyncState, known: KnownDevice) {
    let asked = SyncLoadRequest {
        library: None,
        mount: None,
        key: None,
        seq: sync.loads_asked.ask(),
    };
    let loaded = EreadersReloaded {
        known: Some(vec![known]),
        ..EreadersReloaded::default()
    };
    sync.apply_parts(&asked, loaded);
}

#[test]
fn the_old_name_that_a_late_load_shows_again_is_sent() {
    let mut sync = sync_with_record();
    sync.start_rename();
    assert_eq!(
        sync.rename_request("Kobo Clara 2E"),
        None,
        "nothing changed"
    );
    sync.start_rename();
    assert!(sync.rename_request("Bedside Kobo").is_some());
    load_of(&mut sync, record());
    assert_eq!(sync.start_rename().as_deref(), Some("Kobo Clara 2E"));
    let back = sync.rename_request("Kobo Clara 2E");
    assert_eq!(back.map(|r| r.name).as_deref(), Some("Kobo Clara 2E"));
}
