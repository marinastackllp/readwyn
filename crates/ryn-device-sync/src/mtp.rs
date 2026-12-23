//! The e-readers that connect over MTP: the Kindles of 2024 and later and the Android
//! Tolinos of line A4 (`ryn_mtp`).
//!
//! `ryn_mtp` keeps a mirror of each connected device in the app folder
//! (`<app folder>/MTP devices/<place>/Kindle`). The core finds the mirror as it finds a
//! volume. The calls that read a device refresh the mirror first (`Core::mtp_refresh`);
//! the calls that write to a device write each change of the mirror back after
//! (`Core::mtp_write_back`), and hold the turn of the mirror from the refresh to the end of
//! the write-back (`DeviceSync::mtp_write_turn`).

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

// Not UI text: the name of a folder.
pub const MIRRORS_FOLDER: &str = "MTP devices";

fn device_name(maker: Maker) -> &'static str {
    match maker {
        // Not UI text: the name of a product.
        Maker::Kindle => "Kindle",
        // Not UI text: the name of a product.
        Maker::Tolino => "Tolino",
    }
}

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
    pub fn use_mtp_bus(&self, bus: Arc<dyn ryn_mtp::Bus>) {
        self.host.device_sync_fields().mtp.use_bus(bus);
    }

    /// Only the process of the app calls it: a session holds the device alone.
    pub fn use_usb_for_mtp(&self) {
        self.host
            .device_sync_fields()
            .mtp
            .use_bus(Arc::new(ryn_mtp::usb::UsbBus));
    }

    fn ready_mtp(&self) -> Vec<Connected> {
        self.host
            .device_sync_fields()
            .mtp
            .known()
            .into_iter()
            .filter(|c| c.state == State::Ready)
            .collect()
    }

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

    pub fn mtp_detect(&self) {
        self.host.device_sync_fields().mtp.detect();
    }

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
            Some(Ereader::Tolino(_)) if info.model.is_some() => {
                info.unavailable
                    .retain(|u| u.feature != DeviceFeature::Model);
            }
            _ => {}
        }
    }

    /// A mirror of an MTP device is a folder of this computer: a probe of it tells nothing about
    /// the device.
    pub fn on_device<T>(&self, mount: &Path, result: ApiResult<T>) -> ApiResult<T> {
        if self.is_mtp_mirror(mount) {
            return result;
        }
        crate::on_device(mount, result)
    }

    pub(crate) fn is_mtp_mirror(&self, mount: &Path) -> bool {
        self.host.device_sync_fields().mtp.is_mirror(mount)
    }

    /// The process of a background server holds no session: it reads the mirror as a folder, and
    /// the app refreshes the mirror before the call and writes it back after.
    pub(crate) fn holds_mtp_mirror(&self, mount: &Path) -> bool {
        self.host.device_sync_fields().mtp.has_bus()
            && self.host.device_sync_fields().mtp.is_mirror(mount)
    }

    /// The turn of a call that writes to the device at `mount`, from its refresh to the end of
    /// its write-back ([`ryn_mtp::Devices::write_turn`]). `None` for a volume.
    pub fn mtp_write_turn(&self, mount: &Path) -> Option<ryn_mtp::WriteTurn> {
        self.holds_mtp_mirror(mount)
            .then(|| self.host.device_sync_fields().mtp.write_turn(mount))
    }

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

    pub fn mtp_refresh_stale(&self, mount: &Path) -> ApiResult<()> {
        if self.holds_mtp_mirror(mount) && self.host.device_sync_fields().mtp.stale(mount) {
            self.mtp_refresh(mount)?;
        }
        Ok(())
    }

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

    pub(crate) fn after_device_write<T>(&self, mount: &Path, result: ApiResult<T>) -> ApiResult<T> {
        if !self.holds_mtp_mirror(mount) {
            return result;
        }
        let written = self.mtp_write_back(mount);
        let value = result?;
        written?;
        Ok(value)
    }

    pub fn remove_from_mtp(
        &self,
        mount: &Path,
        path_of: impl FnOnce(&str) -> ApiResult<Option<String>>,
    ) -> ApiResult<()> {
        if !self.holds_mtp_mirror(mount) {
            return Ok(());
        }
        let _turn = self.mtp_write_turn(mount);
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

    pub(crate) fn mtp_fault(&self, mount: &Path, error: MtpError) -> ApiError {
        match self.mtp_maker(mount) {
            Ok(maker) => mtp_error(error, maker),
            Err(gone) => gone,
        }
    }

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

/// A Kindle over MTP has firmware 5 or later, but its mirror can show no sign of it: a Kindle that
/// opened no book has no `.sdr` folder.
pub(crate) fn mtp_kindle(device: Ereader) -> Ereader {
    match device {
        Ereader::Kindle(mut kindle) => {
            kindle.generation = ryn_kindle::Generation::Modern;
            Ereader::Kindle(kindle)
        }
        other => other,
    }
}
