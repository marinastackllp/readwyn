use futures::FutureExt;
use mtp_rs::{MtpDevice, MtpDeviceBuilder};

use crate::responder::{Limits, MtpResponder, Responder};
use crate::{Bus, IDENTITIES, MtpError, Plugged, UsbId};

fn known() -> Vec<(u16, u16)> {
    IDENTITIES
        .iter()
        .map(|id| (id.vendor, id.product))
        .collect()
}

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
