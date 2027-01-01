use std::path::PathBuf;

use ryn_api::{
    ApiError, ApiResult, Backend, DeviceFile, DeviceKind, Format, SendReport, SyncReport,
};

use super::state::BookTarget;
use crate::state::ViewState;
use crate::sync::DeviceIdentity;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCopy {
    pub target: BookTarget,
    pub device_name: String,
    pub mount: PathBuf,
    pub key: Option<String>,
    /// [`DeviceFile::other_program`] at the time of the question, so that a send deletes only what
    /// its alert named.
    pub other_program: bool,
    pub stays: bool,
}

impl DeviceCopy {
    pub fn identity(&self) -> DeviceIdentity {
        DeviceIdentity::of(self.key.as_deref(), &self.mount)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCopyRequest {
    pub copy: DeviceCopy,
    pub sync_first: bool,
}

impl ViewState {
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
        let file = self.book_device_file(target.book);
        let other_program = file.is_some_and(|file| file.other_program);
        let stays = file.is_some_and(|file| self.stays_after_a_send(file, device.kind));
        self.book.confirm_send_again = Some(DeviceCopy {
            target,
            device_name,
            mount,
            key,
            other_program,
            stays,
        });
        true
    }

    fn stays_after_a_send(&self, file: &DeviceFile, kind: DeviceKind) -> bool {
        let Some(detail) = self.book.detail.as_ref() else {
            return false;
        };
        let sent = if detail.comic_file().is_some() {
            Format::Cbz
        } else if detail.reading_epub().is_some() {
            Format::Epub
        } else {
            Format::Pdf
        };
        let convert = self.sync.shown_options().map(|o| o.convert_to_kepub);
        [true, false]
            .into_iter()
            .filter(|kepub| convert.is_none_or(|convert| convert == *kepub))
            .all(|kepub| !kind.send_replaces(sent, kepub, &file.path))
    }

    pub fn book_send_again_alert(&self) -> Option<(String, String)> {
        let copy = self.book.confirm_send_again.as_ref()?;
        let detail = self.book.detail.as_ref()?;
        let device = copy.device_name.as_str();
        let title = ryn_text::text!(
            "book-send-again-title",
            title = detail.row.title.as_str(),
            device = device
        );
        let text = if copy.stays {
            ryn_text::text!("book-send-again-beside-text", device = device)
        } else if copy.other_program {
            ryn_text::text!("book-send-again-other-text", device = device)
        } else {
            ryn_text::text!("book-send-again-text", device = device)
        };
        Some((title, crate::sync::directions_whole(&text)))
    }

    pub fn take_send_again(&mut self, sync_first: bool) -> Option<DeviceCopyRequest> {
        let copy = self.book.confirm_send_again.take()?;
        Some(DeviceCopyRequest { copy, sync_first })
    }

    pub fn cancel_send_again(&mut self) {
        self.book.confirm_send_again = None;
    }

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
                other_program: file.other_program,
                stays: false,
            },
            sync_first,
        })
    }
}

pub fn send_again(backend: &dyn Backend, request: &DeviceCopyRequest) -> ApiResult<SendReport> {
    if request.sync_first {
        sync_book_first(backend, &request.copy)?;
    }
    let copy = &request.copy;
    crate::sync::actions::check_device(backend, &copy.mount, copy.key.as_deref())?;
    super::actions::send_to_mounted_device(backend, &copy.target, &copy.mount, copy.other_program)
}

pub fn remove_copy(backend: &dyn Backend, request: &DeviceCopyRequest) -> ApiResult<()> {
    if request.sync_first {
        sync_book_first(backend, &request.copy)?;
    }
    let copy = &request.copy;
    crate::sync::actions::check_device(backend, &copy.mount, copy.key.as_deref())?;
    super::actions::remove_from_device(backend, &copy.target, &copy.mount)
}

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
