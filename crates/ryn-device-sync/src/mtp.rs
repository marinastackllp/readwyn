//! The e-readers that connect over MTP: the Kindles of 2024 and later and the Android
//! Tolinos of line A4 (`ryn_mtp`).
//!
//! `ryn_mtp` keeps a mirror of each connected device in the app folder
//! (`<app folder>/MTP devices/<place>/Kindle`). The core finds the mirror as it finds a
//! volume. The calls that read a device refresh the mirror first (`Core::mtp_refresh`);
//! the calls that write to a device write each change of the mirror back after
//! (`Core::mtp_write_back`).

use std::path::Path;
use std::sync::Arc;

use ryn_api::{
    ApiError, ApiResult, DeviceBlockReason, DeviceBlocked, DeviceConnection, DeviceFeature,
    DeviceInfo, ErrorKind,
};
use ryn_mtp::{Connected, Maker, MtpError, State};
use ryn_text::text;

use crate::DeviceSync;
use crate::ereader::{self, Ereader};

/// The name of the folder of the mirrors in the app folder.
/// `docs/information/storage.md`, "Never lose data of the user", gives when a delete of it
/// is safe.
// Not UI text: the name of a folder.
pub const MIRRORS_FOLDER: &str = "MTP devices";

/// The name of a device of `maker` in a message: "Kindle", "Tolino".
fn device_name(maker: Maker) -> &'static str {
    match maker {
        // Not UI text: the name of a product.
        Maker::Kindle => "Kindle",
        // Not UI text: the name of a product.
        Maker::Tolino => "Tolino",
    }
}

/// The error of a fault of an MTP device of `maker`, with the message that the user reads.
fn mtp_error(error: MtpError, maker: Maker) -> ApiError {
    match error {
        MtpError::Gone => ryn_api::fault::Fault::DeviceGone.error(),
        MtpError::Busy | MtpError::HeldByAnotherProgram | MtpError::NoPermission => {
            ApiError::new(ErrorKind::NotConnected, error.message(device_name(maker)))
        }
        other => ApiError::other(other.message(device_name(maker))),
    }
}

impl DeviceSync<'_> {
    /// Uses the bus `bus` for the MTP e-readers. The app turns the USB bus on
    /// (`ryn_mtp::usb::UsbBus`); the tests give virtual devices. Without a bus, the core
    /// finds no MTP e-reader.
    pub fn use_mtp_bus(&self, bus: Arc<dyn ryn_mtp::Bus>) {
        self.host.device_sync_fields().mtp.use_bus(bus);
    }

    /// Uses the USB bus of this computer for the MTP e-readers. Only the process of the app
    /// calls it: a session holds the device alone, so the background server, the headless
    /// server, and the CLI open no device, and read a mirror as a folder. The core of the app
    /// finds the mirror as a volume. If the app runs the server in its own process, the core
    /// refreshes the mirror before each call that reads the device and writes it back after
    /// each call that writes to it; if the background server holds the libraries, the client
    /// does it (`Client::through_mirror`). A mirror of a device that left stays in its
    /// folder, but no `DeviceInfo` names it, so no call goes to it.
    pub fn use_usb_for_mtp(&self) {
        self.host
            .device_sync_fields()
            .mtp
            .use_bus(Arc::new(ryn_mtp::usb::UsbBus));
    }

    /// The connected MTP devices that Readwyn can read, with their mirrors.
    fn ready_mtp(&self) -> Vec<Connected> {
        self.host
            .device_sync_fields()
            .mtp
            .known()
            .into_iter()
            .filter(|c| c.state == State::Ready)
            .collect()
    }

    /// The MTP e-readers (Kindles and Android Tolinos) whose mirrors the core reads as
    /// e-readers.
    pub(crate) fn mtp_ereaders(&self) -> Vec<Ereader> {
        self.ready_mtp()
            .into_iter()
            .filter_map(|c| {
                let slot = c.mount.parent()?.to_owned();
                ereader::detect_in(&[slot])
                    .into_iter()
                    .find(|d| d.mount() == &c.mount)
            })
            .map(mtp_kindle)
            .collect()
    }

    /// Finds the MTP devices that connected or left since the last check: a device that
    /// connected gets its first refresh.
    pub fn mtp_detect(&self) {
        self.host.device_sync_fields().mtp.detect();
    }

    /// The connected MTP devices that Readwyn cannot read now: busy, held by another
    /// program, or not open to this user. The Sync screen shows each with the steps and
    /// "Try again".
    pub fn mtp_blocked(&self) -> Vec<DeviceInfo> {
        self.host
            .device_sync_fields()
            .mtp
            .known()
            .into_iter()
            .filter_map(|c| {
                let (reason, error) = match c.state {
                    State::Ready => return None,
                    State::Busy => (DeviceBlockReason::Busy, MtpError::Busy),
                    State::HeldByAnotherProgram => (
                        DeviceBlockReason::HeldByAnotherProgram,
                        MtpError::HeldByAnotherProgram,
                    ),
                    State::NoPermission => {
                        (DeviceBlockReason::NoPermission, MtpError::NoPermission)
                    }
                };
                let kind = match c.maker {
                    Maker::Kindle => ryn_api::DeviceKind::Kindle,
                    Maker::Tolino => ryn_api::DeviceKind::AndroidTolino,
                };
                Some(DeviceInfo {
                    name: c.maker.volume_name().to_owned(),
                    model: c.model.as_deref().and_then(ryn_parse::clean::clean_value),
                    art: (c.maker == Maker::Kindle).then(|| "kindle".to_owned()),
                    connection: DeviceConnection::Mtp,
                    free_bytes: c.space.map(|s| s.free),
                    capacity_bytes: c.space.map(|s| s.total),
                    kind,
                    blocked: Some(DeviceBlocked {
                        reason,
                        message: error.message(device_name(c.maker)),
                    }),
                    mount_point: c.mount,
                    ..DeviceInfo::default()
                })
            })
            .collect()
    }

    /// The facts of a device that connects over MTP, in place of the facts that its mirror
    /// gives: the connection, the space of the device (the mirror is on this computer), the
    /// model of the MTP device name, the parts that a Kindle that hides `system/` lacks,
    /// and the model of an Android Tolino.
    pub(crate) fn mtp_facts(&self, info: &mut DeviceInfo, device: Option<&Ereader>) {
        let Some(connected) = self
            .host
            .device_sync_fields()
            .mtp
            .connected(&info.mount_point)
        else {
            return;
        };
        info.connection = DeviceConnection::Mtp;
        info.free_bytes = connected.space.map(|s| s.free);
        info.capacity_bytes = connected.space.map(|s| s.total);
        info.needs_access = false;
        if let Some(model) = connected
            .model
            .as_deref()
            .and_then(ryn_parse::clean::clean_value)
        {
            info.model = Some(model);
        }
        match device {
            Some(Ereader::Kindle(kindle)) => {
                info.unavailable =
                    kindle.unavailable_over_mtp(info.model.is_some(), connected.system_shown);
            }
            // The storage of an Android Tolino does not name its model. Its MTP device name
            // is the model name.
            Some(Ereader::Tolino(_)) if info.model.is_some() => {
                info.unavailable
                    .retain(|u| u.feature != DeviceFeature::Model);
            }
            _ => {}
        }
    }

    /// The result of a call on the e-reader at `mount`, with the fault that a probe of the
    /// e-reader finds (`crate::on_device`). A mirror of an MTP device is a folder of this
    /// computer: a probe of it tells nothing about the device, and the fault of the session
    /// stays.
    pub fn on_device<T>(&self, mount: &Path, result: ApiResult<T>) -> ApiResult<T> {
        if self.is_mtp_mirror(mount) {
            return result;
        }
        crate::on_device(mount, result)
    }

    /// True if `mount` is the mirror of an MTP device.
    pub(crate) fn is_mtp_mirror(&self, mount: &Path) -> bool {
        self.host.device_sync_fields().mtp.is_mirror(mount)
    }

    /// True if `mount` is the mirror of an MTP device and this process holds the sessions
    /// with the devices. The process of a background server holds none: it reads the
    /// mirror as a folder, and the app refreshes the mirror before the call and writes it
    /// back after (`ryn-client`).
    pub(crate) fn holds_mtp_mirror(&self, mount: &Path) -> bool {
        self.host.device_sync_fields().mtp.has_bus()
            && self.host.device_sync_fields().mtp.is_mirror(mount)
    }

    /// Before a call that reads the device at `mount` (the preview of a sync, the change
    /// counts, the book list, a send, a removal): brings its mirror to the state of the
    /// device. Nothing for a volume.
    pub fn mtp_refresh(&self, mount: &Path) -> ApiResult<()> {
        if !self.holds_mtp_mirror(mount) {
            return Ok(());
        }
        let maker = self.mtp_maker(mount)?;
        self.host
            .device_sync_fields()
            .mtp
            .refresh(mount)
            .map_err(|e| mtp_error(e, maker))
    }

    /// Before the apply of a sync to the device at `mount`, which runs on the mirror that its
    /// preview refreshed: refreshes the mirror only if a refresh after the preview failed.
    /// Without it, the library would take the sync, and the write-back would then fail.
    pub fn mtp_refresh_stale(&self, mount: &Path) -> ApiResult<()> {
        if self.holds_mtp_mirror(mount) && self.host.device_sync_fields().mtp.stale(mount) {
            self.mtp_refresh(mount)?;
        }
        Ok(())
    }

    /// After a call that wrote to the device at `mount` (the apply of a sync, a send, a
    /// removal): writes each changed, new, or deleted file of its mirror to the device. A
    /// file that changed on the device since the refresh is not written: the error names the
    /// first such file with the reason (`mtp-changed`). Nothing for a volume.
    pub fn mtp_write_back(&self, mount: &Path) -> ApiResult<()> {
        if !self.holds_mtp_mirror(mount) {
            return Ok(());
        }
        let maker = self.mtp_maker(mount)?;
        let backups = self.backups_folder()?;
        let report = self
            .host
            .device_sync_fields()
            .mtp
            .write_back(mount, &backups)
            .map_err(|e| mtp_error(e, maker))?;
        match report.skipped.first() {
            Some(skipped) => Err(ApiError::other(skipped.message(device_name(maker)))),
            None => Ok(()),
        }
    }

    /// The result of a call that wrote to the device at `mount`, after the write-back of its
    /// mirror. A write-back that fails turns a result into its error.
    pub(crate) fn after_device_write<T>(&self, mount: &Path, result: ApiResult<T>) -> ApiResult<T> {
        if !self.holds_mtp_mirror(mount) {
            return result;
        }
        let written = self.mtp_write_back(mount);
        let value = result?;
        written?;
        Ok(value)
    }

    /// Before the library removes a book and the record of its path from the device at
    /// `mount`: deletes the file on an MTP device. `path_of` gives the recorded path of the
    /// book on the device with a key. The removal of the library then finds no file, and drops
    /// the record. A file that the device keeps stays in its mirror too, so that the user can
    /// remove it again. Nothing for a volume.
    pub fn remove_from_mtp(
        &self,
        mount: &Path,
        path_of: impl FnOnce(&str) -> ApiResult<Option<String>>,
    ) -> ApiResult<()> {
        if !self.holds_mtp_mirror(mount) {
            return Ok(());
        }
        self.mtp_refresh(mount)?;
        let device = self.ereader_at(mount)?;
        let not_there = || ApiError::not_found(text!("core-device-book-not-there"));
        let key = device.key_checked()?.ok_or_else(not_there)?;
        let path = path_of(&key)?.ok_or_else(not_there)?;
        let journal = self.removal_journal(&device)?;
        let removed = device
            .remove_book(&path, journal.as_deref())
            .and_then(|_| self.mtp_write_back(mount));
        if removed.is_err() {
            self.host.device_sync_fields().mtp.undo(mount);
        }
        removed
    }

    /// The error of the fault `error` of the MTP device at `mount`.
    pub(crate) fn mtp_fault(&self, mount: &Path, error: MtpError) -> ApiError {
        match self.mtp_maker(mount) {
            Ok(maker) => mtp_error(error, maker),
            Err(gone) => gone,
        }
    }

    /// "Eject" of an MTP device: closes its session (`ryn_mtp::Devices::eject`). The device
    /// stays usable while it is connected, and its session opens again when it connects
    /// again. A busy device or one that another program holds ejects too: Readwyn lets it go.
    pub(crate) fn mtp_eject(&self, mount: &Path) -> ApiResult<()> {
        let connected = self
            .host
            .device_sync_fields()
            .mtp
            .connected(mount)
            .ok_or_else(|| ryn_api::fault::Fault::DeviceGone.error())?;
        self.host
            .device_sync_fields()
            .mtp
            .eject(mount)
            .map_err(|e| mtp_error(e, connected.maker))
    }

    /// The maker of the connected MTP device at `mount`. An error if no connected device has
    /// its mirror there: the device left.
    fn mtp_maker(&self, mount: &Path) -> ApiResult<Maker> {
        let connected = self
            .host
            .device_sync_fields()
            .mtp
            .connected(mount)
            .ok_or_else(|| ryn_api::fault::Fault::DeviceGone.error())?;
        match connected.state {
            State::Ready => Ok(connected.maker),
            State::Busy => Err(mtp_error(MtpError::Busy, connected.maker)),
            State::HeldByAnotherProgram => {
                Err(mtp_error(MtpError::HeldByAnotherProgram, connected.maker))
            }
            State::NoPermission => Err(mtp_error(MtpError::NoPermission, connected.maker)),
        }
    }
}

/// A Kindle that connects over MTP is a Kindle of firmware 5 or later, also when its mirror
/// shows no sign of it yet: a Kindle that opened no book has no `.sdr` folder.
pub(crate) fn mtp_kindle(device: Ereader) -> Ereader {
    match device {
        Ereader::Kindle(mut kindle) => {
            kindle.generation = ryn_kindle::Generation::Modern;
            Ereader::Kindle(kindle)
        }
        other => other,
    }
}
