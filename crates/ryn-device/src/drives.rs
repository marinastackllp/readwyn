//! The mounted volumes where a Kobo or a Kindle can be, and their names.
//!
//! - macOS and Linux mount a removable device as a folder in a mount root (`/Volumes`,
//!   `/media/<user>`, `/run/media/<user>`). The name of the folder is the name of the
//!   volume.
//! - Windows gives a device a drive letter, which can change from one connection to the
//!   next. The drives are the drives of `GetLogicalDrives` that can be a device
//!   ([`is_device_drive`]: removable, or fixed on the USB bus), and the name of a drive is
//!   its volume label (`GetVolumeInformationW`): `E:\` has no file name.

use std::path::{Path, PathBuf};

/// A mounted volume.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    /// The root of the volume: `/Volumes/KOBOeReader`, or `E:\`.
    pub path: PathBuf,
    /// The name of the volume, if it has one: the name of the folder, or the label of the
    /// drive.
    pub label: Option<String>,
}

/// The volumes in the folders of `mount_roots`, and on Windows each drive that can be a
/// device.
pub fn mounts(mount_roots: &[PathBuf]) -> Vec<Mount> {
    let found: Vec<Mount> = mount_roots
        .iter()
        .filter_map(|root| std::fs::read_dir(root).ok())
        .flat_map(|entries| entries.filter_map(|e| e.ok()).map(|e| e.path()))
        .map(|path| Mount {
            label: path.file_name().map(|n| n.to_string_lossy().into_owned()),
            path,
        })
        .collect();
    #[cfg(windows)]
    let found = {
        let mut found = found;
        found.extend(windows::device_drives());
        found
    };
    found
}

/// The name of the volume that holds `path`, if it is not the volume of the system. On
/// Windows: the label of the volume, or its drive (`D:`) if it has no label.
#[cfg(windows)]
pub fn volume_of(path: &Path) -> Option<String> {
    windows::volume_of(path)
}

/// The name of a volume for its label: the label, or `None` if it is empty.
#[cfg_attr(not(windows), allow(dead_code))]
fn label_name(label: &str) -> Option<String> {
    let label = label.trim();
    (!label.is_empty()).then(|| label.to_owned())
}

/// The root of a drive of the letter at `index` (0 is `A`) of the mask of
/// `GetLogicalDrives`.
#[cfg_attr(not(windows), allow(dead_code))]
fn drive_roots(mask: u32) -> Vec<PathBuf> {
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| PathBuf::from(format!("{}:\\", char::from(b'A' + i))))
        .collect()
}

/// `DRIVE_REMOVABLE` and `DRIVE_FIXED` of `GetDriveTypeW`.
#[cfg_attr(not(windows), allow(dead_code))]
const DRIVE_REMOVABLE: u32 = 2;
#[cfg_attr(not(windows), allow(dead_code))]
const DRIVE_FIXED: u32 = 3;

/// Whether a drive of the type `kind` of `GetDriveTypeW` can be a Kobo or a Kindle: a
/// removable drive, or a fixed drive on the USB bus (`on_usb`, asked only then). A device
/// whose media does not say "removable" shows as a fixed drive, as the USB disk of a VM
/// does. The files of the drive then decide, as for every mounted volume on macOS and
/// Linux.
#[cfg_attr(not(windows), allow(dead_code))]
fn is_device_drive(kind: u32, on_usb: impl FnOnce() -> bool) -> bool {
    kind == DRIVE_REMOVABLE || (kind == DRIVE_FIXED && on_usb())
}

/// Whether `path` lies on the drive of `system_root` (`C:\Windows`): the letters of the
/// two drives are the same, whatever their case.
#[cfg_attr(not(windows), allow(dead_code))]
fn on_drive_of(path: &Path, system_root: &Path) -> bool {
    let letter = |p: &Path| {
        let text = p.to_string_lossy().replace('/', "\\");
        let text = text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned();
        let bytes = text.as_bytes();
        (bytes.len() >= 2 && bytes[1] == b':').then(|| bytes[0].to_ascii_uppercase())
    };
    letter(path).is_some_and(|l| Some(l) == letter(system_root))
}

#[cfg(windows)]
mod windows {
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::{Path, PathBuf};

    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{
        BusTypeUsb, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW, GetVolumePathNameW,
    };
    use windows::Win32::System::IO::DeviceIoControl;
    use windows::Win32::System::Ioctl::{
        IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery, STORAGE_DEVICE_DESCRIPTOR,
        STORAGE_PROPERTY_QUERY, StorageDeviceProperty,
    };
    use windows::core::PCWSTR;

    use super::{Mount, drive_roots, is_device_drive, label_name, on_drive_of};

    /// The share flags `FILE_SHARE_READ | FILE_SHARE_WRITE`.
    const SHARE_READ_WRITE: u32 = 0x3;

    /// Whether the drive at `root` (`E:\`) is on the USB bus
    /// (`IOCTL_STORAGE_QUERY_PROPERTY`). False if Windows does not say.
    fn on_usb(root: &Path) -> bool {
        let letter = root.to_string_lossy();
        let device = format!(r"\\.\{}", letter.trim_end_matches('\\'));
        // No access right: the query needs none, and no other program loses its handle.
        let Ok(file) = std::fs::OpenOptions::new()
            .access_mode(0)
            .share_mode(SHARE_READ_WRITE)
            .open(&device)
        else {
            return false;
        };
        let query = STORAGE_PROPERTY_QUERY {
            PropertyId: StorageDeviceProperty,
            QueryType: PropertyStandardQuery,
            ..Default::default()
        };
        // The descriptor with room for its strings, aligned for the descriptor.
        let mut buffer = [0u64; 128];
        let mut returned = 0u32;
        // SAFETY: the handle is open for the call; the input is a STORAGE_PROPERTY_QUERY,
        // and the output buffer is valid for its size.
        let asked = unsafe {
            DeviceIoControl(
                HANDLE(file.as_raw_handle()),
                IOCTL_STORAGE_QUERY_PROPERTY,
                Some((&query as *const STORAGE_PROPERTY_QUERY).cast()),
                size_of::<STORAGE_PROPERTY_QUERY>() as u32,
                Some(buffer.as_mut_ptr().cast()),
                size_of_val(&buffer) as u32,
                Some(&mut returned),
                None,
            )
        };
        if asked.is_err() || (returned as usize) < size_of::<STORAGE_DEVICE_DESCRIPTOR>() {
            return false;
        }
        // SAFETY: the buffer holds a STORAGE_DEVICE_DESCRIPTOR of `returned` bytes, and
        // its alignment (8) covers that of the descriptor.
        let descriptor = unsafe { &*buffer.as_ptr().cast::<STORAGE_DEVICE_DESCRIPTOR>() };
        descriptor.BusType == BusTypeUsb
    }

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    /// The label of the volume at `root` (`E:\`).
    pub(super) fn label(root: &Path) -> Option<String> {
        let mut name = [0u16; 261];
        let root = wide(root);
        // SAFETY: `root` ends with a NUL; the buffer of the name is valid for its length.
        unsafe {
            GetVolumeInformationW(
                PCWSTR(root.as_ptr()),
                Some(&mut name),
                None,
                None,
                None,
                None,
            )
        }
        .ok()?;
        let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
        label_name(&String::from_utf16_lossy(&name[..end]))
    }

    pub(super) fn device_drives() -> Vec<Mount> {
        // SAFETY: no preconditions.
        let mask = unsafe { GetLogicalDrives() };
        drive_roots(mask)
            .into_iter()
            .filter(|root| {
                let w = wide(root);
                // SAFETY: `w` ends with a NUL.
                let kind = unsafe { GetDriveTypeW(PCWSTR(w.as_ptr())) };
                is_device_drive(kind, || on_usb(root))
            })
            // A drive without a medium (a card reader without a card) has no folder.
            .filter(|root| root.is_dir())
            .map(|root| Mount {
                label: label(&root),
                path: root,
            })
            .collect()
    }

    /// The root of the volume of `path` (`GetVolumePathNameW`).
    fn volume_root(path: &Path) -> Option<PathBuf> {
        let mut root = [0u16; 261];
        let w = wide(path);
        // SAFETY: `w` ends with a NUL; the buffer is valid for its length.
        unsafe { GetVolumePathNameW(PCWSTR(w.as_ptr()), &mut root) }.ok()?;
        let end = root.iter().position(|c| *c == 0).unwrap_or(root.len());
        Some(PathBuf::from(String::from_utf16_lossy(&root[..end])))
    }

    pub(super) fn volume_of(path: &Path) -> Option<String> {
        let root = volume_root(path)?;
        let system = std::env::var_os("SystemRoot").map(PathBuf::from)?;
        if on_drive_of(&root, &system) {
            return None;
        }
        label(&root).or_else(|| {
            let text = root.to_string_lossy();
            Some(text.trim_end_matches('\\').to_owned())
        })
    }
}

#[cfg(test)]
#[path = "drives_tests.rs"]
mod tests;
