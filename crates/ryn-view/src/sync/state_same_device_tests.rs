//! The same device keeps what the Sync screen shows of it when only its details change
//! (`docs/ui/accessibility.md`, "The robots"). The check for devices every two seconds finds
//! other details of the same Kobo: otherwise the books that only the Kobo has leave the
//! screen until the next load comes back, and the screen reader loses the focus on "Show".

use super::*;
use ryn_api::DeviceBookInfo;

fn kobo(id: &str, free: u64) -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: "/Volumes/KOBOeReader".into(),
        model: Some("Kobo Libra Colour".into()),
        id: Some(id.into()),
        key: Some(format!("kobo:{id}")),
        free_bytes: Some(free),
        capacity_bytes: Some(32_000_000_000),
        book_count: Some(22),
        ..Default::default()
    }
}

fn contents() -> DeviceContents {
    DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![DeviceBookInfo {
            title: "Silas Marner".into(),
            author: Some("George Eliot".into()),
            path: "Silas Marner.epub".into(),
            on_card: false,
            percent_read: None,
            in_device_database: true,
            size: None,
        }],
        registered: None,
        not_yet_added: 0,
    }
}

/// The Kobo `id` with its contents loaded, the books that only it has shown, and the
/// filter "Only books on" on.
fn loaded(id: &str) -> SyncState {
    let mut sync = SyncState::default();
    let _ = sync.apply_detected_devices(vec![kobo(id, 28_800_000_000)], true);
    let asked = sync
        .device_contents_request(Some(LibraryId("main".into())))
        .expect("the Kobo can answer");
    sync.apply_device_contents(&asked, contents());
    sync.show_device_extras = true;
    sync.only_on_device = true;
    sync
}

#[test]
fn the_same_device_keeps_its_contents_when_its_details_change() {
    let mut sync = loaded("a");
    let later = DeviceInfo {
        writing: true,
        ..kobo("a", 28_700_000_000)
    };
    assert!(sync.apply_detected_devices(vec![later], false).changed);
    assert_eq!(
        sync.device_contents,
        Some(contents()),
        "the books that only the Kobo has leave the Sync screen until the next load"
    );
    assert!(
        sync.show_device_extras,
        "the list of the books that only the Kobo has closes"
    );
    assert!(sync.only_on_device, "the filter \"Only books on\" goes off");
}

#[test]
fn another_device_at_the_same_mount_point_shows_none_of_the_contents_before() {
    let mut sync = loaded("a");
    assert!(
        sync.apply_detected_devices(vec![kobo("b", 28_800_000_000)], false)
            .changed
    );
    assert_eq!(sync.device_contents, None);
    assert!(!sync.show_device_extras);
    assert!(!sync.only_on_device);
}
