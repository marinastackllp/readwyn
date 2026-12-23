use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use parking_lot::{ArcReentrantMutexGuard, Mutex, RawMutex, RawThreadId, ReentrantMutex, RwLock};
use ryn_device::facts::Space;

use crate::mirror::{Mirror, WriteReport};
use crate::responder::{Limits, Responder};
use crate::{Bus, Maker, MtpError, Plugged};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Ready,
    Busy,
    HeldByAnotherProgram,
    NoPermission,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connected {
    pub maker: Maker,
    pub mount: PathBuf,
    pub model: Option<String>,
    pub state: State,
    pub space: Option<Space>,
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
    /// Outside the lock of `inner`: a check for devices never waits for a refresh or a write-back.
    status: Mutex<(State, Option<String>, Option<Space>, bool)>,
    inner: Mutex<Inner>,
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

fn state_of(error: &MtpError) -> Option<State> {
    match error {
        MtpError::Busy => Some(State::Busy),
        MtpError::HeldByAnotherProgram => Some(State::HeldByAnotherProgram),
        MtpError::NoPermission => Some(State::NoPermission),
        _ => None,
    }
}

pub type WriteTurn = ArcReentrantMutexGuard<RawMutex, RawThreadId, ()>;

pub struct Devices {
    root: PathBuf,
    bus: RwLock<Option<Arc<dyn Bus>>>,
    slots: Mutex<Vec<Arc<Slot>>>,
    /// By mirror and not by slot: a device that connects again during a write gets a new slot.
    write_turns: Mutex<HashMap<PathBuf, Arc<ReentrantMutex<()>>>>,
}

impl Devices {
    pub fn new(root: PathBuf) -> Devices {
        Devices {
            root,
            bus: RwLock::new(None),
            slots: Mutex::new(Vec::new()),
            write_turns: Mutex::new(HashMap::new()),
        }
    }

    pub fn use_bus(&self, bus: Arc<dyn Bus>) {
        *self.bus.write() = Some(bus);
    }

    pub fn has_bus(&self) -> bool {
        self.bus.read().is_some()
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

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
            if slot.ejected.load(std::sync::atomic::Ordering::SeqCst)
                || self.another_call_writes(&slot.mount)
            {
                continue;
            }
            let state = slot.status.lock().0;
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

    pub fn connected(&self, mount: &Path) -> Option<Connected> {
        self.slot(mount).map(|s| s.connected())
    }

    pub fn is_mirror(&self, mount: &Path) -> bool {
        mount.starts_with(&self.root)
    }

    /// The turn of a call that writes to the mirror at `mount`, from its refresh to the end
    /// of its write-back. Another writing call waits for it. A refresh of another call does
    /// nothing in the meantime: it would take a change that is not on the device yet for a
    /// change to undo. One thread can take the turn more than once.
    #[must_use = "the turn ends when the guard drops"]
    pub fn write_turn(&self, mount: &Path) -> WriteTurn {
        let turn = self
            .write_turns
            .lock()
            .entry(mount.to_owned())
            .or_default()
            .clone();
        let held = turn.lock_arc();
        // A refresh that began before the turn ends first.
        if let Some(slot) = self.slot(mount) {
            drop(slot.inner.lock());
        }
        held
    }

    fn another_call_writes(&self, mount: &Path) -> bool {
        self.write_turns
            .lock()
            .get(mount)
            .is_some_and(|turn| turn.is_locked() && !turn.is_owned_by_current_thread())
    }

    /// Brings the mirror of the device at `mount` to the state of the device: before each
    /// call of the core that reads the device. Nothing while another call writes to the
    /// mirror ([`Devices::write_turn`]).
    pub fn refresh(&self, mount: &Path) -> Result<(), MtpError> {
        let slot = self.slot(mount).ok_or(MtpError::Gone)?;
        let bus = self.bus.read().clone().ok_or(MtpError::Gone)?;
        self.refresh_slot(&slot, bus.as_ref())
    }

    pub fn stale(&self, mount: &Path) -> bool {
        self.slot(mount)
            .is_some_and(|slot| slot.inner.lock().mirror.stale())
    }

    pub fn undo(&self, mount: &Path) {
        let Some(slot) = self.slot(mount) else {
            return;
        };
        slot.inner.lock().mirror.drop_changes();
        if slot.connected().state == State::Ready {
            let _ = self.refresh(mount);
        }
    }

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
        if self.another_call_writes(&slot.mount) {
            return Ok(());
        }
        let result = (|| {
            let inner = &mut *inner;
            let responder = self.session(slot, &mut inner.responder, bus)?;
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

    fn settle<T>(&self, slot: &Slot, inner: &mut Inner, result: &Result<T, MtpError>) {
        match result {
            Ok(_) => slot.set_state(State::Ready),
            Err(error) => {
                if let Some(state) = state_of(error) {
                    slot.set_state(state);
                }
                // Not for `Busy`: a late call keeps its thread, and the next call waits for it.
                if matches!(
                    error,
                    MtpError::Gone | MtpError::HeldByAnotherProgram | MtpError::NoPermission
                ) {
                    inner.responder = None;
                }
            }
        }
    }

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

    pub fn file_size(&self, mount: &Path, path: &str) -> Option<(u64, bool)> {
        let slot = self.slot(mount)?;
        let inner = slot.inner.lock();
        Some((inner.mirror.size(path)?, inner.mirror.partial(path)))
    }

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
