//! The identity that Readwyn gives each device: a random UUID in the file
//! `.readwyn/device-id` on the device's main storage.
//!
//! The file holds one line of lowercase hexadecimal text in the hyphenated form, for
//! example `6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d`. Every e-reader keeps its ID this way.
//!
//! Reading the file writes nothing: connecting a device and building a sync preview read
//! it only, so a device without the file has no ID before its first sync or send. The
//! first applied sync or send writes the file once, at its start, before any other write,
//! with the guarded write of the book files: a temporary file (it goes if the write
//! fails), a rename, and a read-back check. The folder `.readwyn` holds no book file, so a
//! device adds nothing from it. A factory reset removes the file; the device then counts
//! as a new device and gets a new device key.

use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;

use crate::{DeviceError, io_error};

pub const DEVICE_ID_FILE: &str = ".readwyn/device-id";

/// The folder of Readwyn at the root of the main storage of a device: the identity, and
/// nothing of the device itself.
pub const ID_FOLDER: &str = ".readwyn";

/// The most bytes that the ID file can hold. A UUID with its line end has 38 bytes. The
/// app checks for an ID every 2 seconds while a device is connected, so a larger file is
/// no ID and is never read whole (`docs/security.md`).
const MAX_ID_FILE: u64 = 64;

fn is_uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    groups.iter().map(|g| g.len()).eq([8, 4, 4, 4, 12])
        && groups
            .iter()
            .all(|g| g.chars().all(|c| c.is_ascii_hexdigit()))
}

/// The ID that Readwyn wrote to the device mounted at `mount`, if it has one. A file
/// that does not hold a UUID counts as no ID. Every e-reader keeps its ID this way.
///
/// Only a regular file in a real folder `.readwyn` counts: a symbolic link, a FIFO, or a
/// device file is no ID, and the read never blocks. A file of more than 64 bytes is no
/// ID either (`docs/security.md`). A file that the disk cannot open or read counts as no
/// ID too: [`read_device_id_checked`] tells it apart.
pub fn read_device_id(mount: &Path) -> Option<String> {
    read_device_id_checked(mount).ok().flatten()
}

/// As [`read_device_id`], but an ID file that the disk cannot open or read is an error,
/// not "no ID": an e-reader that left, or a fault of its disk (`docs/storage.md`,
/// "Faults of the computer").
pub fn read_device_id_checked(mount: &Path) -> Result<Option<String>, DeviceError> {
    if !is_real_folder(&mount.join(ID_FOLDER)) {
        return Ok(None);
    }
    let path = mount.join(DEVICE_ID_FILE);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.file_type().is_file() => {}
        Ok(_) => return Ok(None),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io_error(&path)(e)),
    }
    // The read refuses a link that took the place of the file after the check, and does
    // not wait for the writer of a FIFO: a link, a FIFO, or a larger file is no ID
    // (`crate::files::read_device_file_checked`).
    let Some(bytes) =
        crate::files::read_device_file_checked(&path, MAX_ID_FILE).map_err(io_error(&path))?
    else {
        return Ok(None);
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(None);
    };
    let id = text.trim().to_ascii_lowercase();
    Ok(is_uuid(&id).then_some(id))
}

/// True if the device mounted at `mount` has an entry at `.readwyn/device-id` that gives no
/// ID ([`read_device_id_checked`]): a file that does not hold a UUID (a newer version wrote
/// it, or it is damaged), a link, or a larger file. Readwyn never writes over such an entry
/// ([`write_device_id_at`]). An entry that the disk cannot read is the error.
pub fn holds_unread_id(mount: &Path) -> Result<bool, DeviceError> {
    let path = mount.join(DEVICE_ID_FILE);
    match fs::symlink_metadata(&path) {
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(io_error(&path)(e)),
    }
    Ok(read_device_id_checked(mount)?.is_none())
}

fn is_real_folder(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_dir())
}

/// Writes `id` to `.readwyn/device-id` on the device mounted at `mount`. The text goes to
/// a temporary file first and is renamed into place, so a removed device never holds a
/// partial file. The file is read back and must give `id`.
///
/// The write never follows a symbolic link out of the device: a `.readwyn` that is not a
/// real folder fails the write, and the temporary file has a new name and is created new
/// without following a link (`docs/security.md`). If the write fails, the temporary file
/// goes, and the ID file stays as it was.
///
/// An entry at `.readwyn/device-id` that gives no ID ([`holds_unread_id`]) stays as it is:
/// the write fails, and the device keeps the file. The caller checks first and gives the
/// user the message.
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
        Err(e) => return Err(io_error(&folder)(e)),
    }
    if !is_real_folder(&folder) {
        return Err(DeviceError::Invalid(format!(
            // Not UI text: the same error.
            "{} is not a folder on the device",
            folder.display()
        )));
    }
    // The temporary name holds the ID of the process: a write that stops leaves a file that
    // the next start of the app removes (`files::sweep_device`). If the write fails, the
    // temporary file goes. The open never follows a link (`create_new`), and a rename
    // replaces a link at the target itself; it never writes through it.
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
