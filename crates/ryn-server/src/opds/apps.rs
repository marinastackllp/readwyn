//! The password has about 79 random bits, so a slow hash adds nothing, and a fast check keeps each
//! request fast.

use ryn_text::text;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use hmac::{Hmac, Mac};
use ryn_api::{ApiError, ApiResult, ReaderApp, Timestamp};
use ryn_protocol::keys;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

/// Without the characters that look alike (i, l, o, 0, 1): the user types the password on an
/// e-reader.
const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
const PASSWORD_CHARS: usize = 16;
const USER_MAX: usize = 24;
const SAVE_EVERY_MS: i64 = 60_000;
/// The check of an unknown user takes the same work, so the time of the answer does not tell which
/// reader apps exist.
const UNKNOWN_SALT: &str = "00000000000000000000000000000000";
const UNKNOWN_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct AppRecord {
    #[serde(flatten)]
    app: ReaderApp,
    salt: String,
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
    saved_at: Timestamp,
    closed: bool,
    unread: Option<ApiError>,
}

impl ReaderAppStore {
    pub fn load(path: &Path) -> ApiResult<ReaderAppStore> {
        let file = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| ryn_core::config::unreadable_file_error(path))?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => AppsFile::default(),
            Err(e) => return Err(ryn_api::fault::io_error(path, &e)),
        };
        Ok(ReaderAppStore::of(path, file, None))
    }

    /// If the file does not read, the list is empty and refuses each change: see
    /// [`ReaderAppStore::unread`].
    pub fn open(path: &Path) -> ReaderAppStore {
        ReaderAppStore::load(path)
            .unwrap_or_else(|error| ReaderAppStore::of(path, AppsFile::default(), Some(error)))
    }

    fn of(path: &Path, file: AppsFile, unread: Option<ApiError>) -> ReaderAppStore {
        ReaderAppStore {
            path: path.to_owned(),
            file,
            saved_at: Timestamp(i64::MIN),
            closed: false,
            unread,
        }
    }

    pub fn unread(&self) -> Option<&ApiError> {
        self.unread.as_ref()
    }

    pub fn read_again(&mut self) -> bool {
        if self.unread.is_some() && !self.closed {
            *self = ReaderAppStore::open(&self.path.clone());
        }
        self.unread.is_none()
    }

    pub fn reset(&mut self, at: Timestamp) -> ApiResult<()> {
        if self.closed {
            return Err(ryn_core::libraries_closed());
        }
        let done = ryn_core::config::reset_unparsed_file(
            &self.path,
            |bytes| serde_json::from_slice::<AppsFile>(bytes).is_ok(),
            b"{}",
            at,
        );
        self.read_again();
        done.map(|_| ())
    }

    pub fn close(&mut self) {
        self.closed = true;
    }

    fn writable(&self) -> ApiResult<()> {
        if self.closed {
            return Err(ryn_core::libraries_closed());
        }
        self.unread.clone().map_or(Ok(()), Err)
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
        let lists = ryn_core::kept_json::Lists { ids: &["id"] };
        let json = ryn_core::kept_json::bytes_over(&self.path, file, lists, &[])
            .map_err(|e| ApiError::other(format!("{}: {e}", self.path.display())))?;
        ryn_api::fs_temp::replace(&self.path, &json)
            .map_err(|e| ryn_api::fault::io_error(&self.path, &e))
    }

    pub fn list(&self) -> Vec<ReaderApp> {
        self.file.apps.iter().map(|r| r.app.clone()).collect()
    }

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

    pub fn remove(&mut self, id: &str) -> ApiResult<()> {
        self.change_file(|file| {
            let at = file.position(id)?;
            file.apps.remove(at);
            Ok(())
        })
    }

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

/// Each character is equally likely.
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
    static CHECKS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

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
