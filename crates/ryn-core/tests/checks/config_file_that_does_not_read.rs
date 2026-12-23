//! `config.json` holds the developer key that the user put there by hand. If the file does not
//! read, the app says so, and does not ask for a key.

use std::path::Path;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{ApiError, DeveloperKeyState};
use ryn_core::config::{Paths, unreadable_file_error};
use ryn_core::{Core, MemorySecrets, SecretStore};

/// The app with `config` as its `config.json`. No test of this file sends a request: the
/// core has the real HTTP client.
fn core_with(home: &Path, config: &[u8], secrets: MemorySecrets) -> Core {
    let file = Paths::for_home(home).config_file();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, config).unwrap();
    Core::production_with_secrets(home, Arc::new(secrets)).unwrap()
}

fn key_state(core: &Core) -> DeveloperKeyState {
    core.services().unwrap()[0].developer_key
}

const WITH_A_COMMA_AT_THE_END: &[u8] = br#"{"goodreads_key":"K","goodreads_secret":"S",}"#;

#[test]
fn a_connection_names_the_file_that_does_not_parse() {
    let home = tempfile::tempdir().unwrap();
    let core = core_with(
        home.path(),
        WITH_A_COMMA_AT_THE_END,
        MemorySecrets::default(),
    );
    let unreadable: ApiError = unreadable_file_error(&Paths::for_home(home.path()).config_file());
    assert_eq!(core.begin_connect("goodreads").unwrap_err(), unreadable);
    // The row of the service offers Connect, whose error names the file, and not "Add key…".
    assert_eq!(key_state(&core), DeveloperKeyState::Configured);
}

/// An account that is connected: the sync gives the same error.
#[test]
fn a_sync_names_the_file_that_does_not_parse() {
    let home = tempfile::tempdir().unwrap();
    let secrets = MemorySecrets::default();
    secrets
        .set("goodreads.credentials", r#"{"token":"t","secret":"s"}"#)
        .unwrap();
    let core = core_with(home.path(), WITH_A_COMMA_AT_THE_END, secrets);
    let library = core.create_library("Kids").unwrap().id;
    let error = core
        .preview_service_sync(&library, "goodreads")
        .unwrap_err();
    let file = Paths::for_home(home.path()).config_file();
    assert_eq!(error, unreadable_file_error(&file));
}

#[test]
fn a_saved_key_needs_no_config_file() {
    let home = tempfile::tempdir().unwrap();
    let secrets = MemorySecrets::default();
    secrets
        .set("goodreads.developer-key", r#"{"key":"K","secret":"S"}"#)
        .unwrap();
    let core = core_with(home.path(), WITH_A_COMMA_AT_THE_END, secrets);
    assert_eq!(key_state(&core), DeveloperKeyState::Saved);
}

/// A file that reads and holds no key of Goodreads: the app asks for the key.
#[test]
fn a_config_file_without_a_key_asks_for_the_key() {
    let home = tempfile::tempdir().unwrap();
    let core = core_with(home.path(), b"{}", MemorySecrets::default());
    assert_eq!(key_state(&core), DeveloperKeyState::Missing);
    assert_eq!(
        core.begin_connect("goodreads").unwrap_err().message,
        ryn_text::text!("core-service-needs-key", service = "Goodreads")
    );
}
