//! The lines of the device card after a send and with more than one e-reader
//! (`LibraryDeviceHints.dc.html`), and a device without a book of the library
//! (`SyncNoneShared.dc.html`).

use ryn_api::{ChangeCount, DeviceBookInfo};

use super::*;

const MOUNT: &str = "/media/first";

fn kobo() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from(MOUNT),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }
}

fn contents(in_library: &[u64], not_yet_added: u32) -> DeviceContents {
    DeviceContents {
        in_library: in_library.iter().map(|id| BookId(*id)).collect(),
        not_in_library: vec![],
        registered: None,
        not_yet_added,
    }
}

/// The sync state of a Kobo with `contents` and with `changes` changes from the device.
fn sync(contents: Option<DeviceContents>, changes: u32) -> SyncState {
    SyncState {
        devices: vec![kobo()],
        device_contents: contents,
        counts: Some((
            MOUNT.into(),
            SyncCounts {
                from_device: ChangeCount { changes, books: 1 },
                to_device: ChangeCount::default(),
            },
        )),
        ..SyncState::default()
    }
}

/// The card keeps the count of the sent books until the eject, and is not "up to date".
#[test]
fn the_card_says_how_many_books_the_eject_adds() {
    let state = sync(Some(contents(&[1], 1)), 0);
    assert_eq!(state.card_line(&kobo()), "Connected");
    assert_eq!(state.card_hints(), ["Eject to add 1 book"]);
    assert_eq!(state.card_spoken(&kobo()), "Connected. Eject to add 1 book");
    assert_eq!(
        sync(Some(contents(&[1, 2, 3], 3)), 0).card_hints(),
        ["Eject to add 3 books"]
    );
    // With changes to review, the line keeps them.
    let state = sync(Some(contents(&[1, 2], 1)), 8);
    assert_eq!(state.card_line(&kobo()), "Connected · 8 changes to review");
    assert_eq!(state.card_hints(), ["Eject to add 1 book"]);
    // The Kobo added the books, or Readwyn does not know its contents: no line.
    let state = sync(Some(contents(&[1], 0)), 0);
    assert_eq!(state.card_line(&kobo()), "Connected · up to date");
    assert!(state.card_hints().is_empty());
    assert!(sync(None, 0).card_hints().is_empty());
}

/// The card shows one e-reader, and says how many more are connected.
#[test]
fn the_card_says_that_more_e_readers_are_connected() {
    let mut state = sync(Some(contents(&[1], 1)), 0);
    let kindle = DeviceInfo {
        name: "Kindle".into(),
        mount_point: PathBuf::from("/media/second"),
        model: Some("Kindle".into()),
        ..Default::default()
    };
    state.devices.push(kindle.clone());
    assert_eq!(
        state.card_hints(),
        ["Eject to add 1 book", "1 more e-reader is connected"]
    );
    assert_eq!(
        state.card_spoken(&kobo()),
        "Connected. Eject to add 1 book. 1 more e-reader is connected"
    );
    state.devices.push(kindle);
    assert_eq!(state.card_hints()[1], "2 more e-readers are connected");
}

/// A device without a book of the library is not "up to date": there is nothing to compare.
#[test]
fn a_device_that_shares_no_book_is_not_up_to_date() {
    let state = sync(Some(contents(&[], 0)), 0);
    assert!(state.shares_no_book());
    assert_eq!(state.card_line(&kobo()), "Connected");
    assert_eq!(state.menu_sync_line(), "Choose what to sync");
    // The books that only the device has keep their line.
    let mut only_there = contents(&[], 0);
    only_there.not_in_library = vec![DeviceBookInfo {
        title: "Silas Marner".into(),
        author: None,
        path: "Silas Marner.epub".into(),
        on_card: false,
        percent_read: None,
        in_device_database: true,
        size: None,
    }];
    let state = sync(Some(only_there), 0);
    assert!(state.shares_no_book());
    assert_eq!(
        state.card_line(&kobo()),
        "Connected · 1 book not in this library"
    );
    assert!(!sync(Some(contents(&[1], 0)), 0).shares_no_book());
}

/// While Readwyn does not know the books on the device, it does not say that none is shared.
#[test]
fn an_unread_device_does_not_say_that_no_book_is_shared() {
    assert!(!sync(None, 0).shares_no_book(), "the contents did not load");
    let mut locked = sync(Some(contents(&[], 0)), 0);
    locked.devices[0].needs_access = true;
    assert!(!locked.shares_no_book(), "Readwyn has no access");

    let mut view = ViewState {
        sync: sync(Some(contents(&[], 0)), 0),
        ..ViewState::default()
    };
    let ask = |view: &mut ViewState| {
        view.sync
            .device_contents_request(Some(LibraryId("home".into())))
            .expect("a request")
    };
    let asked = ask(&mut view);
    let failed = ApiError::new(ErrorKind::Io, "The Kobo cannot be read.");
    view.apply_device_contents_reply(&asked, Err(failed));
    assert!(!view.sync.shares_no_book(), "the last read failed");
    let asked = ask(&mut view);
    view.apply_device_contents_reply(&asked, Ok(contents(&[], 0)));
    assert!(view.sync.shares_no_book(), "a later read answered");
}
