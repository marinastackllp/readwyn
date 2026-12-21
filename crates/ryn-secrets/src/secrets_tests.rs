#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use super::*;
#[cfg(target_os = "macos")]
use ryn_text::text;

#[cfg(unix)]
#[test]
fn a_secret_file_keeps_its_secrets_for_its_user_only() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("app/secrets.json");
    std::fs::create_dir(dir.path().join("app")).unwrap();
    let secrets = FileSecrets::new(file.clone());
    assert_eq!(secrets.get("token").unwrap(), None);
    secrets.set("token", "s3cret").unwrap();
    secrets.set("other", "two").unwrap();
    let mode = std::fs::metadata(&file).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    // Another store over the same file reads it: a restart keeps the secrets.
    let again = FileSecrets::new(file.clone());
    assert_eq!(again.get("token").unwrap().as_deref(), Some("s3cret"));
    again.delete("token").unwrap();
    assert_eq!(secrets.get("token").unwrap(), None);
    assert_eq!(secrets.get("other").unwrap().as_deref(), Some("two"));
    secrets.delete("missing").unwrap();
}

#[cfg(unix)]
#[test]
fn a_secret_file_of_another_mode_becomes_private() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("secrets.json");
    std::fs::write(&file, "{}").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    FileSecrets::new(file.clone())
        .set("token", "s3cret")
        .unwrap();
    let mode = std::fs::metadata(&file).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn the_file_of_a_secret_names_its_key_without_a_character_that_windows_refuses() {
    assert_eq!(secret_file_name("server-identity"), "server-identity.bin");
    assert_eq!(secret_file_name("server-key:ab12"), "server-key%3Aab12.bin");
    // Upper case is encoded: the names of Windows ignore the case.
    assert_ne!(secret_file_name("Token"), secret_file_name("token"));
    assert_eq!(secret_file_name("a/b\\c"), "a%2Fb%5Cc.bin");
}

#[cfg(windows)]
#[test]
fn a_secret_file_on_windows_holds_no_plain_secret_and_reads_back() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("app/secrets.json");
    std::fs::create_dir(dir.path().join("app")).unwrap();
    let secrets = FileSecrets::new(file.clone());
    secrets.set("token", "s3cret-value").unwrap();
    let bytes = std::fs::read(&file).unwrap();
    assert!(!bytes.windows(12).any(|w| w == b"s3cret-value"));
    let again = FileSecrets::new(file);
    assert_eq!(again.get("token").unwrap().as_deref(), Some("s3cret-value"));
}

#[cfg(windows)]
#[test]
fn the_dpapi_secrets_keep_each_secret_in_its_own_protected_file() {
    let dir = tempfile::tempdir().unwrap();
    let secrets = DpapiSecrets::new(dir.path().join("secrets"));
    assert_eq!(secrets.get("server-key:ab").unwrap(), None);
    // A pinned server key is larger than a credential of Windows can hold (2560 bytes).
    let big = "a".repeat(4000);
    secrets.set("server-key:ab", &big).unwrap();
    secrets.set("token", "two").unwrap();
    let file = dir.path().join("secrets").join("server-key%3Aab.bin");
    let bytes = std::fs::read(&file).unwrap();
    assert!(!bytes.windows(64).any(|w| w == "a".repeat(64).as_bytes()));
    let again = DpapiSecrets::new(dir.path().join("secrets"));
    assert_eq!(
        again.get("server-key:ab").unwrap().as_deref(),
        Some(big.as_str())
    );
    again.delete("server-key:ab").unwrap();
    assert_eq!(secrets.get("server-key:ab").unwrap(), None);
    assert_eq!(secrets.get("token").unwrap().as_deref(), Some("two"));
    secrets.delete("missing").unwrap();
}

/// A new home has no folder of the secrets: the first read finds no secret, and the
/// server key of the first start is stored. A missing app folder stays a fault.
#[cfg(windows)]
#[test]
fn the_dpapi_secrets_of_a_new_home_are_empty_and_a_gone_app_folder_fails() {
    let dir = tempfile::tempdir().unwrap();
    let secrets = DpapiSecrets::new(dir.path().join("secrets"));
    assert_eq!(secrets.get("server-key:ab"), Ok(None));
    assert_eq!(secrets.delete("server-key:ab"), Ok(()));
    let gone = DpapiSecrets::new(dir.path().join("app").join("secrets"));
    let message = ryn_api::fault::Fault::FolderGone.message();
    assert_eq!(gone.get("token"), Err(message));
    assert!(!dir.path().join("app").exists());
}

/// The file of the secrets never makes the app folder again: a folder that went away gives
/// the message of the fault, and nothing is made (`docs/storage.md`, "A folder that is
/// gone").
#[test]
fn a_secret_file_in_a_folder_that_is_gone_fails_and_makes_no_folder() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app");
    let secrets = FileSecrets::new(app.join("secrets.json"));
    let gone = ryn_api::fault::Fault::FolderGone.message();
    assert_eq!(secrets.set("token", "s3cret"), Err(gone.clone()));
    assert_eq!(secrets.get("token"), Err(gone.clone()));
    assert_eq!(secrets.delete("token"), Err(gone));
    assert!(!app.exists());
}

/// A write of the secrets leaves no other file in the folder: the temporary file is renamed
/// over the file, and its name holds the ID of the process for the sweep of the next start.
#[test]
fn a_secret_file_leaves_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("secrets.json");
    let secrets = FileSecrets::new(file.clone());
    secrets.set("token", "one").unwrap();
    secrets.set("token", "two").unwrap();
    let names: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("secrets.json")]);
}

/// A file of the secrets that does not read is not replaced: a change gives the message of
/// the fault, and the file stays as it was.
#[cfg(unix)]
#[test]
fn a_secret_file_that_does_not_read_is_not_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("secrets.json");
    std::fs::write(&file, r#"{"token": "one"}"#).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&file).is_ok() {
        // The superuser reads every file: the check needs a normal user.
        ryn_test_rules::skip("the test runs as the superuser, who reads every file");
        return;
    }
    let secrets = FileSecrets::new(file.clone());
    let error = secrets.set("other", "two").unwrap_err();
    assert_eq!(error, ryn_api::fault::Fault::NoAccess.message());
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), br#"{"token": "one"}"#);
}

/// A keychain that does not answer (a locked Keychain of macOS) gives the message of the UI,
/// never the text of the keyring crate or of the system (`docs/storage.md`, "Faults of the
/// computer"). Linux has its own test (`secrets_linux_tests.rs`).
#[cfg(target_os = "macos")]
#[test]
fn a_keychain_that_does_not_answer_gives_the_message_of_the_ui() {
    let raw = std::io::Error::other("Platform secure storage failure: errSecInteractionNotAllowed");
    let message = keychain_error(keyring::Error::PlatformFailure(Box::new(raw)));
    assert_eq!(message, text!("core-secret-store-failed"));
    assert!(!message.contains("errSec"), "{message}");
    let message = keychain_error(keyring::Error::NoStorageAccess(Box::new(
        std::io::Error::other("no secret service"),
    )));
    assert_eq!(message, text!("core-secret-store-failed"));
}
