//! E-readers that connect over MTP (Media Transfer Protocol): the Kindles of 2024 and later and the
//! Android Tolinos of line A4.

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

pub use devices::{Connected, Devices, State, WriteTurn};
pub use fault::{MtpError, SkipReason, Skipped};
pub use mirror::WriteReport;
pub use responder::{Entry, Limits, Responder};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UsbId {
    pub vendor: u16,
    pub product: u16,
}

pub const KINDLE: UsbId = UsbId {
    vendor: 0x1949,
    product: 0x9981,
};

pub const ANDROID_TOLINO: UsbId = UsbId {
    vendor: 0x4173,
    product: 0x8000,
};

pub const IDENTITIES: [UsbId; 2] = [KINDLE, ANDROID_TOLINO];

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

    pub fn volume_name(self) -> &'static str {
        match self {
            // Not UI text: the names of the volumes of the devices.
            Maker::Kindle => "Kindle",
            Maker::Tolino => "tolino",
        }
    }

    pub fn backup_suffix(self) -> &'static str {
        match self {
            Maker::Kindle => "-kindle",
            Maker::Tolino => "-tolino",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plugged {
    pub usb: UsbId,
    pub location: u64,
    pub product: Option<String>,
}

pub trait Bus: Send + Sync {
    fn plugged(&self) -> Result<Vec<Plugged>, MtpError>;
    fn open(&self, plugged: &Plugged, limits: Limits) -> Result<Box<dyn Responder>, MtpError>;
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
