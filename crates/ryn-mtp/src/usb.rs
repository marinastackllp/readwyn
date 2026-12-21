//! The real bus: the USB devices with one of the two identities of an MTP e-reader. On
//! macOS and Linux, `mtp-rs` talks to the device through `nusb`; on Windows, through the
//! Windows Portable Devices stack.
//!
//! On Windows, a request that drops at its limit (`crate::worker`) only ends the wait: the
//! thread of `mtp-rs` for the stack finishes the request, each later request waits behind
//! it, and the memory of the request is in that thread and in the driver. So a drop frees
//! the thread of the device but holds no memory back. With the call limit, an honest device
//! gives the same answers as before the drop.
//!
//! The library for MTP is `mtp-rs` 0.41, through its high-level API only: Readwyn does not
//! use its features `unstable-raw` and `fuzzing`. The tests use its feature
//! `virtual-device` (`crate::testing`), and its feature `unstable-raw` for a test device
//! that sends without end (`worker_endless_tests.rs`).

use futures::FutureExt;
use mtp_rs::{MtpDevice, MtpDeviceBuilder};

use crate::responder::{Limits, MtpResponder, Responder};
use crate::{Bus, IDENTITIES, MtpError, Plugged, UsbId};

/// The pairs of [`IDENTITIES`] for `mtp-rs`.
fn known() -> Vec<(u16, u16)> {
    IDENTITIES
        .iter()
        .map(|id| (id.vendor, id.product))
        .collect()
}

/// The USB bus of this computer.
pub struct UsbBus;

impl Bus for UsbBus {
    fn plugged(&self) -> Result<Vec<Plugged>, MtpError> {
        let devices =
            MtpDevice::list_devices_with_known(&known()).map_err(|e| MtpError::of(e, ""))?;
        Ok(devices
            .into_iter()
            .filter_map(|device| {
                let usb = UsbId {
                    vendor: device.vendor_id,
                    product: device.product_id,
                };
                IDENTITIES.contains(&usb).then_some(Plugged {
                    usb,
                    location: device.location_id,
                    product: device.product,
                })
            })
            .collect())
    }

    fn open(&self, plugged: &Plugged, limits: Limits) -> Result<Box<dyn Responder>, MtpError> {
        let location = plugged.location;
        let opener = Box::new(move || {
            MtpDeviceBuilder::new()
                .timeout(limits.call)
                .known_devices(&known())
                .open_by_location(location)
                .boxed_local()
        });
        Ok(Box::new(MtpResponder::open(opener, limits)?))
    }
}
