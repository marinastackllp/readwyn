use std::collections::HashMap;
use std::process::Command;
use std::sync::{Arc, Mutex};

use ryn_test_rules::dbus::Bus;
use zbus::fdo;
use zbus::object_server::ObjectServer;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use super::KeychainSecrets;
use crate::SecretStore;

const SERVICE: &str = "/org/freedesktop/secrets";
const COLLECTION: &str = "/org/freedesktop/secrets/collection/passwords";
const SESSION: &str = "/org/freedesktop/secrets/session/1";
const CHILD: &str = "RYN_SECRETS_LOCKED_COLLECTION_CHILD";

type WireSecret = (OwnedObjectPath, Vec<u8>, Vec<u8>, String);

#[derive(Default)]
struct State {
    locked: bool,
    items: Vec<(HashMap<String, String>, String)>,
}

type Shared = Arc<Mutex<State>>;

fn path(text: &str) -> OwnedObjectPath {
    OwnedObjectPath::try_from(text).unwrap()
}

fn none() -> OwnedObjectPath {
    path("/")
}

fn item_path(at: usize) -> OwnedObjectPath {
    path(&format!("{COLLECTION}/{at}"))
}

fn text_of(secret: WireSecret) -> String {
    String::from_utf8(secret.2).unwrap()
}

struct FakeService(Shared);

#[zbus::interface(name = "org.freedesktop.Secret.Service")]
impl FakeService {
    fn open_session(
        &self,
        algorithm: &str,
        _input: Value<'_>,
    ) -> fdo::Result<(OwnedValue, OwnedObjectPath)> {
        if algorithm != "plain" {
            return Err(fdo::Error::NotSupported(algorithm.to_owned()));
        }
        Ok((Value::from("").try_into().unwrap(), path(SESSION)))
    }

    fn read_alias(&self, name: &str) -> OwnedObjectPath {
        if name == "default" {
            path(COLLECTION)
        } else {
            none()
        }
    }

    fn unlock(&self, objects: Vec<OwnedObjectPath>) -> (Vec<OwnedObjectPath>, OwnedObjectPath) {
        self.0.lock().unwrap().locked = false;
        (objects, none())
    }

    #[zbus(property)]
    fn collections(&self) -> Vec<OwnedObjectPath> {
        vec![path(COLLECTION)]
    }
}

struct FakeCollection(Shared);

#[zbus::interface(name = "org.freedesktop.Secret.Collection")]
impl FakeCollection {
    fn search_items(&self, attributes: HashMap<String, String>) -> Vec<OwnedObjectPath> {
        let state = self.0.lock().unwrap();
        if state.locked {
            return Vec::new();
        }
        (0..state.items.len())
            .filter(|&at| state.items[at].0 == attributes)
            .map(item_path)
            .collect()
    }

    async fn create_item(
        &self,
        mut properties: HashMap<String, OwnedValue>,
        secret: WireSecret,
        replace: bool,
        #[zbus(object_server)] server: &ObjectServer,
    ) -> fdo::Result<(OwnedObjectPath, OwnedObjectPath)> {
        let attributes = properties
            .remove("org.freedesktop.Secret.Item.Attributes")
            .and_then(|value| HashMap::<String, String>::try_from(value).ok())
            .ok_or_else(|| fdo::Error::InvalidArgs("no attributes".to_owned()))?;
        let at = {
            let mut state = self.0.lock().unwrap();
            if state.locked {
                return Err(fdo::Error::AccessDenied("locked".to_owned()));
            }
            let same = state.items.iter().position(|item| item.0 == attributes);
            if let Some(at) = same.filter(|_| replace) {
                state.items[at].1 = text_of(secret);
                return Ok((item_path(at), none()));
            }
            state.items.push((attributes, text_of(secret)));
            state.items.len() - 1
        };
        server
            .at(item_path(at), FakeItem(self.0.clone(), at))
            .await?;
        Ok((item_path(at), none()))
    }

    #[zbus(property)]
    fn locked(&self) -> bool {
        self.0.lock().unwrap().locked
    }
}

struct FakeItem(Shared, usize);

#[zbus::interface(name = "org.freedesktop.Secret.Item")]
impl FakeItem {
    fn get_secret(&self, session: OwnedObjectPath) -> (WireSecret,) {
        let secret = self.0.lock().unwrap().items[self.1].1.clone();
        ((
            session,
            Vec::new(),
            secret.into_bytes(),
            "text/plain".to_owned(),
        ),)
    }

    fn set_secret(&self, secret: WireSecret) {
        self.0.lock().unwrap().items[self.1].1 = text_of(secret);
    }

    #[zbus(property)]
    fn locked(&self) -> bool {
        self.0.lock().unwrap().locked
    }
}

fn item(key: &str, secret: &str) -> (HashMap<String, String>, String) {
    let attributes = [("service", "readwyn-test"), ("key", key)];
    (
        attributes
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .into(),
        secret.to_owned(),
    )
}

fn items_after(
    name: &str,
    items: Vec<(HashMap<String, String>, String)>,
) -> Option<Vec<(HashMap<String, String>, String)>> {
    let folder = tempfile::tempdir().unwrap();
    let Some(bus) = Bus::start(folder.path()) else {
        ryn_test_rules::skip("dbus-daemon is missing: the test does not run");
        return None;
    };
    let state = Arc::new(Mutex::new(State {
        locked: true,
        items,
    }));
    let _service = zbus::block_on(async {
        zbus::connection::Builder::address(bus.address.as_str())?
            .serve_at(SERVICE, FakeService(state.clone()))?
            .serve_at(COLLECTION, FakeCollection(state.clone()))?
            .serve_at(item_path(0), FakeItem(state.clone(), 0))?
            .name("org.freedesktop.secrets")?
            .build()
            .await
    })
    .unwrap();
    let module = module_path!().split_once("::").unwrap().1;
    let child = Command::new(std::env::current_exe().unwrap())
        .arg(format!("{module}::{name}"))
        .args(["--exact", "--nocapture"])
        .env(CHILD, "1")
        .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
        .output()
        .unwrap();
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stderr)
    );
    let items = std::mem::take(&mut state.lock().unwrap().items);
    Some(items)
}

#[test]
fn a_secret_that_a_locked_collection_hides_stays() {
    if std::env::var_os(CHILD).is_some() {
        let secrets = KeychainSecrets::new("readwyn-test");
        assert_eq!(secrets.get("server-identity"), Ok(None));
        let kept = secrets.set_if_none("server-identity", "new");
        assert_eq!(kept.as_deref(), Ok("old"));
        let made = secrets.set_if_none("token", "made");
        assert_eq!(made.as_deref(), Ok("made"));
        return;
    }
    let after = items_after(
        "a_secret_that_a_locked_collection_hides_stays",
        vec![item("server-identity", "old")],
    );
    if let Some(items) = after {
        assert_eq!(
            items,
            [item("server-identity", "old"), item("token", "made")]
        );
    }
}

#[test]
fn a_kept_secret_that_a_locked_collection_hides_is_found() {
    if std::env::var_os(CHILD).is_some() {
        let secrets = KeychainSecrets::new("readwyn-test");
        assert_eq!(secrets.get("server-key:ab"), Ok(None));
        let kept = secrets.get_kept("server-key:ab");
        assert_eq!(kept, Ok(Some("key".to_owned())));
        assert_eq!(secrets.get_kept("server-key:cd"), Ok(None));
        return;
    }
    let items = vec![item("server-key:ab", "key")];
    let after = items_after(
        "a_kept_secret_that_a_locked_collection_hides_is_found",
        items.clone(),
    );
    assert!(after.is_none_or(|after| after == items));
}
