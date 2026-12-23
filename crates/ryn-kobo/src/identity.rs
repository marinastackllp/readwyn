use ryn_device::identity::{read_device_id, write_device_id_at};

use crate::{KoboDevice, KoboError};

pub fn device_key(id: &str) -> String {
    // Not UI text: the key of a device.
    format!("kobo:{id}")
}

impl KoboDevice {
    pub fn device_id(&self) -> Option<String> {
        read_device_id(&self.mount)
    }

    pub fn write_device_id(&self, id: &str) -> Result<(), KoboError> {
        Ok(write_device_id_at(&self.mount, id)?)
    }
}

#[cfg(test)]
#[path = "identity_tests.rs"]
mod tests;
