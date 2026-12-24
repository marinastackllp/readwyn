//! Windows Credential Manager holds at most 2560 bytes for each credential, and a pinned server key
//! is larger.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::Mutex;

/// An error of `set` or `delete` means that the change may not be on the disk: each caller passes
/// it on.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>, String>;
    fn set(&self, key: &str, value: &str) -> Result<(), String>;
    /// Use this for a secret that the app makes itself: `None` of `get` is no proof that there is
    /// no secret (a locked collection on Linux), and `set` replaces it.
    fn set_if_none(&self, key: &str, value: &str) -> Result<String, String> {
        if let Some(kept) = self.get(key)? {
            return Ok(kept);
        }
        self.set(key, value)?;
        Ok(value.to_owned())
    }
    fn delete(&self, key: &str) -> Result<(), String>;
}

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

    fn save(&self, values: &BTreeMap<String, String>) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(values).map_err(|e| e.to_string())?;
        write_private(&self.file, &seal(&bytes)?)
    }
}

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

#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub(crate) fn not_decrypted(error: &dyn std::fmt::Display) -> String {
    log::warn!("CryptUnprotectData: {error}");
    ryn_text::text!("core-secret-not-decrypted").to_owned()
}

#[cfg_attr(not(any(windows, test)), allow(dead_code))]
pub(crate) fn not_encrypted(error: &dyn std::fmt::Display) -> String {
    log::warn!("CryptProtectData: {error}");
    ryn_text::text!("core-secret-store-failed").to_owned()
}

fn file_error(path: &std::path::Path, error: &std::io::Error) -> String {
    ryn_api::fault::io_error(path, error).message
}

fn write_private(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    write_private_with(path, bytes, ryn_api::fs_temp::sync_folder_checked)
}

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
    sync(parent).map_err(|e| file_error(parent, &e))
}

/// Upper-case letters are encoded too, because the names of Windows ignore the case.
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

#[cfg(windows)]
pub struct DpapiSecrets {
    folder: PathBuf,
    lock: Mutex<()>,
}

#[cfg(windows)]
impl DpapiSecrets {
    pub fn new(folder: PathBuf) -> DpapiSecrets {
        ryn_api::fs_temp::sweep(&folder);
        DpapiSecrets {
            folder,
            lock: Mutex::new(()),
        }
    }

    fn path(&self, key: &str) -> PathBuf {
        self.folder.join(secret_file_name(key))
    }

    /// The first [`SecretStore::set`] makes the folder of the secrets, so a new home has none. A
    /// missing app folder is a fault.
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
        ryn_host::config::make_folder(&self.folder).map_err(|e| e.message)?;
        write_private(&self.path(key), &crate::dpapi::protect(value.as_bytes())?)
    }

    fn delete(&self, key: &str) -> Result<(), String> {
        let _guard = self.lock.lock();
        let path = self.path(key);
        match ryn_api::fs_retry::remove_file(&path) {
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
