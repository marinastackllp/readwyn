//! What a screen reader hears of the server and of the levels (`docs/ui/accessibility.md`,
//! "The robots").

use super::*;

/// The spoken status line names the device that asks, in sentences, not a bare "1 asks to
/// connect".
#[test]
fn the_spoken_status_names_the_device_that_asks() {
    let mut status = ServerStatus {
        enabled: true,
        running: true,
        requests: 1,
        ..ServerStatus::default()
    };
    assert_eq!(
        status.summary_spoken(),
        "No devices connected. 1 device asks to connect."
    );
    status.requests = 2;
    status.access_requests = 1;
    status.connected_macs = 1;
    assert_eq!(
        status.summary_spoken(),
        "1 device connected. 2 devices ask to connect. 1 device asks for more access."
    );
    // The drawn line keeps its words.
    assert_eq!(
        status.summary(),
        "1 device connected · 2 ask to connect · 1 asks for more access"
    );
}

/// The access menu opens on Read. Each level says a sentence that stands alone, not one
/// that starts with "Also".
#[test]
fn each_level_says_a_sentence_that_stands_alone() {
    for level in Level::ALL {
        let spoken = level.summary_spoken();
        assert!(!spoken.starts_with("Also"), "{level:?}: {spoken}");
        assert!(spoken.ends_with('.'), "{level:?}: {spoken}");
    }
    assert!(Level::Reading.summary_spoken().contains("keep progress"));
    assert_eq!(Level::Guest.summary_spoken(), Level::Guest.summary());
}
