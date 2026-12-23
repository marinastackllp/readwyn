use ryn_api::{BookId, DeviceInfo};

use crate::book::BookTarget;
use crate::state::ViewState;
use crate::sync::SyncState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceMarks {
    pub on_label: String,
    pub send_label: String,
    pub column: String,
}

impl SyncState {
    pub fn first_device_name(&self) -> Option<String> {
        let device = self.device()?;
        Some(crate::sync::device_name(
            device,
            self.registered(),
            self.known_of(device),
        ))
    }

    pub fn only_on_device_row(&self) -> Option<(String, u64)> {
        let contents = self.device_contents.as_ref()?;
        let name = self.first_device_name()?;
        Some((
            ryn_text::text!("library-only-on-device", name = name.as_str()),
            contents.in_library.len() as u64,
        ))
    }

    pub fn only_on_device_chip(&self) -> String {
        match self.first_device_name() {
            Some(name) => ryn_text::text!("library-on-device", name = name),
            None => ryn_text::text!("library-on-the-device").to_owned(),
        }
    }

    pub fn device_marks(&self) -> Option<DeviceMarks> {
        let device = self.device().filter(|d| d.readable())?;
        self.device_contents.as_ref()?;
        let name = self.first_device_name()?;
        let (send_label, column) = match short_maker(device) {
            Some(maker) => (
                ryn_text::text!("library-send-to", maker = maker.as_str()),
                ryn_text::text!("library-on-device", name = maker),
            ),
            None => (
                ryn_text::text!("library-send-to-device").to_owned(),
                ryn_text::text!("library-on-the-device").to_owned(),
            ),
        };
        Some(DeviceMarks {
            on_label: ryn_text::text!("library-on-device", name = name),
            send_label,
            column,
        })
    }

    pub fn eject_label(&self) -> Option<String> {
        let request = self.eject_request()?;
        Some(ryn_text::text!(
            "window-eject-device",
            name = request.name.as_str()
        ))
    }
}

fn short_maker(device: &DeviceInfo) -> Option<String> {
    crate::sync::named_maker(device)
}

impl ViewState {
    pub fn send_target(&self, book: BookId) -> Option<BookTarget> {
        self.sync.device_marks()?;
        Some(BookTarget {
            library: self.library.current.clone()?,
            book,
        })
    }
}

#[cfg(test)]
#[path = "device_tests.rs"]
mod tests;
