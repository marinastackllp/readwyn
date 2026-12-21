//! The secrets of a Linux desktop go to its Secret Service (`docs/platforms/linux.md`). The test
//! needs a D-Bus session with an unlocked Secret Service. A work container has no keyring,
//! so `tools/readwyn-windows linux test` leaves these tests out.
//!
//! To run them on the build server, build them in the work container
//! (`tools/readwyn-linux box cargo test --no-run -p ryn-secrets --test secret_service`; the
//! binary is `/work/readwyn/target/debug/deps/secret_service-<hash>`), copy the binary into
//! the desktop VM (`incus file pull`, then `incus file push --uid 1000`), and run it in the
//! desktop session with an unlocked keyring:
//! `tools/readwyn-linux box run --wait sh -c 'printf readwyn | gnome-keyring-daemon --replace --unlock --components=secrets --daemonize; sleep 3; BINARY --exact a_secret_round_trips_through_the_secret_service a_secret_of_another_collection_is_found_through_the_secret_service'`.
//! Run the third test alone and last (`--exact
//! a_locked_keyring_without_the_secret_asks_nothing_through_the_secret_service`): only the
//! password unlocks the default collection again. The login keyring of `ubuntu` in each
//! desktop VM has the password `readwyn`.

#![cfg(target_os = "linux")]

use std::collections::HashMap;

use oo7::dbus::Service;
use ryn_secrets::{KeychainSecrets, SecretStore};

/// A secret is one item of the default collection, with the attributes `service` and `key`
/// (the module doc of `crates/ryn-secrets/src/secrets_linux.rs`). A new secret of the same key
/// replaces it.
#[test]
fn a_secret_round_trips_through_the_secret_service() {
    let service = format!("readwyn-test-{}", std::process::id());
    let secrets = KeychainSecrets::new(&service);
    assert_eq!(secrets.get("token").unwrap(), None);
    secrets.set("token", "s3cret").unwrap();
    assert_eq!(secrets.get("token").unwrap().as_deref(), Some("s3cret"));
    // Another store of the same service reads the same item: the secret is not in memory.
    let again = KeychainSecrets::new(&service);
    assert_eq!(again.get("token").unwrap().as_deref(), Some("s3cret"));
    secrets.set("token", "new").unwrap();
    assert_eq!(again.get("token").unwrap().as_deref(), Some("new"));
    oo7::zbus::block_on(async {
        let secrets = Service::new().await.unwrap();
        let lookup = HashMap::from([("service", service.as_str()), ("key", "token")]);
        let collection = secrets.default_collection().await.unwrap();
        let items = collection.search_items(&lookup).await.unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label().await.unwrap(), format!("{service}: token"));
        let text = items[0].secret().await.unwrap();
        assert_eq!(text, oo7::Secret::text("new"));
        assert_eq!(text.content_type().as_str(), "text/plain");
    });
    secrets.delete("token").unwrap();
    assert_eq!(again.get("token").unwrap(), None);
    secrets.delete("token").unwrap();
}

/// A secret in a collection that is not the default (another keyring that was the default
/// before) is found, replaced in that collection, and deleted: the app never reads a
/// secret that the keyring holds as no secret (`docs/process.md`). The session collection
/// of the Secret Service is such a collection.
#[test]
fn a_secret_of_another_collection_is_found_through_the_secret_service() {
    let service = format!("readwyn-test-other-{}", std::process::id());
    let lookup = HashMap::from([("service", service.as_str()), ("key", "token")]);
    oo7::zbus::block_on(async {
        let secrets = Service::new().await.unwrap();
        let session = secrets.session_collection().await.unwrap();
        session
            .create_item("other", &lookup, oo7::Secret::text("kept"), true, None)
            .await
            .unwrap();
    });
    let store = KeychainSecrets::new(&service);
    assert_eq!(store.get("token").unwrap().as_deref(), Some("kept"));
    // A new secret replaces the secret of the item that is there: the default collection
    // gets no second item.
    store.set("token", "new").unwrap();
    assert_eq!(store.get("token").unwrap().as_deref(), Some("new"));
    oo7::zbus::block_on(async {
        let secrets = Service::new().await.unwrap();
        let default = secrets.default_collection().await.unwrap();
        assert!(default.search_items(&lookup).await.unwrap().is_empty());
        let session = secrets.session_collection().await.unwrap();
        assert_eq!(session.search_items(&lookup).await.unwrap().len(), 1);
    });
    store.delete("token").unwrap();
    assert_eq!(store.get("token").unwrap(), None);
}

/// A read and a delete of a secret that does not exist on a locked keyring give no secret
/// at once: the store asks for no password, and a prompt that the user would dismiss gives
/// no error. Run it alone and last: it locks the default collection, and only the password
/// unlocks it again.
#[test]
fn a_locked_keyring_without_the_secret_asks_nothing_through_the_secret_service() {
    let service = format!("readwyn-test-locked-{}", std::process::id());
    oo7::zbus::block_on(async {
        let secrets = Service::new().await.unwrap();
        let default = secrets.default_collection().await.unwrap();
        default.lock(None).await.unwrap();
        assert!(default.is_locked().await.unwrap());
    });
    let (sender, answers) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let store = KeychainSecrets::new(&service);
        let _ = sender.send((store.get("token"), store.delete("token")));
    });
    let (read, delete) = answers
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the store waits for a password prompt");
    assert_eq!(read, Ok(None));
    assert_eq!(delete, Ok(()));
}
