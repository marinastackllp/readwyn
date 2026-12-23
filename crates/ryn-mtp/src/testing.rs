//! The test devices: a bus of virtual devices of `mtp-rs` (feature `virtual-device`), each a
//! folder of this computer behind a real MTP session, with the rules of a firmware band
//! ([`Rules`]). The checks of `ryn-core` plug a device, call the core, and look at the
//! folder.
//!
//! The registry of `mtp-rs` gives each registered virtual device the identity
//! `0xFFFF:0x0001`, so a registered device is never an e-reader. This bus gives the plugged
//! devices the identity of an e-reader and opens each with `MtpDeviceBuilder::open_virtual`
//! behind the same seam as the USB bus ([`crate::Bus`]).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use futures::FutureExt;
use mtp_rs::MtpDeviceBuilder;
use mtp_rs::virtual_device::{VirtualDeviceConfig, VirtualStorageConfig};
use parking_lot::Mutex;
use ryn_device::facts::Space;

use crate::responder::{Entry, Limits, MtpResponder, Responder};
use crate::{Bus, MtpError, Plugged, UsbId};

/// The rules of a firmware band: the folders that the responder hides, with everything
/// under them, and the extensions whose transfer it blocks. A transfer into a hidden folder
/// fails, as on the device.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules {
    /// Paths relative to the storage root, in their letter case: `system`, `system/kdis`.
    pub hidden: Vec<String>,
    /// Lowercase extensions without the dot: `aa`, `aax`.
    pub blocked_extensions: Vec<String>,
}

impl Rules {
    pub fn new(hidden: &[&str], blocked_extensions: &[&str]) -> Rules {
        Rules {
            hidden: hidden.iter().map(|h| (*h).to_owned()).collect(),
            blocked_extensions: blocked_extensions.iter().map(|e| (*e).to_owned()).collect(),
        }
    }

    /// True if the responder hides `path`.
    pub fn hides(&self, path: &str) -> bool {
        self.hidden.iter().any(|h| {
            path == h
                || path
                    .strip_prefix(h.as_str())
                    .is_some_and(|r| r.starts_with('/'))
        })
    }

    fn blocks(&self, path: &str) -> bool {
        let extension = path
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default();
        self.hides(path) || self.blocked_extensions.contains(&extension)
    }
}

/// A virtual device on the bus.
#[derive(Debug, Clone)]
pub struct VirtualDevice {
    pub usb: UsbId,
    /// The place on the bus: a different number for each device of a check.
    pub location: u64,
    /// The serial number of the virtual device: unique in the process, because the hooks of
    /// `mtp-rs` (`force_operation_wedge`) find a device by it.
    pub serial: String,
    /// The MTP device name.
    pub model: String,
    /// The folder that the storage of the device shows.
    pub folder: PathBuf,
    pub rules: Rules,
    /// False for a device without a rename.
    pub supports_rename: bool,
    /// The time that the device takes to answer a transfer of a file: a device that takes
    /// longer than the time limit is busy.
    pub send_delay: Duration,
    /// False for a device without a partial read (`GetPartialObject` and
    /// `GetPartialObject64`): the device sends each file whole, from its start.
    pub partial_reads: bool,
}

impl VirtualDevice {
    /// A device with the identity `usb` and the folder `folder`, at the place `location`.
    pub fn new(usb: UsbId, location: u64, model: &str, folder: PathBuf) -> VirtualDevice {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        VirtualDevice {
            usb,
            location,
            serial: format!("readwyn-test-{}-{n}", std::process::id()),
            model: model.to_owned(),
            folder,
            rules: Rules::default(),
            supports_rename: true,
            send_delay: Duration::ZERO,
            partial_reads: true,
        }
    }

    pub(crate) fn config(&self) -> VirtualDeviceConfig {
        VirtualDeviceConfig {
            // Not UI text: a field of the virtual device that no screen shows.
            manufacturer: "Readwyn".into(),
            model: self.model.clone(),
            serial: self.serial.clone(),
            storages: vec![VirtualStorageConfig {
                // Not UI text: the storage description of an MTP Kindle.
                description: "Internal Storage".into(),
                capacity: 8 << 30,
                backing_dir: self.folder.clone(),
                read_only: false,
            }],
            supports_rename: self.supports_rename,
            supports_partial_object: self.partial_reads,
            supports_partial_object_64: self.partial_reads,
            send_object_answer_delay: self.send_delay,
            watch_backing_dirs: false,
            event_poll_interval: Duration::ZERO,
            ..VirtualDeviceConfig::default()
        }
    }
}

/// What the bus does to a device at its next call.
#[derive(Debug, Default)]
struct Faults {
    /// Another program holds the device: each open fails.
    held: bool,
    /// The device leaves the bus at its next write or delete.
    unplug_at_write: bool,
    /// The fault of the next delete.
    delete_fault: Option<MtpError>,
    /// The number of next opens that fail as the open of a busy device.
    busy_opens: usize,
}

#[derive(Default)]
struct Shared {
    devices: Vec<VirtualDevice>,
    faults: HashMap<u64, Faults>,
    /// The number of sessions that each device opened.
    opens: HashMap<u64, usize>,
}

/// A bus of virtual devices.
#[derive(Default, Clone)]
pub struct VirtualBus {
    shared: Arc<Mutex<Shared>>,
}

impl VirtualBus {
    pub fn new() -> VirtualBus {
        VirtualBus::default()
    }

    /// Plugs the device `device` in.
    pub fn plug(&self, device: VirtualDevice) {
        let mut shared = self.shared.lock();
        shared.devices.retain(|d| d.location != device.location);
        shared.devices.push(device);
    }

    /// Unplugs the device at `location`.
    pub fn unplug(&self, location: u64) {
        self.shared
            .lock()
            .devices
            .retain(|d| d.location != location);
    }

    /// Another program holds the device at `location` (`held`), or lets it go.
    pub fn hold(&self, location: u64, held: bool) {
        self.shared.lock().faults.entry(location).or_default().held = held;
    }

    /// The next `opens` opens of the device at `location` fail with [`MtpError::Busy`]: the
    /// device does not answer the open in time.
    pub fn busy_at_open(&self, location: u64, opens: usize) {
        self.shared
            .lock()
            .faults
            .entry(location)
            .or_default()
            .busy_opens = opens;
    }

    /// The device at `location` leaves the bus at its next write or delete, which fails with
    /// [`MtpError::Gone`].
    pub fn unplug_at_next_write(&self, location: u64) {
        self.shared
            .lock()
            .faults
            .entry(location)
            .or_default()
            .unplug_at_write = true;
    }

    /// The next delete of the device at `location` fails with `fault`, and deletes nothing.
    pub fn fail_next_delete(&self, location: u64, fault: MtpError) {
        self.shared
            .lock()
            .faults
            .entry(location)
            .or_default()
            .delete_fault = Some(fault);
    }

    /// The next call of the device at `location` fails as a call of a device that wants a
    /// new session (`mtp_rs::Error::DeviceReset`). False if the device has no session.
    pub fn wedge(&self, location: u64) -> bool {
        let serial = self.serial(location);
        serial.is_some_and(|s| mtp_rs::virtual_device::force_operation_wedge(&s))
    }

    /// The device at `location` finds each change that a check made in its folder without
    /// MTP. False if the device has no session.
    pub fn rescan(&self, location: u64) -> bool {
        let serial = self.serial(location);
        serial.is_some_and(|s| mtp_rs::virtual_device::rescan_virtual_device(&s).is_some())
    }

    /// The number of sessions that the device at `location` opened.
    pub fn opens(&self, location: u64) -> usize {
        self.shared
            .lock()
            .opens
            .get(&location)
            .copied()
            .unwrap_or(0)
    }

    fn serial(&self, location: u64) -> Option<String> {
        let shared = self.shared.lock();
        shared
            .devices
            .iter()
            .find(|d| d.location == location)
            .map(|d| d.serial.clone())
    }
}

impl Bus for VirtualBus {
    fn plugged(&self) -> Result<Vec<Plugged>, MtpError> {
        Ok(self
            .shared
            .lock()
            .devices
            .iter()
            .filter(|d| crate::IDENTITIES.contains(&d.usb))
            .map(|d| Plugged {
                usb: d.usb,
                location: d.location,
                product: Some(d.model.clone()),
            })
            .collect())
    }

    fn open(&self, plugged: &Plugged, limits: Limits) -> Result<Box<dyn Responder>, MtpError> {
        let device = {
            let mut shared = self.shared.lock();
            if shared.faults.get(&plugged.location).is_some_and(|f| f.held) {
                return Err(MtpError::HeldByAnotherProgram);
            }
            if let Some(faults) = shared.faults.get_mut(&plugged.location)
                && faults.busy_opens > 0
            {
                faults.busy_opens -= 1;
                return Err(MtpError::Busy);
            }
            let device = shared
                .devices
                .iter()
                .find(|d| d.location == plugged.location)
                .cloned()
                .ok_or(MtpError::Gone)?;
            *shared.opens.entry(plugged.location).or_default() += 1;
            device
        };
        let config = device.config();
        let opener = Box::new(move || {
            MtpDeviceBuilder::new()
                .timeout(limits.call)
                .open_virtual(config.clone())
                .boxed_local()
        });
        let inner = MtpResponder::open(opener, limits)?;
        Ok(Box::new(BandResponder {
            inner,
            rules: device.rules,
            location: device.location,
            bus: self.clone(),
        }))
    }
}

/// A responder with the rules of a firmware band.
struct BandResponder {
    inner: MtpResponder,
    rules: Rules,
    location: u64,
    bus: VirtualBus,
}

impl BandResponder {
    /// The unplug of [`VirtualBus::unplug_at_next_write`].
    fn unplug_if_asked(&self) -> Result<(), MtpError> {
        let unplug = {
            let mut shared = self.bus.shared.lock();
            let faults = shared.faults.entry(self.location).or_default();
            std::mem::take(&mut faults.unplug_at_write)
        };
        if unplug {
            self.bus.unplug(self.location);
            return Err(MtpError::Gone);
        }
        Ok(())
    }
}

impl Responder for BandResponder {
    fn model(&mut self) -> Option<String> {
        self.inner.model()
    }

    fn space(&mut self) -> Result<Space, MtpError> {
        self.inner.space()
    }

    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError> {
        if self.rules.hides(folder) {
            return Err(MtpError::NotFound(folder.to_owned()));
        }
        let prefix = if folder.is_empty() {
            String::new()
        } else {
            format!("{folder}/")
        };
        Ok(self
            .inner
            .list(folder)?
            .into_iter()
            .filter(|e| !self.rules.hides(&format!("{prefix}{}", e.name)))
            .collect())
    }

    fn forget(&mut self) {
        self.inner.forget();
    }

    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
        if self.rules.hides(path) {
            return Err(MtpError::NotFound(path.to_owned()));
        }
        self.inner.read(path, size)
    }

    fn read_range(&mut self, path: &str, offset: u64, len: u32) -> Result<Vec<u8>, MtpError> {
        if self.rules.hides(path) {
            return Err(MtpError::NotFound(path.to_owned()));
        }
        self.inner.read_range(path, offset, len)
    }

    fn reads_parts(&self) -> bool {
        self.inner.reads_parts()
    }

    fn write(&mut self, path: &str, bytes: Vec<u8>, modified: Option<i64>) -> Result<(), MtpError> {
        self.unplug_if_asked()?;
        if self.rules.blocks(path) {
            return Err(MtpError::Refused(path.to_owned()));
        }
        self.inner.write(path, bytes, modified)
    }

    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        if self.rules.hides(path) {
            return Err(MtpError::NotFound(path.to_owned()));
        }
        self.unplug_if_asked()?;
        let fault = {
            let mut shared = self.bus.shared.lock();
            let faults = shared.faults.entry(self.location).or_default();
            faults.delete_fault.take()
        };
        if let Some(fault) = fault {
            return Err(fault);
        }
        self.inner.delete(path)
    }

    fn busy(&self) -> bool {
        self.inner.busy()
    }

    fn close(&mut self) {
        self.inner.close();
    }
}
