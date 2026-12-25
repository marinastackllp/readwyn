#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use super::*;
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

#[test]
fn a_fault_of_dpapi_gives_a_message_of_the_ui() {
    let raw = "Key not valid for use in specified state. (0x8009000B)";
    assert_eq!(not_decrypted(&raw), text!("core-secret-not-decrypted"));
    assert_eq!(not_encrypted(&raw), text!("core-secret-store-failed"));
}

#[test]
fn only_the_refusal_of_one_item_differs_from_a_locked_keychain() {
    let refused = read_message(Some(-25293), || true);
    assert!(refused_item(&refused), "{refused}");
    let every_item = read_message(Some(-25293), || false);
    assert_eq!(every_item, text!("core-secret-store-failed"));
    // The user cancelled the unlock, no dialog is possible, and no keychain.
    for code in [Some(-128), Some(-25308), Some(-25291), None] {
        let message = read_message(code, || panic!("no other code needs the check"));
        assert_eq!(message, text!("core-secret-store-failed"));
    }
}

#[cfg(windows)]
#[test]
fn a_secret_that_dpapi_cannot_decrypt_gives_a_message_of_the_ui_and_stays() {
    let dir = tempfile::tempdir().unwrap();
    let secrets = DpapiSecrets::new(dir.path().join("secrets"));
    secrets.set("goodreads.credentials", "token").unwrap();
    let file = dir.path().join("secrets/goodreads.credentials.bin");
    std::fs::write(&file, b"not from DPAPI").unwrap();
    assert_eq!(
        secrets.get("goodreads.credentials"),
        Err(text!("core-secret-not-decrypted").to_owned())
    );
    assert_eq!(std::fs::read(&file).unwrap(), b"not from DPAPI");
}

fn sealed_by(password: u8, bytes: &[u8]) -> Result<Vec<u8>, String> {
    Ok([&[password], bytes].concat())
}

fn opened_by(password: u8, bytes: &[u8]) -> Result<Vec<u8>, String> {
    match bytes.split_first() {
        Some((first, plain)) if *first == password => Ok(plain.to_vec()),
        _ => Err(not_decrypted(&"another password")),
    }
}

#[test]
fn a_new_secret_keeps_the_file_that_never_decrypts_beside_it() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("secrets");
    let names = || -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    };
    let before = DpapiSecrets::with_ciphers(
        folder.clone(),
        |bytes| sealed_by(1, bytes),
        |bytes| opened_by(1, bytes),
    );
    before.set("token", "one").unwrap();
    before.set("token", "old").unwrap();
    assert_eq!(names(), ["token.bin"], "a secret that reads is replaced");

    let after = DpapiSecrets::with_ciphers(
        folder.clone(),
        |bytes| sealed_by(2, bytes),
        |bytes| opened_by(2, bytes),
    );
    let error = after.get("token").unwrap_err();
    assert!(never_reads(&error), "{error}");
    assert!(after.set_if_none("token", "new").is_err());
    assert_eq!(names(), ["token.bin"]);

    after.set("token", "new").unwrap();
    assert_eq!(after.get("token").unwrap().as_deref(), Some("new"));
    let names = names();
    assert_eq!(names.len(), 2, "{names:?}");
    assert!(names[1].starts_with("token.bin.damaged-"), "{names:?}");
    let old = std::fs::read(folder.join(&names[1])).unwrap();
    assert_eq!(opened_by(1, &old).unwrap(), b"old");
}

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

#[cfg(unix)]
#[test]
fn a_secret_file_that_does_not_read_is_not_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("secrets.json");
    std::fs::write(&file, r#"{"token": "one"}"#).unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&file).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who reads every file");
        return;
    }
    let secrets = FileSecrets::new(file.clone());
    let error = secrets.set("other", "two").unwrap_err();
    assert_eq!(error, ryn_api::fault::Fault::NoAccess.message());
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), br#"{"token": "one"}"#);
}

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
