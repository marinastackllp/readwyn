use super::*;

#[test]
fn the_alert_of_a_failed_start_gives_the_reason() {
    let reason = "Another process holds the libraries of this Mac.";
    let (title, text) = alert_text(reason);
    assert_eq!(title, "Readwyn could not start");
    assert_eq!(
        text,
        "Another process holds the libraries of this Mac. Quit Readwyn and open it again."
    );
}
