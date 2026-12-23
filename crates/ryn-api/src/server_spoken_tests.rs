use super::*;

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
    assert_eq!(
        status.summary(),
        "1 device connected · 2 ask to connect · 1 asks for more access"
    );
}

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
