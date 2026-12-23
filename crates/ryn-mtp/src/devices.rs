//! The connected MTP e-readers: a slot for each device on the bus, with its session and its
//! mirror. The core asks for the devices at each check for devices, as it lists the mounted
//! volumes: a device that connects gets a slot and a first refresh of its mirror, and the
//! slot of a device that leaves goes.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::{Mutex, RwLock};
use ryn_device::facts::Space;

use crate::mirror::{Mirror, WriteReport};
use crate::responder::{Limits, Responder};
use crate::{Bus, Maker, MtpError, Plugged};

/// What Readwyn can do with a connected device now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// The mirror holds the state of the device at its last refresh.
    Ready,
    /// The last call did not end within its time limit, or the device asked for a new
    /// session. "Try again" asks again.
    Busy,
    /// Another program holds the device (`MtpError::HeldByAnotherProgram`).
    HeldByAnotherProgram,
    /// The system does not let this user open the device (`MtpError::NoPermission`).
    NoPermission,
}

/// A connected device, for the list of the devices of the core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connected {
    pub maker: Maker,
    /// The folder of the mirror that the core finds as the volume of the device:
    /// `<app folder>/MTP devices/<place>/Kindle`.
    pub mount: PathBuf,
    /// The MTP device name, if the device gives one.
    pub model: Option<String>,
    pub state: State,
    /// The space of the storage of the device at the last refresh.
    pub space: Option<Space>,
    /// True if the device showed `system/` at the last refresh (a Kindle).
    pub system_shown: bool,
}

struct Inner {
    responder: Option<Box<dyn Responder>>,
    mirror: Mirror,
}

struct Slot {
    plugged: Plugged,
    maker: Maker,
    mount: PathBuf,
    /// The state, the model, and the space, read without the lock of `inner`: a check for
    /// devices never waits for a refresh or a write-back that runs.
    status: Mutex<(State, Option<String>, Option<Space>, bool)>,
    inner: Mutex<Inner>,
    /// True after "Eject": the device stays out of the list until it leaves the bus.
    ejected: std::sync::atomic::AtomicBool,
}

impl Slot {
    fn connected(&self) -> Connected {
        let (state, model, space, system_shown) = self.status.lock().clone();
        Connected {
            maker: self.maker,
            mount: self.mount.clone(),
            model,
            state,
            space,
            system_shown,
        }
    }

    fn set_state(&self, state: State) {
        self.status.lock().0 = state;
    }
}

/// The state that a fault leaves a device in.
fn state_of(error: &MtpError) -> Option<State> {
    match error {
        MtpError::Busy => Some(State::Busy),
        MtpError::HeldByAnotherProgram => Some(State::HeldByAnotherProgram),
        MtpError::NoPermission => Some(State::NoPermission),
        _ => None,
    }
}

/// The connected MTP e-readers. Without a bus ([`Devices::use_bus`]) there are none: the
/// app turns the USB bus on, and the tests give their virtual devices.
pub struct Devices {
    /// The folder of the mirrors: `<app folder>/MTP devices`.
    root: PathBuf,
    bus: RwLock<Option<Arc<dyn Bus>>>,
    slots: Mutex<Vec<Arc<Slot>>>,
}

impl Devices {
    pub fn new(root: PathBuf) -> Devices {
        Devices {
            root,
            bus: RwLock::new(None),
            slots: Mutex::new(Vec::new()),
        }
    }

    /// Uses the bus `bus` from now on.
    pub fn use_bus(&self, bus: Arc<dyn Bus>) {
        *self.bus.write() = Some(bus);
    }

    /// True if this process has a bus: it holds the sessions with the devices. The process
    /// of a background server has none, and reads a mirror as a folder.
    pub fn has_bus(&self) -> bool {
        self.bus.read().is_some()
    }

    /// The folder of the mirrors.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The connected devices. A device that connected since the last check gets its slot,
    /// its session, and a first refresh of its mirror; the slot of a device that left goes.
    /// A device that another program holds, or that the system does not let this user
    /// open, gets a new try. A busy device whose late call ended is ready again, after a
    /// refresh if its mirror is stale ([`Mirror::stale`]).
    pub fn detect(&self) -> Vec<Connected> {
        let Some(bus) = self.bus.read().clone() else {
            return Vec::new();
        };
        let plugged = bus.plugged().unwrap_or_default();
        let new: Vec<Arc<Slot>> = {
            let mut slots = self.slots.lock();
            slots.retain(|slot| {
                let stays = plugged.iter().any(|p| *p == slot.plugged);
                if !stays
                    && let Some(mut inner) = slot.inner.try_lock()
                    && let Some(mut responder) = inner.responder.take()
                {
                    responder.close();
                }
                stays
            });
            let mut new = Vec::new();
            for device in &plugged {
                if slots.iter().any(|s| s.plugged == *device) {
                    continue;
                }
                let Some(maker) = Maker::of(device.usb) else {
                    continue;
                };
                let place = self.root.join(format!("{:016x}", device.location));
                let mirror = Mirror::open(&place, maker);
                let slot = Arc::new(Slot {
                    plugged: device.clone(),
                    maker,
                    mount: mirror.volume().to_owned(),
                    status: Mutex::new((State::Busy, device.product.clone(), None, false)),
                    inner: Mutex::new(Inner {
                        responder: None,
                        mirror,
                    }),
                    ejected: std::sync::atomic::AtomicBool::new(false),
                });
                slots.push(slot.clone());
                new.push(slot);
            }
            new
        };
        let slots: Vec<Arc<Slot>> = self.slots.lock().clone();
        for slot in slots {
            if slot.ejected.load(std::sync::atomic::Ordering::SeqCst) {
                continue;
            }
            let state = slot.status.lock().0;
            // A busy device without a session: its open failed, so the check opens it again
            // ("Try again").
            let no_session = slot
                .inner
                .try_lock()
                .is_some_and(|inner| inner.responder.is_none());
            let answers = || {
                let inner = slot.inner.try_lock()?;
                let ended = inner.responder.as_ref().is_some_and(|r| !r.busy());
                ended.then(|| inner.mirror.stale())
            };
            let retry = new.iter().any(|n| Arc::ptr_eq(n, &slot))
                || matches!(state, State::HeldByAnotherProgram | State::NoPermission)
                || (state == State::Busy && no_session);
            if retry {
                // A refresh that fails leaves its state on the slot.
                let _ = self.refresh_slot(&slot, bus.as_ref());
            } else if state == State::Busy
                && let Some(stale) = answers()
            {
                let fault = stale
                    .then(|| self.refresh_slot(&slot, bus.as_ref()).err())
                    .flatten();
                if fault.as_ref().and_then(state_of).is_none() {
                    slot.set_state(State::Ready);
                }
            }
        }
        self.known()
    }

    /// The connected devices as the last check found them, without a call to the bus.
    pub fn known(&self) -> Vec<Connected> {
        self.slots
            .lock()
            .iter()
            .filter(|s| !s.ejected.load(std::sync::atomic::Ordering::SeqCst))
            .map(|s| s.connected())
            .collect()
    }

    fn slot(&self, mount: &Path) -> Option<Arc<Slot>> {
        self.slots
            .lock()
            .iter()
            .find(|s| s.mount == mount && !s.ejected.load(std::sync::atomic::Ordering::SeqCst))
            .cloned()
    }

    /// The connected device whose mirror is at `mount`, as the last check found it.
    pub fn connected(&self, mount: &Path) -> Option<Connected> {
        self.slot(mount).map(|s| s.connected())
    }

    /// True if `mount` is in the folder of the mirrors: the folder of a device that is
    /// connected, or the mirror of a device that left.
    pub fn is_mirror(&self, mount: &Path) -> bool {
        mount.starts_with(&self.root)
    }

    /// Brings the mirror of the device at `mount` to the state of the device: before each
    /// call of the core that reads the device.
    pub fn refresh(&self, mount: &Path) -> Result<(), MtpError> {
        let slot = self.slot(mount).ok_or(MtpError::Gone)?;
        let bus = self.bus.read().clone().ok_or(MtpError::Gone)?;
        self.refresh_slot(&slot, bus.as_ref())
    }

    /// True if the last refresh of the mirror at `mount` failed ([`Mirror::stale`]).
    pub fn stale(&self, mount: &Path) -> bool {
        self.slot(mount)
            .is_some_and(|slot| slot.inner.lock().mirror.stale())
    }

    /// After a call that the device at `mount` did not take: brings its mirror back to the
    /// state of the device, now or, for a busy device, at the check that finds it ready
    /// ([`Devices::detect`]).
    pub fn undo(&self, mount: &Path) {
        let Some(slot) = self.slot(mount) else {
            return;
        };
        slot.inner.lock().mirror.drop_changes();
        if slot.connected().state == State::Ready {
            let _ = self.refresh(mount);
        }
    }

    /// Opens the session `responder` if there is none.
    fn session<'i>(
        &self,
        slot: &Slot,
        responder: &'i mut Option<Box<dyn Responder>>,
        bus: &dyn Bus,
    ) -> Result<&'i mut Box<dyn Responder>, MtpError> {
        if responder.is_none() {
            let mut opened = bus.open(&slot.plugged, Limits::default())?;
            let model = opened.model().or_else(|| slot.plugged.product.clone());
            slot.status.lock().1 = model;
            *responder = Some(opened);
        }
        responder.as_mut().ok_or(MtpError::Gone)
    }

    fn refresh_slot(&self, slot: &Slot, bus: &dyn Bus) -> Result<(), MtpError> {
        let mut inner = slot.inner.lock();
        let result = (|| {
            let inner = &mut *inner;
            let responder = self.session(slot, &mut inner.responder, bus)?;
            // A fault that ends the session stops the refresh; a device that does not give
            // its space keeps the last one.
            let space = match responder.space() {
                Ok(space) => Some(space),
                Err(error) if error.ends_session() => return Err(error),
                Err(_) => slot.status.lock().2,
            };
            inner.mirror.refresh(responder.as_mut())?;
            let mut status = slot.status.lock();
            status.2 = space;
            status.3 = inner.mirror.system_shown();
            Ok(())
        })();
        self.settle(slot, &mut inner, &result);
        result
    }

    /// The state that `result` leaves the slot in. A fault that ends the session drops it:
    /// the next call opens a new session.
    fn settle<T>(&self, slot: &Slot, inner: &mut Inner, result: &Result<T, MtpError>) {
        match result {
            Ok(_) => slot.set_state(State::Ready),
            Err(error) => {
                if let Some(state) = state_of(error) {
                    slot.set_state(state);
                }
                // A late call keeps its thread: the session stays, and the next call waits
                // for it. A session that another program took, or that the system refused,
                // is no session.
                if matches!(
                    error,
                    MtpError::Gone | MtpError::HeldByAnotherProgram | MtpError::NoPermission
                ) {
                    inner.responder = None;
                }
            }
        }
    }

    /// Writes each change of the mirror of the device at `mount` to the device: after each
    /// call of the core that writes. `backups` is the folder `kobo-backups` of the app.
    pub fn write_back(&self, mount: &Path, backups: &Path) -> Result<WriteReport, MtpError> {
        let slot = self.slot(mount).ok_or(MtpError::Gone)?;
        let bus = self.bus.read().clone().ok_or(MtpError::Gone)?;
        let _writing = ryn_device::facts::begin_write(mount);
        let mut inner = slot.inner.lock();
        let result = (|| {
            let inner = &mut *inner;
            let responder = self.session(&slot, &mut inner.responder, bus.as_ref())?;
            let report = inner.mirror.write_back(responder.as_mut(), backups)?;
            if let Ok(space) = responder.space() {
                slot.status.lock().2 = Some(space);
            }
            Ok(report)
        })();
        self.settle(&slot, &mut inner, &result);
        result
    }

    /// The size on the device of the file `path` of the device at `mount`, and true if its
    /// mirror holds only a part of the file.
    pub fn file_size(&self, mount: &Path, path: &str) -> Option<(u64, bool)> {
        let slot = self.slot(mount)?;
        let inner = slot.inner.lock();
        Some((inner.mirror.size(path)?, inner.mirror.partial(path)))
    }

    /// The whole file `path` of the device at `mount`, for the import of a book: the mirror
    /// holds only a part of a book. The read holds at most the size that the last refresh
    /// gave.
    pub fn read_file(&self, mount: &Path, path: &str) -> Result<Vec<u8>, MtpError> {
        let slot = self.slot(mount).ok_or(MtpError::Gone)?;
        let bus = self.bus.read().clone().ok_or(MtpError::Gone)?;
        let mut inner = slot.inner.lock();
        let result = (|| {
            let inner = &mut *inner;
            let size = inner
                .mirror
                .size(path)
                .ok_or_else(|| MtpError::NotFound(path.to_owned()))?;
            let responder = self.session(&slot, &mut inner.responder, bus.as_ref())?;
            responder.read(path, size)
        })();
        self.settle(&slot, &mut inner, &result);
        result
    }

    /// "Eject": closes the session of the device at `mount`. The device stays out of the list
    /// until it leaves the bus.
    pub fn eject(&self, mount: &Path) -> Result<(), MtpError> {
        let slot = self.slot(mount).ok_or(MtpError::Gone)?;
        let mut inner = slot.inner.lock();
        if let Some(mut responder) = inner.responder.take() {
            responder.close();
        }
        slot.ejected
            .store(true, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
}
