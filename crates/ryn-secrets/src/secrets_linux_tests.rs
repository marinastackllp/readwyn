use std::collections::HashMap;

use super::*;
use ryn_text::text;

/// An item is found by the service and the key of the store, and the keyring managers show
/// its label.
#[test]
fn an_item_has_the_service_and_the_key_as_its_attributes() {
    assert_eq!(
        attributes("readwyn", "goodreads-token"),
        HashMap::from([("service", "readwyn"), ("key", "goodreads-token")])
    );
    assert_eq!(
        item_label("readwyn", "goodreads-token"),
        "readwyn: goodreads-token"
    );
}

/// A Secret Service that does not answer (no service, a locked keyring, a dismissed prompt)
/// gives the message of the UI, never the text of D-Bus or of the library
/// (`docs/storage.md`, "Faults of the computer").
#[test]
fn a_secret_service_that_does_not_answer_gives_the_message_of_the_ui() {
    let raw = std::io::Error::other("org.freedesktop.DBus.Error.ServiceUnknown");
    let message = keychain_error(oo7::dbus::Error::IO(raw));
    assert_eq!(message, text!("core-secret-store-failed"));
    assert!(!message.contains("DBus"), "{message}");
    assert_eq!(
        keychain_error(oo7::dbus::Error::Dismissed),
        text!("core-secret-store-failed")
    );
}
