//! The visible texts of the Sync boards and the line of "Sync" in the menu of the device
//! card (`docs/ui/accessibility.md`, "The decisions of the owner").

use super::*;

fn counts(from: u32, to: u32) -> SyncCounts {
    SyncCounts {
        from_device: ChangeCount {
            changes: from,
            books: from,
        },
        to_device: ChangeCount {
            changes: to,
            books: to,
        },
    }
}

/// `SyncNoDevice.dc.html` and `SettingsDevices.dc.html`: the count of a known device is of
/// the books synced, not of the books on the device.
#[test]
fn a_known_device_counts_its_books_as_synced() {
    assert_eq!(books_synced(1), "1 book synced");
    assert_eq!(books_synced(31), "31 books synced");
}

/// `LibraryDeviceMenu.dc.html`: "Sync" says the changes of both directions. The dot stays
/// on the line of the word before it (`ryn_api::text_units::dots_after_words`): in German
/// on Windows the second line started with "· 13 Änderungen".
#[test]
fn the_sync_item_of_the_device_menu_says_the_changes() {
    assert_eq!(
        device_menu_sync_line(Some(counts(9, 4))),
        "Choose what to sync\u{a0}\u{2060}· 13 changes"
    );
    assert_eq!(
        device_menu_sync_line(Some(counts(0, 0))),
        "Choose what to sync\u{a0}\u{2060}· up to date"
    );
    assert_eq!(device_menu_sync_line(None), "Choose what to sync");
}

/// `Sync.dc.html` and `SyncNoDevice.dc.html`: the texts say what a sync does.
#[test]
fn the_sync_texts_say_what_a_sync_does() {
    assert_eq!(
        ryn_text::text!("sync-device-only-note", count = 1),
        "A sync skips it. Import it to read it here and to sync it."
    );
    assert_eq!(
        ryn_text::text!("sync-device-only-note", count = 2),
        "A sync skips them. Import them to read them here and to sync them."
    );
    assert!(
        ryn_text::text!("sync-screen-connect-kobo-kindle-sync-reads")
            .ends_with("A sync only reads the device until you review it.")
    );
}
