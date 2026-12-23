//! The alerts of "Send to device again" (`BookSendAgain.dc.html`) and "Remove from device"
//! (`BookRemoveFromDevice.dc.html`). Before an action replaces or removes the copy of a
//! book on a device, the alert tells what the device loses, and its default button runs the
//! sync Device → Readwyn of the book first (`docs/information/storage.md`, "Never lose data
//! of the user"). The action runs only after that sync applied without an error.

use std::path::PathBuf;

use ryn_api::{ApiError, ApiResult, Backend, DeviceFile, SendReport, SyncReport};

use super::state::BookTarget;
use crate::state::ViewState;

/// The copy of a book on a device that an action replaces or removes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCopy {
    pub target: BookTarget,
    /// The name of the device, as the Sync screen shows it: "Kobo Clara 2E".
    pub device_name: String,
    /// The mount point of the device on this computer.
    pub mount: PathBuf,
    /// The key of the device ([`ryn_api::DeviceInfo::key`]). `None` before its first sync.
    pub key: Option<String>,
}

/// What [`send_again`] and [`remove_copy`] need: the copy, and whether the sync Device →
/// Readwyn of the book runs first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCopyRequest {
    pub copy: DeviceCopy,
    pub sync_first: bool,
}

impl ViewState {
    /// "Send to device again" of the "More actions" menu: the alert asks first. Nothing goes
    /// to the device yet. False without a library, a book, or a device that the library
    /// can read.
    pub fn ask_send_again(&mut self) -> bool {
        let Some(target) = self.book_target() else {
            return false;
        };
        let Some(device) = self.sync.device().filter(|d| d.readable()) else {
            return false;
        };
        let mount = device.mount_point.clone();
        let key = device.key.clone();
        let Some(device_name) = self.sync.first_device_name() else {
            return false;
        };
        self.book.confirm_send_again = Some(DeviceCopy {
            target,
            device_name,
            mount,
            key,
        });
        true
    }

    /// The title and the text of the alert of "Send to device again", or `None` if the
    /// alert does not show or no detail is loaded.
    pub fn book_send_again_alert(&self) -> Option<(String, String)> {
        let copy = self.book.confirm_send_again.as_ref()?;
        let detail = self.book.detail.as_ref()?;
        let device = copy.device_name.as_str();
        let title = ryn_text::text!(
            "book-send-again-title",
            title = detail.row.title.as_str(),
            device = device
        );
        Some((
            title,
            crate::sync::directions_whole(&ryn_text::text!(
                "book-send-again-text",
                device = device
            )),
        ))
    }

    /// A button of the alert of "Send to device again": the alert closes, and gives the
    /// send. `sync_first` is the default button. A second press gives nothing.
    pub fn take_send_again(&mut self, sync_first: bool) -> Option<DeviceCopyRequest> {
        let copy = self.book.confirm_send_again.take()?;
        Some(DeviceCopyRequest { copy, sync_first })
    }

    /// "Cancel" or Escape of the alert of "Send to device again": the copy stays as it is.
    pub fn cancel_send_again(&mut self) {
        self.book.confirm_send_again = None;
    }

    /// The title and the text of the alert of "Remove from device" for the shown book,
    /// or `None` if the alert does not show or no detail is loaded.
    pub fn book_remove_device_alert(&self) -> Option<(String, String)> {
        let file = self.book.confirm_device_removal.as_ref()?;
        let detail = self.book.detail.as_ref()?;
        let device = file.device_name.as_str();
        let title = ryn_text::text!(
            "book-remove-device-title",
            title = detail.row.title.as_str(),
            device = device
        );
        Some((
            title,
            crate::sync::directions_whole(&ryn_text::text!(
                "book-remove-device-text",
                device = device
            )),
        ))
    }

    /// The removal of `file`, the copy of the book of the page or of the menu.
    /// `sync_first` is the default button of the alert. `None` without a library or a book.
    pub fn device_removal_request(
        &self,
        file: &DeviceFile,
        sync_first: bool,
    ) -> Option<DeviceCopyRequest> {
        Some(DeviceCopyRequest {
            copy: DeviceCopy {
                target: self.book_target()?,
                device_name: file.device_name.clone(),
                mount: file.mount.clone(),
                key: Some(file.key.clone()).filter(|k| !k.is_empty()),
            },
            sync_first,
        })
    }
}

/// The send of "Send to device again": the new copy replaces the copy on the device. With
/// `sync_first`, the sync Device → Readwyn of the book runs first, and an error of that
/// sync stops the send. It goes only to the device that the alert named
/// ([`crate::sync::actions::check_device`]).
pub fn send_again(backend: &dyn Backend, request: &DeviceCopyRequest) -> ApiResult<SendReport> {
    if request.sync_first {
        sync_book_first(backend, &request.copy)?;
    }
    let copy = &request.copy;
    crate::sync::actions::check_device(backend, &copy.mount, copy.key.as_deref())?;
    super::actions::send_to_mounted_device(backend, &copy.target, &copy.mount)
}

/// "Remove from device": the copy goes from the device. With `sync_first`, the sync Device
/// → Readwyn of the book runs first, and an error of that sync stops the removal. The copy
/// goes only from the device that the alert named, as in [`send_again`].
pub fn remove_copy(backend: &dyn Backend, request: &DeviceCopyRequest) -> ApiResult<()> {
    if request.sync_first {
        sync_book_first(backend, &request.copy)?;
    }
    let copy = &request.copy;
    crate::sync::actions::check_device(backend, &copy.mount, copy.key.as_deref())?;
    super::actions::remove_from_device(backend, &copy.target, &copy.mount)
}

/// The sync Device → Readwyn of the book of `copy` ([`crate::sync::actions::sync_book_from_device`]).
/// Its error says that the device did not change.
fn sync_book_first(backend: &dyn Backend, copy: &DeviceCopy) -> ApiResult<Option<SyncReport>> {
    crate::sync::actions::sync_book_from_device(
        backend,
        &copy.target.library,
        copy.target.book,
        &copy.mount,
        copy.key.as_deref(),
    )
    .map_err(|e| sync_first_failed(e, &copy.device_name))
}

/// The error of the sync before a send, a removal, or the restore of a backup
/// (`crate::settings::backups`): the reason, and that the copy on the device did not
/// change.
pub(crate) fn sync_first_failed(error: ApiError, device: &str) -> ApiError {
    ApiError {
        message: crate::sync::directions_whole(&ryn_text::text!(
            "book-sync-first-failed",
            device = device,
            reason = error.message.as_str()
        )),
        ..error
    }
}

#[cfg(test)]
#[path = "sync_first_tests.rs"]
mod tests;
