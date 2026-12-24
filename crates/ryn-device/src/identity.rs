//! Only the first applied sync or send writes the file. A connection and a sync preview only read
//! it.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;

use crate::{DeviceError, read_error, write_error};

pub const DEVICE_ID_FILE: &str = ".readwyn/device-id";

pub const ID_FOLDER: &str = ".readwyn";

/// A UUID with its line end has 38 bytes. The app looks for an ID every 2 seconds, so a larger file
/// is never read whole.
const MAX_ID_FILE: u64 = 64;

fn is_uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    groups.iter().map(|g| g.len()).eq([8, 4, 4, 4, 12])
        && groups
            .iter()
            .all(|g| g.chars().all(|c| c.is_ascii_hexdigit()))
}

pub fn read_device_id(mount: &Path) -> Option<String> {
    read_device_id_checked(mount).ok().flatten()
}

pub fn read_device_id_checked(mount: &Path) -> Result<Option<String>, DeviceError> {
    if !is_real_folder(&mount.join(ID_FOLDER)) {
        return Ok(None);
    }
    let path = mount.join(DEVICE_ID_FILE);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.file_type().is_file() => {}
        Ok(_) => return Ok(None),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(read_error(&path)(e)),
    }
    let Some(bytes) =
        crate::files::read_device_file_checked(&path, MAX_ID_FILE).map_err(read_error(&path))?
    else {
        return Ok(None);
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(None);
    };
    let id = text.trim().to_ascii_lowercase();
    Ok(is_uuid(&id).then_some(id))
}

/// A newer version can have written the file, so Readwyn never writes over it.
pub fn holds_unread_id(mount: &Path) -> Result<bool, DeviceError> {
    let path = mount.join(DEVICE_ID_FILE);
    match fs::symlink_metadata(&path) {
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(read_error(&path)(e)),
    }
    Ok(read_device_id_checked(mount)?.is_none())
}

fn is_real_folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_dir())
}

pub fn write_device_id_at(mount: &Path, id: &str) -> Result<(), DeviceError> {
    if !is_uuid(id) {
        // Not UI text: an error of the identity file of the device, for developers.
        return Err(DeviceError::Invalid(format!("`{id}` is not a device ID")));
    }
    if holds_unread_id(mount)? {
        return Err(DeviceError::Invalid(
            // Not UI text: the same error; the core checks first and gives the message.
            "the device ID file holds no ID that this version reads".into(),
        ));
    }
    let _write = crate::facts::begin_write(mount);
    let target = mount.join(DEVICE_ID_FILE);
    let folder = mount.join(ID_FOLDER);
    match fs::create_dir(&folder) {
        Ok(()) => {}
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        Err(e) => return Err(write_error(&folder)(e)),
    }
    if !is_real_folder(&folder) {
        return Err(DeviceError::Invalid(format!(
            // Not UI text: the same error.
            "{} is not a folder on the device",
            folder.display()
        )));
    }
    let temp = crate::files::temp_file_of(&target);
    crate::files::write_through(&temp, &target, |file| {
        file.write_all(format!("{id}\n").as_bytes())
    })?;
    if read_device_id_checked(mount)?.as_deref() != Some(id) {
        return Err(DeviceError::Invalid(
            // Not UI text: the same error.
            "the device ID file does not read back".into(),
        ));
    }
    Ok(())
}
