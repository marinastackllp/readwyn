//! The reader apps that may open the OPDS catalogue, in `reader-apps.json` in the app
//! folder.
//!
//! Each reader app has its own user name and password for HTTP Basic authentication.
//! The server makes the password and shows it once. The file keeps only a random salt
//! and the HMAC-SHA256 of the password with the salt as the key. The password has 16
//! random characters from an alphabet of 31 (about 79 bits), so a slow hash adds
//! nothing: nobody can guess it, and a fast check keeps each request fast. The server notes
//! the time of the last request of each reader app (`ReaderApp::last_connected`). If the
//! file is lost, every reader app must be added again with a new password.

use ryn_text::text;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use hmac::{Hmac, Mac};
use ryn_api::{ApiError, ApiResult, ReaderApp, Timestamp};
use ryn_protocol::keys;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

/// The characters of a password: lowercase letters and digits without the ones that
/// look alike (i, l, o, 0, 1), so the user can type it on an e-reader.
const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
/// The random characters of a password, in groups of 4 with a hyphen between them.
const PASSWORD_CHARS: usize = 16;
/// The longest user name that the server makes from the name of a reader app.
const USER_MAX: usize = 24;
/// The server saves the time of the last connection at most this often, in ms. A reader
/// app makes many requests in a row; each does not need a write of the file.
const SAVE_EVERY_MS: i64 = 60_000;
/// The salt and the hash of the check of a user name that no reader app has: the same
/// lengths as those of a reader app (16 random bytes, and HMAC-SHA256), so the check
/// takes the same work. A password matches the hash only if HMAC-SHA256 gives all zeros.
/// So the time of the answer does not tell which reader apps exist.
const UNKNOWN_SALT: &str = "00000000000000000000000000000000";
const UNKNOWN_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// A reader app as `reader-apps.json` stores it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct AppRecord {
    #[serde(flatten)]
    app: ReaderApp,
    /// The salt of the hash, in hexadecimal.
    salt: String,
    /// HMAC-SHA256 of the password with the salt as the key, in hexadecimal.
    hash: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct AppsFile {
    #[serde(default)]
    apps: Vec<AppRecord>,
}

impl AppsFile {
    fn position(&self, id: &str) -> ApiResult<usize> {
        self.apps
            .iter()
            .position(|r| r.app.id == id)
            .ok_or_else(|| ApiError::not_found(text!("server-reader-app-removed")))
    }
}

#[derive(Debug)]
pub struct ReaderAppStore {
    path: PathBuf,
    file: AppsFile,
    /// The last time that the file was saved because of a connection.
    saved_at: Timestamp,
    /// Set when this process gave up the libraries ([`ReaderAppStore::close`]).
    closed: bool,
}

impl ReaderAppStore {
    /// Reads `path`. A missing file is a server without reader apps.
    pub fn load(path: &Path) -> ApiResult<ReaderAppStore> {
        let file = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| ApiError::other(format!("{}: {e}", path.display())))?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => AppsFile::default(),
            Err(e) => return Err(ryn_api::fault::io_error(path, &e)),
        };
        Ok(ReaderAppStore {
            path: path.to_owned(),
            file,
            saved_at: Timestamp(i64::MIN),
            closed: false,
        })
    }

    /// This process gave up the libraries (`Server::release`): the store writes the file no
    /// more. The process that takes the libraries reads the file as it is now, and a
    /// later write would undo its changes.
    pub fn close(&mut self) {
        self.closed = true;
    }

    /// Fails with the network error of the switch once the store closed: a change of the
    /// owner then changes nothing, also not in memory.
    fn writable(&self) -> ApiResult<()> {
        if self.closed {
            return Err(ryn_core::libraries_closed());
        }
        Ok(())
    }

    fn change_file(
        &mut self,
        change: impl FnOnce(&mut AppsFile) -> ApiResult<()>,
    ) -> ApiResult<()> {
        self.writable()?;
        let mut file = self.file.clone();
        change(&mut file)?;
        self.write(&file)?;
        self.file = file;
        Ok(())
    }

    fn write(&self, file: &AppsFile) -> ApiResult<()> {
        self.writable()?;
        // The keys of a newer version stay, also in the entry of an app, which its ID names
        // (`ryn_core::kept_json`).
        let lists = ryn_core::kept_json::Lists { ids: &["id"] };
        let json = ryn_core::kept_json::bytes_over(&self.path, file, lists, &[])
            .map_err(|e| ApiError::other(format!("{}: {e}", self.path.display())))?;
        // One step, made durable: a reader sees the old file or the new one, and a temporary
        // file of a stopped process goes at the next start (`ryn_api::fs_temp`). The app
        // folder is not made again: if it is gone, the save fails with its fault.
        ryn_api::fs_temp::replace(&self.path, &json)
            .map_err(|e| ryn_api::fault::io_error(&self.path, &e))
    }

    /// The reader apps, in the order that they were added.
    pub fn list(&self) -> Vec<ReaderApp> {
        self.file.apps.iter().map(|r| r.app.clone()).collect()
    }

    /// Adds a reader app named `name`. Returns it and its password, which only this
    /// answer holds.
    pub fn add(
        &mut self,
        name: &str,
        currently_reading: bool,
        now: Timestamp,
    ) -> ApiResult<(ReaderApp, String)> {
        self.writable()?;
        let name = name.trim();
        if name.is_empty() {
            return Err(ApiError::invalid(text!("server-reader-app-needs-name")));
        }
        let password = new_password();
        let salt = keys::random_hex(16);
        let app = ReaderApp {
            id: keys::random_hex(8),
            name: name.to_owned(),
            user: self.free_user(name),
            added_at: now,
            last_connected: None,
            currently_reading,
        };
        let record = AppRecord {
            app: app.clone(),
            hash: hash(&salt, &password),
            salt,
        };
        self.change_file(|file| {
            file.apps.push(record);
            Ok(())
        })?;
        Ok((app, password))
    }

    fn free_user(&self, name: &str) -> String {
        let base = user_name(name);
        let taken = |user: &str| self.file.apps.iter().any(|r| r.app.user == user);
        if !taken(&base) {
            return base;
        }
        (2..)
            .map(|n| format!("{base}-{n}"))
            .find(|user| !taken(user))
            .expect("the numbers are without end and the apps are few, so one number is free")
    }

    pub fn set_currently_reading(&mut self, id: &str, on: bool) -> ApiResult<()> {
        self.change_file(|file| {
            let at = file.position(id)?;
            file.apps[at].app.currently_reading = on;
            Ok(())
        })
    }

    /// Removes reader app `id`. Its user name and password stop working at once.
    pub fn remove(&mut self, id: &str) -> ApiResult<()> {
        self.change_file(|file| {
            let at = file.position(id)?;
            file.apps.remove(at);
            Ok(())
        })
    }

    /// The reader app with `user` and `password`, if they match one. It notes the time
    /// of the connection.
    ///
    /// A user name that no reader app has runs the same check of the password, with a
    /// salt and a hash that no password matches: the time of a sign-in does not tell
    /// which user names exist.
    pub fn sign_in(&mut self, user: &str, password: &str, now: Timestamp) -> Option<ReaderApp> {
        let Some(record) = self.file.apps.iter_mut().find(|r| r.app.user == user) else {
            let _ = matches(UNKNOWN_SALT, UNKNOWN_HASH, password);
            return None;
        };
        if !matches(&record.salt, &record.hash, password) {
            return None;
        }
        record.app.last_connected = Some(now);
        let app = record.app.clone();
        if now.0.saturating_sub(self.saved_at.0) >= SAVE_EVERY_MS {
            self.saved_at = now;
            let _ = self.write(&self.file);
        }
        Some(app)
    }
}

/// A new random password: 16 characters of [`ALPHABET`] in four groups,
/// `k7mq-2xfp-9rtw-hb3n`. Each character is equally likely.
fn new_password() -> String {
    let mut out = String::new();
    let limit = 256 - 256 % ALPHABET.len();
    while out.len() < PASSWORD_CHARS + PASSWORD_CHARS / 4 - 1 {
        for byte in keys::random_bytes::<32>() {
            if (byte as usize) >= limit {
                continue;
            }
            if out.len() % 5 == 4 {
                out.push('-');
            }
            out.push(ALPHABET[byte as usize % ALPHABET.len()] as char);
            if out.len() == PASSWORD_CHARS + PASSWORD_CHARS / 4 - 1 {
                break;
            }
        }
    }
    out
}

/// The user name of a reader app named `name`: its ASCII letters and digits in lower
/// case, the words joined by hyphens, at most 24 characters. "Kindle Scribe KOReader"
/// gives `kindle-scribe-koreader`. A name without such characters gives `reader`.
pub fn user_name(name: &str) -> String {
    let mut out = String::new();
    for word in name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        let word = word.to_ascii_lowercase();
        let extra = usize::from(!out.is_empty());
        if out.len() + extra + word.len() > USER_MAX {
            if out.is_empty() {
                out.push_str(&word[..USER_MAX]);
            }
            break;
        }
        if !out.is_empty() {
            out.push('-');
        }
        out.push_str(&word);
    }
    if out.is_empty() {
        "reader".to_owned()
    } else {
        out
    }
}

fn hash(salt: &str, password: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(salt.as_bytes()).expect("HMAC takes any key");
    mac.update(password.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

#[cfg(test)]
thread_local! {
    /// The checks of a password that this thread ran: a test counts the work of a
    /// sign-in.
    static CHECKS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// True if `password` has `hash` with `salt`. The comparison takes the same time for
/// every wrong password.
fn matches(salt: &str, hash: &str, password: &str) -> bool {
    #[cfg(test)]
    CHECKS.with(|checks| checks.set(checks.get() + 1));
    let Ok(expected) = hex::decode(hash) else {
        return false;
    };
    let mut mac = Hmac::<Sha256>::new_from_slice(salt.as_bytes()).expect("HMAC takes any key");
    mac.update(password.as_bytes());
    mac.verify_slice(&expected).is_ok()
}

#[cfg(test)]
#[path = "apps_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "apps_sign_in_time_tests.rs"]
mod apps_sign_in_time_tests;
