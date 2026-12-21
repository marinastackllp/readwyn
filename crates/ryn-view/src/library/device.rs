//! What the library says about the first device: the switch "Only books on …" of the
//! Filter panel and the chip of that filter (`LibraryFilter.dc.html`), the mark of each
//! book on the device and the button that sends a book to it (`LibraryOnDevice.dc.html`,
//! `LibraryListOnDevice.dc.html`), and the eject button of the device card. The status card
//! takes the known device with `SyncState::known_of`.

use ryn_api::{BookId, DeviceInfo};

use crate::book::BookTarget;
use crate::state::ViewState;
use crate::sync::SyncState;

/// The texts of the marks of the books and the device (`LibraryOnDevice.dc.html`,
/// `LibraryListOnDevice.dc.html`). Each book shows either the mark (`SyncState::on_device`)
/// or, under the pointer, the send button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceMarks {
    /// The mark on the cover of a book on the device, as the screen reader speaks it and
    /// as its tooltip shows it: "On Kobo Clara 2E".
    pub on_label: String,
    /// The button over the cover of a book that is not on the device: "Send to Kobo".
    pub send_label: String,
    /// The title of the column of the device in the list: "On Kobo".
    pub column: String,
}

impl SyncState {
    /// The name of the first device in the Filter panel, its chip, and the marks of the
    /// books: the name that the Sync screen, the device card, and "Your e-readers" show
    /// (`crate::sync::device_name`): the name of "Rename…", else the model, else the volume
    /// name.
    pub fn first_device_name(&self) -> Option<String> {
        let device = self.device()?;
        Some(crate::sync::device_name(
            device,
            self.registered(),
            self.known_of(device),
        ))
    }

    /// The switch of the Filter panel: "Only books on Kobo Libra 2", and the count of the
    /// library books on the device. `None` without a device or its contents.
    pub fn only_on_device_row(&self) -> Option<(String, u64)> {
        let contents = self.device_contents.as_ref()?;
        let name = self.first_device_name()?;
        Some((
            ryn_text::text!("library-only-on-device", name = name.as_str()),
            contents.in_library.len() as u64,
        ))
    }

    /// The chip of the filter "Only books on …": "On Kobo Libra 2", else "On the device".
    pub fn only_on_device_chip(&self) -> String {
        match self.first_device_name() {
            Some(name) => ryn_text::text!("library-on-device", name = name),
            None => ryn_text::text!("library-on-the-device").to_owned(),
        }
    }

    /// The texts of the marks of the books. `None` while the library cannot tell which
    /// books are on the device: without a device that Readwyn supports, while the device
    /// needs access, and before its contents load.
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

    /// The label of the eject button of the device card: "Eject Kobo Clara 2E". `None`
    /// without a device to eject.
    pub fn eject_label(&self) -> Option<String> {
        let request = self.eject_request()?;
        Some(ryn_text::text!(
            "window-eject-device",
            name = request.name.as_str()
        ))
    }
}

/// The short name of the maker: "Kobo" of "Kobo Clara 2E", "Kindle". `None` for a Kobo
/// without a model.
fn short_maker(device: &DeviceInfo) -> Option<String> {
    crate::sync::named_maker(device)
}

impl ViewState {
    /// The send of `book` from the library to the device whose marks the books show.
    /// `None` without a library or without the marks (`SyncState::device_marks`).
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
