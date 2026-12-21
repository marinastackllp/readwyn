use super::*;

/// The alert names the app and gives the reason in words for the user
/// (`StartFailed.dc.html`).
#[test]
fn the_alert_of_a_failed_start_gives_the_reason() {
    let reason = "Another process holds the libraries of this Mac.";
    let (title, text) = alert_text(reason);
    assert_eq!(title, "Readwyn could not start");
    assert!(text.starts_with(reason), "{text}");
    assert!(text.len() > reason.len(), "{text}");
}
