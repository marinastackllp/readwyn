//! E-readers that connect over MTP (Media Transfer Protocol): the Kindles of 2024 and later
//! and the Android Tolinos of line A4 (`docs/devices/kindle.md`, "Kindles that connect over
//! MTP"; `docs/devices/kobo.md`, "The Android Tolinos").
//!
//! The sync of a volume (`ryn-kindle`, `ryn-device`, and the sync of `ryn-core`) reads and
//! writes the files of a folder. An MTP device shows no folder. So this crate keeps a local
//! mirror of each connected device in the app folder ([`mirror`]): a folder named like the
//! volume of the device (`Kindle`, `tolino`) with the files that the sync reads. The core
//! finds the mirror as it finds a volume. Before each call that reads the device, the core
//! refreshes the mirror; after each call that writes, it writes each changed file back over
//! MTP, with the checks of `docs/devices/kindle.md`, "A Kindle on a Mac that is connected to
//! another server".
//!
//! Each device has a session on its own thread ([`worker`]), and each call has a time limit
//! ([`Limits`]): a device that does not answer is busy, never a hang of the app.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod devices;
pub mod fault;
pub mod mirror;
mod replace;
pub mod responder;
mod select;
pub mod usb;
mod worker;

#[cfg(any(test, feature = "test-support"))]
pub mod testing;

pub use devices::{Connected, Devices, State};
pub use fault::{MtpError, SkipReason, Skipped};
pub use mirror::WriteReport;
pub use responder::{Entry, Limits, Responder};

/// A USB identity: the vendor ID and the product ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UsbId {
    pub vendor: u16,
    pub product: u16,
}

/// An MTP Kindle, with the manufacturer `Amazon`.
pub const KINDLE: UsbId = UsbId {
    vendor: 0x1949,
    product: 0x9981,
};

/// An Android Tolino of line A4 (Android 8.1): Vision 6, Shine 4, Epos 3.
pub const ANDROID_TOLINO: UsbId = UsbId {
    vendor: 0x4173,
    product: 0x8000,
};

/// The only identities that Readwyn opens. Readwyn opens no other MTP device: a phone or a
/// camera is not an e-reader.
pub const IDENTITIES: [UsbId; 2] = [KINDLE, ANDROID_TOLINO];

/// The maker of an MTP e-reader, by its USB identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Maker {
    Kindle,
    Tolino,
}

impl Maker {
    pub fn of(id: UsbId) -> Option<Maker> {
        match id {
            KINDLE => Some(Maker::Kindle),
            ANDROID_TOLINO => Some(Maker::Tolino),
            _ => None,
        }
    }

    /// The name of the folder of the mirror: the name of the volume of a device of this
    /// maker over USB mass storage, so that the core finds it as it finds a volume.
    pub fn volume_name(self) -> &'static str {
        match self {
            // Not UI text: the names of the volumes of the devices.
            Maker::Kindle => "Kindle",
            Maker::Tolino => "tolino",
        }
    }

    /// The suffix of a backup folder of the files of a device of this maker
    /// (`ryn_device::backups`): `<time>-kindle`.
    pub fn backup_suffix(self) -> &'static str {
        match self {
            Maker::Kindle => "-kindle",
            Maker::Tolino => "-tolino",
        }
    }
}

/// A device on the bus with one of the [`IDENTITIES`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plugged {
    pub usb: UsbId,
    /// The place of the device on the bus. It names the device while it stays connected,
    /// and the folder of its mirror. It is never the serial number: the identity of a device
    /// is its `.readwyn/device-id` (`docs/devices/kindle.md`, "Device identity").
    pub location: u64,
    /// The product name of the USB descriptor, if the device gives one.
    pub product: Option<String>,
}

/// The devices on the bus, and the opening of a session: USB ([`usb::UsbBus`]), or in the
/// tests the virtual devices of `mtp-rs` (`testing::VirtualBus`).
pub trait Bus: Send + Sync {
    /// The devices with one of the [`IDENTITIES`]. Other devices are not in the list.
    fn plugged(&self) -> Result<Vec<Plugged>, MtpError>;
    /// Opens a session with the device `plugged`.
    fn open(&self, plugged: &Plugged, limits: Limits) -> Result<Box<dyn Responder>, MtpError>;
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
