use std::collections::HashMap;
use std::future::Future;

use oo7::Secret;
use oo7::dbus::{Collection, Item, Service};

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

fn attributes<'a>(service: &'a str, key: &'a str) -> HashMap<&'a str, &'a str> {
    HashMap::from([("service", service), ("key", key)])
}

fn item_label(service: &str, key: &str) -> String {
    format!("{service}: {key}")
}

pub(super) fn keychain_error(_: oo7::dbus::Error) -> String {
    store_failed()
}

fn store_failed() -> String {
    ryn_text::text!("core-secret-store-failed").to_owned()
}

fn run<T>(call: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    oo7::zbus::block_on(call)
}

async fn connect() -> Result<Service<'static>, String> {
    Service::new().await.map_err(keychain_error)
}

/// Searches every collection: the user can have made another keyring the default since the store.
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

async fn unlocked_item(item: Item<'static>) -> Result<Item<'static>, String> {
    if item.is_locked().await.map_err(keychain_error)? {
        item.unlock(None).await.map_err(keychain_error)?;
    }
    Ok(item)
}

enum Place {
    Item(Item<'static>),
    New(Collection<'static>),
}

impl KeychainSecrets {
    async fn found(&self, key: &str) -> Result<Option<Item<'static>>, String> {
        match items(&self.service, key).await?.into_iter().next() {
            Some(item) => unlocked_item(item).await.map(Some),
            None => Ok(None),
        }
    }

    /// Some services (KeePassXC) hide the items of a locked collection from the search, so search
    /// again after the unlock.
    /// Unlock only the default collection: each unlock can ask for a password that no item needs.
    async fn place(&self, key: &str) -> Result<Place, String> {
        if let Some(item) = self.found(key).await? {
            return Ok(Place::Item(item));
        }
        let secrets = connect().await?;
        let collection = secrets.default_collection().await.map_err(keychain_error)?;
        if collection.is_locked().await.map_err(keychain_error)? {
            collection.unlock(None).await.map_err(keychain_error)?;
            if let Some(item) = self.found(key).await? {
                return Ok(Place::Item(item));
            }
        }
        Ok(Place::New(collection))
    }

    /// As [`KeychainSecrets::place`], but it makes no collection.
    async fn kept(&self, key: &str) -> Result<Option<Item<'static>>, String> {
        if let Some(item) = self.found(key).await? {
            return Ok(Some(item));
        }
        let secrets = connect().await?;
        let default = secrets.with_alias(Service::DEFAULT_COLLECTION).await;
        let Some(collection) = default.map_err(keychain_error)? else {
            return Ok(None);
        };
        if !collection.is_locked().await.map_err(keychain_error)? {
            return Ok(None);
        }
        collection.unlock(None).await.map_err(keychain_error)?;
        self.found(key).await
    }

    async fn create(
        &self,
        collection: &Collection<'static>,
        key: &str,
        value: &str,
    ) -> Result<(), String> {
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
    }
}

async fn text_of(item: &Item<'static>) -> Result<String, String> {
    let secret = item.secret().await.map_err(keychain_error)?;
    String::from_utf8(secret.as_bytes().to_vec()).map_err(|_| store_failed())
}

impl super::SecretStore for KeychainSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        run(async {
            match self.found(key).await? {
                Some(item) => text_of(&item).await.map(Some),
                None => Ok(None),
            }
        })
    }

    fn get_kept(&self, key: &str) -> Result<Option<String>, String> {
        run(async {
            match self.kept(key).await? {
                Some(item) => text_of(&item).await.map(Some),
                None => Ok(None),
            }
        })
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        run(async {
            match self.place(key).await? {
                Place::Item(item) => item
                    .set_secret(Secret::text(value))
                    .await
                    .map_err(keychain_error),
                Place::New(collection) => self.create(&collection, key, value).await,
            }
        })
    }

    fn set_if_none(&self, key: &str, value: &str) -> Result<String, String> {
        run(async {
            match self.place(key).await? {
                Place::Item(item) => text_of(&item).await,
                Place::New(collection) => {
                    self.create(&collection, key, value).await?;
                    Ok(value.to_owned())
                }
            }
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

#[cfg(test)]
#[path = "secrets_linux_locked_collection_tests.rs"]
mod locked_collection_tests;
