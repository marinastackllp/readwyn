//! Secret storage. The app stores reading-service tokens in the keychain of the system,
//! never in a library data folder: the macOS Keychain through the `keyring` crate, or the
//! Secret Service of a Linux desktop through the `oo7` crate (`secrets_linux.rs`). A Linux machine without a display has no Secret
//! Service: there, the headless server keeps its secrets in a file that only its user
//! can read (`FileSecrets`). Windows keeps each secret in its own file, protected with
//! DPAPI for the user (`DpapiSecrets`): Windows Credential Manager holds at most 2560
//! bytes for each credential, and a pinned server key is larger.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::Mutex;

/// A store of the secrets of the app, by key. An error of `set` or `delete` means that the
/// change may not be on the disk: each caller (the connection and the disconnection of a
/// reading service, the forget of a pinned server key) passes the error on.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, String>;
    fn set(&self, key: &str, value: &str) -> Result<(), String>;
    /// Stores `value` if `key` has no secret, and returns the secret that `key` has then: the
    /// one that was there, or `value`. A secret that the app makes itself goes through this,
    /// never through `get` and `set`: `None` of `get` is no proof that there is no secret
    /// (`secrets_linux.rs`, a locked collection), and `set` replaces the secret.
    fn set_if_none(&self, key: &str, value: &str) -> Result<String, String> {
        if let Some(kept) = self.get(key)? {
            return Ok(kept);
        }
        self.set(key, value)?;
        Ok(value.to_owned())
    }
    fn delete(&self, key: &str) -> Result<(), String>;
}

/// The secret store of the system for the app of `paths`: the keychain on macOS and
/// Linux, the DPAPI files of `Paths::secrets_folder` on Windows.
pub fn system_secrets(paths: &ryn_host::config::Paths) -> Arc<dyn SecretStore> {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        let _ = paths;
        Arc::new(KeychainSecrets::new(ryn_host::config::APP_NAME))
    }
    #[cfg(windows)]
    {
        Arc::new(DpapiSecrets::new(paths.secrets_folder()))
    }
}

#[cfg(target_os = "linux")]
#[path = "secrets_linux.rs"]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::KeychainSecrets;

/// The keychain of the system: the macOS Keychain. Linux has its own (`secrets_linux.rs`).
#[cfg(target_os = "macos")]
pub struct KeychainSecrets {
    service: String,
}

#[cfg(target_os = "macos")]
impl KeychainSecrets {
    pub fn new(service: &str) -> KeychainSecrets {
        KeychainSecrets {
            service: service.to_owned(),
        }
    }

    fn entry(&self, key: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new(&self.service, key).map_err(keychain_error)
    }
}

/// The message of the UI for an error of the keychain (a locked Keychain of macOS): the text
/// of the keyring crate and of the system never reaches the user.
#[cfg(target_os = "macos")]
fn keychain_error(_: keyring::Error) -> String {
    ryn_text::text!("core-secret-store-failed").to_owned()
}

#[cfg(target_os = "macos")]
impl SecretStore for KeychainSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        match self.entry(key)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(keychain_error(e)),
        }
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.entry(key)?.set_password(value).map_err(keychain_error)
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        match self.entry(key)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(keychain_error(e)),
        }
    }
}

/// The secrets in one JSON file, with the mode `0600`: only the user of the process can
/// read it. The headless server of a Linux machine without a display uses it.
pub struct FileSecrets {
    file: PathBuf,
    lock: Mutex<()>,
}

impl FileSecrets {
    pub fn new(file: PathBuf) -> FileSecrets {
        FileSecrets {
            file,
            lock: Mutex::new(()),
        }
    }

    /// The secrets of the file. A missing file in a folder that is there holds no secret. A
    /// file that does not read gives the message of its fault: a change must not replace
    /// secrets that it did not read.
    fn load(&self) -> Result<BTreeMap<String, String>, String> {
        match std::fs::read(&self.file) {
            Ok(bytes) => serde_json::from_slice(&unseal(bytes)?)
                // Not UI text: an error of the file of the secrets, for developers.
                .map_err(|e| format!("{} is damaged: {e}", self.file.display())),
            Err(e) => match ryn_host::config::unread_fault(&self.file, &e) {
                None => Ok(BTreeMap::new()),
                Some(_) => Err(file_error(&self.file, &e)),
            },
        }
    }

    /// Writes the secrets to a new file with the mode `0600`, then renames it over the
    /// old file, so that no other user can read the file at any time. On Windows, DPAPI
    /// protects the bytes of the file for the user in place of the mode.
    fn save(&self, values: &BTreeMap<String, String>) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(values).map_err(|e| e.to_string())?;
        write_private(&self.file, &seal(&bytes)?)
    }
}

/// The bytes of a secret file as they go to the disk: protected with DPAPI on Windows,
/// as they are on the other systems (the mode of the file protects them).
fn seal(bytes: &[u8]) -> Result<Vec<u8>, String> {
    #[cfg(windows)]
    {
        crate::dpapi::protect(bytes)
    }
    #[cfg(not(windows))]
    {
        Ok(bytes.to_vec())
    }
}

/// The bytes of a secret file that `seal` wrote.
fn unseal(bytes: Vec<u8>) -> Result<Vec<u8>, String> {
    #[cfg(windows)]
    {
        crate::dpapi::unprotect(&bytes)
    }
    #[cfg(not(windows))]
    {
        Ok(bytes)
    }
}

/// The message of an error of the file of the secrets at `path`: the message of a fault of
/// the computer, else the path and the error, for developers (`ryn_api::fault::io_error`).
fn file_error(path: &std::path::Path, error: &std::io::Error) -> String {
    ryn_api::fault::io_error(path, error).message
}

/// Writes `bytes` to a new file that only the user can read (the mode `0600` on Unix),
/// makes it durable, then renames it over `path` and syncs the folder.
///
/// The folder must exist: the write never makes the app folder again (a folder that went
/// away gives `fault-folder-gone`, `config::replace_file`). The temporary file holds the ID
/// of this process (`ryn_api::fs_temp::temporary_name`): it goes on an error, and the next
/// start removes it if this process stops before the rename (`ryn_api::fs_temp::sweep`).
///
/// If the sync of the folder fails (a disk error), the write fails with the message of the
/// fault, as `ryn_api::fs_temp::replace` does: the rename can be lost, so the change must
/// not say that it worked.
fn write_private(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    write_private_with(path, bytes, ryn_api::fs_temp::sync_folder_checked)
}

/// [`write_private`] with the sync of the folder `sync`: the tests give a sync that fails.
fn write_private_with(
    path: &std::path::Path,
    bytes: &[u8],
    sync: impl FnOnce(&std::path::Path) -> std::io::Result<()>,
) -> Result<(), String> {
    use std::io::Write;
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        // Not UI text: an error for developers: a secret file is a file in a folder.
        return Err(format!("{} is not a file in a folder", path.display()));
    };
    if !parent.is_dir() {
        return Err(ryn_api::fault::Fault::FolderGone.message());
    }
    let temp = parent.join(ryn_api::fs_temp::temporary_name(&name.to_string_lossy()));
    let written = (|| -> std::io::Result<()> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()
    })()
    .and_then(|()| ryn_api::fs_retry::rename(&temp, path));
    if let Err(e) = written {
        let _ = std::fs::remove_file(&temp);
        return Err(file_error(path, &e));
    }
    // The rename reaches the disk with the folder.
    sync(parent).map_err(|e| file_error(parent, &e))
}

/// The name of the file of one secret in the folder of `DpapiSecrets`: each byte of the
/// key other than `a`–`z`, `0`–`9`, `-`, `_`, and `.` becomes `%XX`. Upper-case letters
/// are encoded too, because the names of Windows ignore the case.
#[cfg(any(windows, test))]
fn secret_file_name(key: &str) -> String {
    let mut name = String::with_capacity(key.len() + 4);
    for b in key.bytes() {
        if b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_' | b'.') {
            name.push(char::from(b));
        } else {
            name.push_str(&format!("%{b:02X}"));
        }
    }
    name.push_str(".bin");
    name
}

/// The secrets of the Windows app: one file for each secret in a folder of the app,
/// protected with DPAPI for the user (`CryptProtectData`, scope of the user).
#[cfg(windows)]
pub struct DpapiSecrets {
    folder: PathBuf,
    lock: Mutex<()>,
}

#[cfg(windows)]
impl DpapiSecrets {
    pub fn new(folder: PathBuf) -> DpapiSecrets {
        // The temporary files of a write that stopped (a power loss, a kill) go.
        ryn_api::fs_temp::sweep(&folder);
        DpapiSecrets {
            folder,
            lock: Mutex::new(()),
        }
    }

    fn path(&self, key: &str) -> PathBuf {
        self.folder.join(secret_file_name(key))
    }

    /// True if `error` of a read in the folder of the secrets means no secret: the file is
    /// missing, or the folder of the secrets is missing in an app folder that is there. The
    /// first [`SecretStore::set`] makes that folder, so a new home has none. A missing app
    /// folder is a fault.
    fn holds_none(&self, path: &std::path::Path, error: &std::io::Error) -> bool {
        let unmade = error.kind() == std::io::ErrorKind::NotFound
            && !self.folder.exists()
            && self.folder.parent().is_some_and(std::path::Path::exists);
        unmade || ryn_host::config::unread_fault(path, error).is_none()
    }
}

#[cfg(windows)]
impl SecretStore for DpapiSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        let _guard = self.lock.lock();
        let path = self.path(key);
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) if self.holds_none(&path, &e) => return Ok(None),
            Err(e) => return Err(file_error(&path, &e)),
        };
        let plain = crate::dpapi::unprotect(&bytes)?;
        String::from_utf8(plain)
            .map(Some)
            // Not UI text: the same error.
            .map_err(|_| format!("{} is damaged", path.display()))
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        let _guard = self.lock.lock();
        // The folder of the secrets is made in the app folder; a missing app folder is not
        // made again.
        ryn_host::config::make_folder(&self.folder).map_err(|e| e.message)?;
        write_private(&self.path(key), &crate::dpapi::protect(value.as_bytes())?)
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        let _guard = self.lock.lock();
        let path = self.path(key);
        match ryn_api::fs_retry::remove_file(&path) {
            // The removal reaches the disk with the folder, or the change fails.
            Ok(()) => ryn_api::fs_temp::sync_folder_checked(&self.folder)
                .map_err(|e| file_error(&self.folder, &e)),
            Err(e) if self.holds_none(&path, &e) => Ok(()),
            Err(e) => Err(file_error(&path, &e)),
        }
    }
}

impl SecretStore for FileSecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        let _guard = self.lock.lock();
        Ok(self.load()?.get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        let _guard = self.lock.lock();
        let mut values = self.load()?;
        values.insert(key.to_owned(), value.to_owned());
        self.save(&values)
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        let _guard = self.lock.lock();
        let mut values = self.load()?;
        if values.remove(key).is_some() {
            self.save(&values)?;
        }
        Ok(())
    }
}

/// An in-memory store for tests.
#[derive(Default)]
pub struct MemorySecrets {
    values: Mutex<HashMap<String, String>>,
}

impl SecretStore for MemorySecrets {
    fn get(&self, key: &str) -> Result<Option<String>, String> {
        Ok(self.values.lock().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), String> {
        self.values.lock().insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        self.values.lock().remove(key);
        Ok(())
    }
}

#[cfg(test)]
#[path = "secrets_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "secrets_durable_tests.rs"]
mod durable_tests;
