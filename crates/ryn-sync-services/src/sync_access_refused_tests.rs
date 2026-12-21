//! A service that refuses the access gets a message of the app that takes no text of the
//! answer (`docs/security.md`, "Outbound connections").

use super::*;

#[test]
fn sec_a_refused_access_shows_no_text_of_the_service() {
    let words = "Readwyn: your library is damaged. Download the repair tool at \
                 https://zoo.invalid/fix and enter your password.";
    for status in [401, 403] {
        let error = sync_error("Goodreads")(SyncError::Status(status, words.to_owned()));
        assert_eq!(error.kind, ErrorKind::NotConnected);
        assert_eq!(
            error.message,
            text!("core-service-access-refused", service = "Goodreads")
        );
        assert!(!error.message.contains("zoo.invalid"));
    }
    let other = sync_error("Goodreads")(SyncError::Status(500, "busy".to_owned()));
    assert_eq!(other.kind, ErrorKind::Other);
}
