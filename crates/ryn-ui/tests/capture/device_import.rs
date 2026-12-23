//! The samples of the import from an e-reader: `ImportDevice.dc.html`,
//! `ImportDeviceEmpty.dc.html`, `ImportDeviceRunning.dc.html`, `ImportDeviceDone.dc.html`,
//! and `ImportDeviceStopped.dc.html`.

use ryn_api::*;
use ryn_ui::LibraryWindow;

use super::cover_samples::cover_of;

/// The books of `ImportDevice.dc.html`: title, author, size, percent read, and what keeps
/// the book out.
fn sample() -> Vec<DeviceImportBook> {
    let book = |title: &str, author: &str, size: u64, read: Option<f32>, cannot| DeviceImportBook {
        key: title.to_owned(),
        title: title.to_owned(),
        author: (!author.is_empty()).then(|| author.to_owned()),
        size: Some(size),
        percent_read: read,
        cannot,
    };
    use CannotImport::{Cloud, Format, Gone, Protected};
    let text = Some(Format("TXT".into()));
    vec![
        book(
            "A Wizard of Earthsea",
            "Ursula K. Le Guin",
            1_800_000,
            Some(100.),
            None,
        ),
        book(
            "Barchester Towers",
            "Anthony Trollope",
            2_400_000,
            None,
            None,
        ),
        book("Doctor Thorne", "Anthony Trollope", 2_000_000, None, None),
        book("Emma", "Jane Austen", 1_100_000, Some(62.), None),
        book("Daniel Deronda", "George Eliot", 0, None, Some(Protected)),
        book("Field notes", "", 0, None, text),
        book(
            "The Farthest Shore",
            "Ursula K. Le Guin",
            0,
            None,
            Some(Cloud),
        ),
        book(
            "The Tombs of Atuan",
            "Ursula K. Le Guin",
            0,
            None,
            Some(Gone),
        ),
    ]
}

pub(crate) fn books(screen: &str) -> DeviceImportBooks {
    DeviceImportBooks {
        books: match screen {
            "import-device-empty" => Vec::new(),
            _ => sample(),
        },
        in_library: 30,
    }
}

pub(crate) fn looks(keys: &[String]) -> Vec<DeviceImportLook> {
    keys.iter()
        .map(|key| DeviceImportLook {
            cannot: None,
            cover: cover_of(key),
        })
        .collect()
}

/// The end of the import of 12 books.
fn report(screen: &str) -> DeviceImportReport {
    let added = |count: u64| AddReport {
        added: (1..=count).map(BookId).collect(),
        ..AddReport::default()
    };
    if screen == "welcome-import-stopped" {
        return DeviceImportReport {
            total: 12,
            fault: Some(ryn_api::fault::Fault::DiskFull.message()),
            ..DeviceImportReport::default()
        };
    }
    if screen == "import-device-stopped" {
        return DeviceImportReport {
            report: added(5),
            total: 12,
            fault: Some(ryn_api::fault::Fault::DeviceGone.message()),
            ..DeviceImportReport::default()
        };
    }
    DeviceImportReport {
        report: added(10),
        not_imported: vec![
            ("Daniel Deronda".into(), CannotImport::Protected),
            ("Old Notes".into(), CannotImport::Damaged),
        ],
        total: 12,
        ..DeviceImportReport::default()
    }
}

/// Shows the notice of the end of the import, as the reply of the call does.
pub(crate) fn show_end(view: &mut LibraryWindow, screen: &str) {
    let mut form = view
        .state
        .device_import_form(None)
        .expect("the Kobo of the sample");
    form.apply_list(Ok(books("import-device")));
    let request = form.start_request().expect("the ticked books");
    view.state.apply_device_import(&request, &report(screen));
}
