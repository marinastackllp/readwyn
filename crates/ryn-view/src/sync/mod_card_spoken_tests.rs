//! The line of the device card for a screen reader: the changes of each direction, not
//! their sum. The review opens on one direction, so a sum ("5 changes") does not match the
//! 4 changes from the Kindle that it shows.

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

#[test]
fn the_spoken_line_counts_each_direction() {
    assert_eq!(
        device_card_spoken(false, Some(counts(4, 1)), 0, "Kindle"),
        "Connected · 4 changes from the Kindle, 1 change to the Kindle"
    );
    assert_eq!(
        device_card_spoken(false, Some(counts(4, 0)), 0, "Kindle"),
        "Connected · 4 changes from the Kindle"
    );
    assert_eq!(
        device_card_spoken(false, Some(counts(0, 2)), 0, "Kobo"),
        "Connected · 2 changes to the Kobo"
    );
}

#[test]
fn the_spoken_line_without_changes_is_the_line_of_the_card() {
    assert_eq!(
        device_card_spoken(false, Some(counts(0, 0)), 0, "Kobo"),
        device_card_line(false, Some(counts(0, 0)), 0)
    );
    assert_eq!(
        device_card_spoken(false, None, 0, "Kobo"),
        device_card_line(false, None, 0)
    );
    assert_eq!(
        device_card_spoken(true, Some(counts(4, 1)), 0, "Kobo"),
        device_card_line(true, Some(counts(4, 1)), 0)
    );
}
