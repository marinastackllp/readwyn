//! A Secret Service whose locked collection does not show its items to a search (KeePassXC
//! with a locked database). The test runs its own Secret Service on its own D-Bus daemon,
//! and the store in a child process that has this daemon as its session bus.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use zbus::fdo;
use zbus::object_server::ObjectServer;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

use super::KeychainSecrets;
use crate::SecretStore;

const SERVICE: &str = "/org/freedesktop/secrets";
const COLLECTION: &str = "/org/freedesktop/secrets/collection/passwords";
const SESSION: &str = "/org/freedesktop/secrets/session/1";
/// The child process has this variable.
const CHILD: &str = "RYN_SECRETS_LOCKED_COLLECTION_CHILD";

/// The secret of an item on D-Bus: the session, the parameters, the value, and its type.
type WireSecret = (OwnedObjectPath, Vec<u8>, Vec<u8>, String);

/// One collection, the default one.
#[derive(Default)]
struct State {
    locked: bool,
    /// The attributes and the secret of each item. Its place gives the path of the item.
    items: Vec<(HashMap<String, String>, String)>,
}

type Shared = Arc<Mutex<State>>;

fn path(text: &str) -> OwnedObjectPath {
    OwnedObjectPath::try_from(text).unwrap()
}

/// The path that means "no prompt" and "no object".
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
    /// Only plain secrets: the client asks for encryption first, then for a plain session.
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

/// A D-Bus daemon of the test, which ends with it.
struct Bus {
    daemon: Child,
    address: String,
}

impl Bus {
    /// Starts the daemon in `folder`. `None` if this computer has no `dbus-daemon`.
    fn start(folder: &Path) -> Option<Bus> {
        let config = folder.join("bus.conf");
        let socket = folder.join("bus");
        std::fs::write(
            &config,
            format!(
                "<busconfig><type>session</type><listen>unix:path={}</listen>\
                 <auth>EXTERNAL</auth><policy context=\"default\">\
                 <allow send_destination=\"*\" eavesdrop=\"true\"/><allow eavesdrop=\"true\"/>\
                 <allow own=\"*\"/></policy></busconfig>",
                socket.display()
            ),
        )
        .unwrap();
        let mut daemon = match Command::new("dbus-daemon")
            .arg(format!("--config-file={}", config.display()))
            .args(["--nofork", "--print-address=1"])
            .stdout(Stdio::piped())
            .spawn()
        {
            Ok(daemon) => daemon,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
            Err(e) => panic!("dbus-daemon does not start: {e}"),
        };
        // The daemon prints its address once it listens.
        let mut address = String::new();
        BufReader::new(daemon.stdout.take().unwrap())
            .read_line(&mut address)
            .unwrap();
        Some(Bus {
            daemon,
            address: address.trim().to_owned(),
        })
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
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

/// While the collection is locked, the search finds no item of the key, but the collection
/// has one. A store of a secret that the app makes itself unlocks the collection and keeps
/// the secret of the item.
#[test]
fn a_secret_that_a_locked_collection_hides_stays() {
    if std::env::var_os(CHILD).is_some() {
        let secrets = KeychainSecrets::new("readwyn-test");
        assert_eq!(secrets.get("server-identity"), Ok(None));
        let kept = secrets.set_if_none("server-identity", "new");
        assert_eq!(kept.as_deref(), Ok("old"));
        // A key without an item gets its secret.
        let made = secrets.set_if_none("token", "made");
        assert_eq!(made.as_deref(), Ok("made"));
        return;
    }
    let folder = tempfile::tempdir().unwrap();
    let Some(bus) = Bus::start(folder.path()) else {
        ryn_test_rules::skip("dbus-daemon is missing: the test does not run");
        return;
    };
    let state = Arc::new(Mutex::new(State {
        locked: true,
        items: vec![item("server-identity", "old")],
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
        .arg(format!(
            "{module}::a_secret_that_a_locked_collection_hides_stays"
        ))
        .args(["--exact", "--nocapture"])
        .env(CHILD, "1")
        .env("DBUS_SESSION_BUS_ADDRESS", &bus.address)
        .output()
        .unwrap();
    let items = std::mem::take(&mut state.lock().unwrap().items);
    assert_eq!(
        items,
        [item("server-identity", "old"), item("token", "made")],
        "{}",
        String::from_utf8_lossy(&child.stderr)
    );
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stderr)
    );
}
