//! The secrets of a Linux desktop in its Secret Service (gnome-keyring, KWallet), over D-Bus
//! in Rust: the crate `oo7` on the `zbus` 5 that GPUI uses, so a build compiles one `zbus`.
//!
//! Each secret is one item, found in any collection by its attributes `service` and `key`. A
//! new item goes into the default collection.
//!
//! - The attributes of the item are `service` (`readwyn`) and `key` (the name of the item,
//!   for example `goodreads.credentials`). Its label is `readwyn: <name>`, and its content
//!   type is `text/plain`.
//! - A read, a store, and a delete search every collection for the two attributes, also a
//!   locked collection: the search asks for no password. So a secret stays readable after the
//!   user makes another keyring the default. A key without an item is no secret, and the call
//!   asks for no password.
//! - If the search finds an item, a store replaces its secret in its own collection. Else the
//!   store makes the item in the default collection. If the Secret Service has no default
//!   collection, the store makes it.
//! - If the item that the search found is locked, the call unlocks it first. If the store
//!   makes an item and the default collection is locked, the store unlocks the collection
//!   first. The Secret Service can then ask the user for the password of the keyring.

use std::collections::HashMap;
use std::future::Future;

use oo7::Secret;
use oo7::dbus::{Collection, Item, Service};

/// The keychain of a Linux desktop: the Secret Service of its D-Bus session.
pub struct KeychainSecrets {
    service: String,
}

impl KeychainSecrets {
    pub fn new(service: &str) -> KeychainSecrets {
        KeychainSecrets {
            service: service.to_owned(),
        }
    }
}

/// The attributes of the item of `key`, which find it.
fn attributes<'a>(service: &'a str, key: &'a str) -> HashMap<&'a str, &'a str> {
    HashMap::from([("service", service), ("key", key)])
}

/// The label of the item of `key`, which the keyring managers show. No lookup uses it.
fn item_label(service: &str, key: &str) -> String {
    format!("{service}: {key}")
}

/// The message of the UI for an error of the Secret Service (no Secret Service, a locked
/// keyring, a dismissed prompt): the text of D-Bus and of the library never reaches the
/// user (`docs/storage.md`, "Faults of the computer").
pub(super) fn keychain_error(_: oo7::dbus::Error) -> String {
    store_failed()
}

fn store_failed() -> String {
    ryn_text::text!("core-secret-store-failed").to_owned()
}

/// Runs a call of the Secret Service to its end on this thread. The executor is the one of
/// `zbus` with `async-io`: the store adds no runtime.
fn run<T>(call: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    oo7::zbus::block_on(call)
}

/// A session with the Secret Service: encrypted, else plain if the service refuses it.
async fn connect() -> Result<Service<'static>, String> {
    Service::new().await.map_err(keychain_error)
}

/// `collection`, unlocked. The unlock can ask the user for the password of the keyring.
async fn unlocked(collection: Collection<'static>) -> Result<Collection<'static>, String> {
    if collection.is_locked().await.map_err(keychain_error)? {
        collection.unlock(None).await.map_err(keychain_error)?;
    }
    Ok(collection)
}

/// The items of `key` in every collection, also in a locked one: the search needs no
/// unlock, so a key without an item asks for no password. A collection that is not the
/// default holds the item if the user made another keyring the default since the store.
async fn items(service: &str, key: &str) -> Result<Vec<Item<'static>>, String> {
    let secrets = connect().await?;
    let attributes = attributes(service, key);
    let mut items = Vec::new();
    for collection in secrets.collections().await.map_err(keychain_error)? {
        let found = collection
            .search_items(&attributes)
            .await
            .map_err(keychain_error)?;
        items.extend(found);
    }
    Ok(items)
}

/// `item`, unlocked. The unlock can ask the user for the password of the keyring.
async fn unlocked_item(item: Item<'static>) -> Result<Item<'static>, String> {
    if item.is_locked().await.map_err(keychain_error)? {
        item.unlock(None).await.map_err(keychain_error)?;
    }
    Ok(item)
}

impl super::SecretStore for KeychainSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        run(async {
            let Some(item) = items(&self.service, key).await?.into_iter().next() else {
                return Ok(None);
            };
            let secret = unlocked_item(item)
                .await?
                .secret()
                .await
                .map_err(keychain_error)?;
            // The store writes text: other bytes are not a secret of Readwyn.
            String::from_utf8(secret.as_bytes().to_vec())
                .map(Some)
                .map_err(|_| store_failed())
        })
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        run(async {
            // An item that is there gets the new secret, in its own collection.
            if let Some(item) = items(&self.service, key).await?.into_iter().next() {
                return unlocked_item(item)
                    .await?
                    .set_secret(Secret::text(value))
                    .await
                    .map_err(keychain_error);
            }
            let secrets = connect().await?;
            let collection = secrets.default_collection().await.map_err(keychain_error)?;
            let collection = unlocked(collection).await?;
            collection
                .create_item(
                    &item_label(&self.service, key),
                    &attributes(&self.service, key),
                    Secret::text(value),
                    true,
                    None,
                )
                .await
                .map(|_| ())
                .map_err(keychain_error)
        })
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        run(async {
            for item in items(&self.service, key).await? {
                unlocked_item(item)
                    .await?
                    .delete(None)
                    .await
                    .map_err(keychain_error)?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
#[path = "secrets_linux_tests.rs"]
mod tests;
