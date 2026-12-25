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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rules {
    pub hidden: Vec<String>,
    pub blocked_extensions: Vec<String>,
}

impl Rules {
    pub fn new(hidden: &[&str], blocked_extensions: &[&str]) -> Rules {
        Rules {
            hidden: hidden.iter().map(|h| (*h).to_owned()).collect(),
            blocked_extensions: blocked_extensions.iter().map(|e| (*e).to_owned()).collect(),
        }
    }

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

#[derive(Debug, Clone)]
pub struct VirtualDevice {
    pub usb: UsbId,
    pub location: u64,
    /// Unique in the process: the hooks of `mtp-rs` find a device by it.
    pub serial: String,
    pub model: String,
    pub folder: PathBuf,
    pub rules: Rules,
    pub supports_rename: bool,
    pub send_delay: Duration,
    pub partial_reads: bool,
}

impl VirtualDevice {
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

#[derive(Debug, Default)]
struct Faults {
    held: bool,
    no_storage: bool,
    unplug_at_write: bool,
    delete_fault: Option<MtpError>,
    busy_opens: usize,
    list_fault: Option<(usize, MtpError)>,
}

#[derive(Default)]
struct Shared {
    devices: Vec<VirtualDevice>,
    faults: HashMap<u64, Faults>,
    opens: HashMap<u64, usize>,
}

#[derive(Default, Clone)]
pub struct VirtualBus {
    shared: Arc<Mutex<Shared>>,
}

impl VirtualBus {
    pub fn new() -> VirtualBus {
        VirtualBus::default()
    }

    pub fn plug(&self, device: VirtualDevice) {
        let mut shared = self.shared.lock();
        shared.devices.retain(|d| d.location != device.location);
        shared.devices.push(device);
    }

    pub fn unplug(&self, location: u64) {
        self.shared
            .lock()
            .devices
            .retain(|d| d.location != location);
    }

    pub fn hold(&self, location: u64, held: bool) {
        self.shared.lock().faults.entry(location).or_default().held = held;
    }

    pub fn hide_storage(&self, location: u64, hidden: bool) {
        self.shared
            .lock()
            .faults
            .entry(location)
            .or_default()
            .no_storage = hidden;
    }

    pub fn busy_at_open(&self, location: u64, opens: usize) {
        self.shared
            .lock()
            .faults
            .entry(location)
            .or_default()
            .busy_opens = opens;
    }

    pub fn unplug_at_next_write(&self, location: u64) {
        self.shared
            .lock()
            .faults
            .entry(location)
            .or_default()
            .unplug_at_write = true;
    }

    pub fn fail_next_delete(&self, location: u64, fault: MtpError) {
        self.shared
            .lock()
            .faults
            .entry(location)
            .or_default()
            .delete_fault = Some(fault);
    }

    pub fn fail_lists(&self, location: u64, lists: usize, fault: MtpError) {
        self.shared
            .lock()
            .faults
            .entry(location)
            .or_default()
            .list_fault = Some((lists, fault));
    }

    pub fn wedge(&self, location: u64) -> bool {
        let serial = self.serial(location);
        serial.is_some_and(|s| mtp_rs::virtual_device::force_operation_wedge(&s))
    }

    pub fn rescan(&self, location: u64) -> bool {
        let serial = self.serial(location);
        serial.is_some_and(|s| mtp_rs::virtual_device::rescan_virtual_device(&s).is_some())
    }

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
            if shared
                .faults
                .get(&plugged.location)
                .is_some_and(|f| f.no_storage)
            {
                crate::responder::user_storage(Vec::new())?;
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

struct BandResponder {
    inner: MtpResponder,
    rules: Rules,
    location: u64,
    bus: VirtualBus,
}

impl BandResponder {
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
        if let Some(faults) = self.bus.shared.lock().faults.get_mut(&self.location)
            && let Some((left, fault)) = &mut faults.list_fault
            && *left > 0
        {
            *left -= 1;
            return Err(fault.clone());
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

    fn close(&mut self) -> Result<(), MtpError> {
        self.inner.close()
    }
}
