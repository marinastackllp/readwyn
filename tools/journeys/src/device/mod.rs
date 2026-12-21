//! The e-reader of a journey: piece A, the e-reader staging (`docs/journeys.md`, "The
//! pieces of the next work"). The runner calls the
//! functions below and nothing else of the e-reader.
//!
//! - The host role stages a new copy of the image of `Section::image` before each run of
//!   the journey ([`stage`]): on Linux a clone of its Incus volume as a USB disk of the
//!   desktop VM, on macOS an APFS clone (`cp -c`) of its file in the VM. A journey never
//!   changes the image itself.
//! - The guest role connects and ejects the e-reader (the verbs `connect` and `eject`) and
//!   reads it after the eject (the check `device_sql`) through [`Device`].
//! - The fault E (the e-reader goes away) pulls the e-reader out with [`pull_out`], and
//!   [`plug_back`] connects it again.
//!
//! An e-reader over MTP (`tools/mtp-gadget`) is not an image: each image is a USB drive, and
//! a classic Kindle never connects over MTP. The gadget also needs `tools/mtp-gadget/vm
//! prepare` after each new lease of the desktop VM, GNOME holds the device until the guest
//! frees gvfs, and macOS has no gadget. A journey over MTP needs a new field of `device`
//! (for example `{"mtp": BAND}`): a format change for a later piece.

#[cfg_attr(
    not(target_os = "macos"),
    allow(dead_code, reason = "only the sandboxed app of macOS asks for access")
)]
mod access;
mod host;
mod sql;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod system;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[path = "other.rs"]
mod system;

use serde::Deserialize;

use crate::desktop::Desktop;
use crate::journey::Result;

pub use host::{STAGE_LIMIT, stage, unstage};

/// The `device` section of a journey file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    /// The image of the e-reader: a name of [`IMAGES`], for example `kobo-libra-colour`.
    pub image: String,
}

/// The kind of an e-reader: what the check `device_sql` opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `.kobo/KoboReader.sqlite` is the database of the check.
    Kobo,
    /// A Kindle has no database: the check has the files, and `system/vocabulary/vocab.db`
    /// as the schema `vocab` if the Kindle has it.
    Kindle,
}

/// An image of a real e-reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Image {
    /// The name in a journey file.
    pub name: &'static str,
    pub kind: Kind,
    /// The block volume of the image on the build server, in the pool `default`.
    pub volume: &'static str,
}

/// The images of the e-readers. Each is a copy of a real e-reader, and is not in the
/// repository. On the build server each is a block volume; on macOS each is the file
/// `~/journeys-images/<name>.img` of the VM. If an image is missing, [`stage`] gives
/// `NOT RUN` and names this constant.
///
/// To put the images into a new macOS VM, do these steps for each image:
///
/// 1. Plug a read-only clone of its volume into the Linux desktop VM.
/// 2. In the desktop VM, send the disk through `gzip` into `dd conv=sparse` of the file
///    `~/journeys-images/<name>.img` in the macOS VM (`orchard ssh`).
/// 3. Compare the SHA-256 of the disk in the desktop VM with the `shasum -a 256` of the
///    file in the macOS VM. They must be equal.
/// 4. Remove the clone.
pub const IMAGES: [Image; 2] = [
    // The owner's Kobo Libra Colour (product ID 390, firmware 4.45.23792): a FAT32 file
    // system from sector 0, with no partition table.
    Image {
        name: "kobo-libra-colour",
        kind: Kind::Kobo,
        volume: "readwyn-kobo",
    },
    // The owner's classic Kindle (MOBI 7 books with `.mbp` files): an MBR with one FAT32
    // volume named `Kindle`.
    Image {
        name: "kindle-classic",
        kind: Kind::Kindle,
        volume: "readwyn-kindle",
    },
];

/// The image of a name.
pub fn image(name: &str) -> Result<Image> {
    IMAGES
        .iter()
        .find(|i| i.name == name)
        .copied()
        .ok_or_else(|| {
            let names: Vec<&str> = IMAGES.iter().map(|i| i.name).collect();
            format!("no e-reader image {name:?}: {}", names.join(", "))
        })
}

/// Checks the section when the journey file is read.
pub fn validate(section: &Section) -> Result<()> {
    image(&section.image).map(|_| ())
}

/// Whether the check `device_sql` is built: a journey file with it does not validate
/// before.
pub fn sql_check_built() -> Result<()> {
    Ok(())
}

/// Why a verb or a check of the e-reader did not hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrong {
    /// The app is wrong: for example it holds the e-reader busy at the eject, or the
    /// database of the e-reader has other rows.
    App(String),
    /// The machine is wrong: for example the desktop did not mount the e-reader.
    Machine(String),
}

/// The eject of a user who ejects again while the app holds the volume busy: Finder says
/// that the app uses the disk, and the user presses Eject again. `eject` runs again each
/// `pause` until `limit`. `Ok(None)`: the first eject held. `Ok(Some(busy))`: a later eject
/// held, and `busy` is the first refusal. An error of the machine ends at once; an app that
/// still holds the volume at `limit` is a fault of the app.
pub fn eject_again(
    limit: std::time::Duration,
    pause: std::time::Duration,
    mut eject: impl FnMut() -> std::result::Result<(), Wrong>,
) -> std::result::Result<Option<String>, Wrong> {
    let start = std::time::Instant::now();
    let mut first: Option<String> = None;
    loop {
        match eject() {
            Ok(()) => return Ok(first),
            Err(Wrong::App(busy)) => {
                if start.elapsed() >= limit {
                    return Err(Wrong::App(format!(
                        "the app still holds the volume after {:.1} s: {busy}",
                        start.elapsed().as_secs_f64()
                    )));
                }
                first.get_or_insert(busy);
                std::thread::sleep(pause);
            }
            Err(machine) => return Err(machine),
        }
    }
}

/// The text of an eject that held after a refusal.
pub fn held_again(done: String, busy: Option<String>) -> String {
    match busy {
        None => done,
        Some(busy) => format!("{done} (ejected again: {busy})"),
    }
}

/// The e-reader in the guest.
pub struct Device {
    image: Image,
    system: system::Ereader,
}

impl Device {
    /// The e-reader of `section`, before the first step: the copy that [`stage`] made, not
    /// connected. An error: the machine is wrong.
    pub fn prepare(section: &Section, _desktop: &mut dyn Desktop) -> Result<Device> {
        let image = image(&section.image)?;
        Ok(Device {
            image,
            system: system::Ereader::prepare(&image)?,
        })
    }

    /// The verb `connect`: the user plugs the e-reader in, and the system mounts it as it
    /// mounts a USB drive. It waits for the mount. On macOS it then gives the app access to
    /// the volume if the app asks for it ([`access`]).
    pub fn connect(&mut self, desktop: &mut dyn Desktop) -> std::result::Result<String, Wrong> {
        self.system.connect(desktop)
    }

    /// The verb `eject`: the user ejects the e-reader as the system does (the eject of the
    /// file manager). It waits until the volume is gone.
    pub fn eject(&mut self, _desktop: &mut dyn Desktop) -> std::result::Result<String, Wrong> {
        self.system.eject()
    }

    /// The folder where the system mounted the e-reader: `None` if it is not connected or
    /// not mounted. The condition `device_write` of a fault watches it.
    pub fn mount(&self) -> Result<Option<std::path::PathBuf>> {
        self.system.mount()
    }

    /// The check `device_sql`: reads the e-reader from its image, read-only, not through
    /// the app. `PRAGMA integrity_check` gives `ok` for each database, then `sql` gives the
    /// rows `expect` ([`sql::check`]).
    pub fn check_sql(
        &mut self,
        sql: &str,
        expect: &serde_json::Value,
    ) -> std::result::Result<String, Wrong> {
        let kind = self.image.kind;
        self.system
            .read(&mut |root| sql::check(root, kind, sql, expect))
    }
}

/// The device side of the fault E, the e-reader goes away, for the injector of piece B
/// (`tools/journeys/src/faults/`). It pulls the connected e-reader out at once, as a cable
/// that comes loose does, and returns when the system no longer has the disk:
///
/// - Linux: `echo 1 > /sys/block/<disk>/device/delete` (with `sudo`): the kernel drops
///   the USB disk, udisks removes its mount in less than 1 s, and the app shows "No
///   device" (2026-12-18).
/// - macOS: `diskutil unmount force`, then `hdiutil detach -force` of the image.
///
/// The app is not told first. The text names the disk. An error: no e-reader is
/// connected, or the system kept the disk.
pub fn pull_out() -> Result<String> {
    system::pull_out()
}

/// Connects the e-reader of the journey again after [`pull_out`], as the verb `connect`
/// does, and waits for its mount: for the heal of the fault E, if the recovery needs the
/// e-reader. The text names the mount.
pub fn plug_back() -> Result<String> {
    system::plug_back()
}

/// The script of [`plug_back`] without its wait, for a process that runs after the guest
/// ends (the sentry of the fault E, `ryn-journeys leftovers`): on Linux the scan of the SCSI
/// address of the e-reader as root, on macOS the attach of the copy of the run. It plugs
/// back only the e-reader of the journey.
pub fn plug_back_script() -> Result<String> {
    system::plug_back_script()
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
