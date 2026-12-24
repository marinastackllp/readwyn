use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use futures::FutureExt;
use parking_lot::Mutex;

use super::*;
use crate::testing::VirtualDevice;
use crate::{Bus, Devices, KINDLE, Plugged, State};

const SHORT: Limits = Limits {
    call: Duration::from_millis(50),
    per_mib: Duration::ZERO,
};

#[derive(Default)]
struct Stall {
    armed: bool,
    answers: Option<mpsc::Sender<()>>,
}

struct StallingBus {
    device: VirtualDevice,
    stall: Arc<Mutex<Stall>>,
}

impl Bus for StallingBus {
    fn plugged(&self) -> Result<Vec<Plugged>, MtpError> {
        Ok(vec![Plugged {
            usb: self.device.usb,
            location: self.device.location,
            product: None,
        }])
    }

    fn open(&self, _: &Plugged, limits: Limits) -> Result<Box<dyn Responder>, MtpError> {
        let config = self.device.config();
        let opener: Opener = Box::new(move || {
            mtp_rs::MtpDeviceBuilder::new()
                .open_virtual(config.clone())
                .boxed_local()
        });
        Ok(Box::new(Stalling {
            inner: MtpResponder::open(opener, limits)?,
            stall: self.stall.clone(),
        }))
    }
}

struct Stalling {
    inner: MtpResponder,
    stall: Arc<Mutex<Stall>>,
}

impl Stalling {
    fn stall_if_armed(&mut self) {
        let mut stall = self.stall.lock();
        if !std::mem::take(&mut stall.armed) {
            return;
        }
        let (answers, wait) = mpsc::channel();
        stall.answers = Some(answers);
        self.inner.limits = SHORT;
        let stalled = self.inner.worker.run(Duration::ZERO, move |_, _| {
            let _ = wait.recv();
            Ok(())
        });
        assert_eq!(stalled, Err(MtpError::Busy));
    }
}

impl Responder for Stalling {
    fn model(&mut self) -> Option<String> {
        self.inner.model()
    }
    fn space(&mut self) -> Result<Space, MtpError> {
        self.inner.space()
    }
    fn list(&mut self, folder: &str) -> Result<Vec<Entry>, MtpError> {
        self.inner.list(folder)
    }
    fn forget(&mut self) {
        self.inner.forget();
    }
    fn read(&mut self, path: &str, size: u64) -> Result<Vec<u8>, MtpError> {
        self.stall_if_armed();
        self.inner.read(path, size)
    }
    fn read_range(&mut self, path: &str, offset: u64, len: u32) -> Result<Vec<u8>, MtpError> {
        self.inner.read_range(path, offset, len)
    }
    fn reads_parts(&self) -> bool {
        self.inner.reads_parts()
    }
    fn write(&mut self, path: &str, bytes: Vec<u8>, modified: Option<i64>) -> Result<(), MtpError> {
        self.stall_if_armed();
        self.inner.write(path, bytes, modified)
    }
    fn delete(&mut self, path: &str) -> Result<(), MtpError> {
        self.inner.delete(path)
    }
    fn busy(&self) -> bool {
        self.inner.busy()
    }
    fn close(&mut self) -> Result<(), MtpError> {
        self.inner.close()
    }
}

fn connected(dir: &Path) -> (Devices, PathBuf, Arc<Mutex<Stall>>) {
    let device = dir.join("device");
    std::fs::create_dir_all(device.join("documents")).unwrap();
    std::fs::write(device.join("documents/My Clippings.txt"), b"a note").unwrap();
    let stall = Arc::new(Mutex::new(Stall::default()));
    let devices = Devices::new(dir.join("mirrors"));
    devices.use_bus(Arc::new(StallingBus {
        device: VirtualDevice::new(KINDLE, 7, "Kindle", device),
        stall: stall.clone(),
    }));
    let found = devices.detect();
    assert_eq!(found[0].state, State::Ready, "{found:?}");
    (devices, found[0].mount.clone(), stall)
}

#[test]
fn a_device_ejects_only_after_a_write_past_its_time_limit_ends() {
    let dir = tempfile::tempdir().unwrap();
    let (devices, mount, stall) = connected(dir.path());
    let sent = dir.path().join("device/documents/new.epub");
    std::fs::write(mount.join("documents/new.epub"), b"a new book").unwrap();
    stall.lock().armed = true;
    let written = devices.write_back(&mount, &dir.path().join("backups"));
    assert_eq!(written.unwrap_err(), MtpError::Busy);

    assert_eq!(devices.eject(&mount), Err(MtpError::Busy));
    assert!(!sent.exists(), "the device did not answer yet");
    assert!(
        devices.connected(&mount).is_some(),
        "the device stays in the list"
    );

    drop(stall.lock().answers.take());
    let end = Instant::now() + Duration::from_secs(20);
    while let Err(error) = devices.eject(&mount) {
        assert_eq!(error, MtpError::Busy);
        assert!(Instant::now() < end, "the write ended, but no eject works");
    }
    assert_eq!(std::fs::read(&sent).unwrap(), b"a new book");
    assert!(devices.connected(&mount).is_none());
}

#[test]
fn a_device_ejects_only_after_the_end_of_a_write_that_a_list_finishes() {
    let dir = tempfile::tempdir().unwrap();
    let documents = dir.path().join("documents");
    std::fs::create_dir(&documents).unwrap();
    let copy = documents.join(replace::new_name("new.azw3", b"a new book"));
    std::fs::write(&copy, b"a new book").unwrap();
    let mut device = VirtualDevice::new(KINDLE, 7, "Kindle", dir.path().to_owned());
    device.send_delay = Duration::from_secs(4);
    let bus = StallingBus {
        device,
        stall: Arc::default(),
    };
    let limits = Limits {
        call: Duration::from_secs(1),
        per_mib: Duration::ZERO,
    };
    let plugged = bus.plugged().unwrap().remove(0);
    let mut responder = bus.open(&plugged, limits).unwrap();
    assert_eq!(responder.list("documents"), Err(MtpError::Busy));
    assert_eq!(responder.close(), Err(MtpError::Busy));
    assert!(responder.busy(), "the device still writes the book");

    let end = Instant::now() + Duration::from_secs(20);
    while let Err(error) = responder.close() {
        assert_eq!(error, MtpError::Busy);
        assert!(Instant::now() < end, "the write ended, but no close works");
    }
    let book = std::fs::read(documents.join("new.azw3")).unwrap();
    assert_eq!(book, b"a new book");
    assert!(!copy.exists());
}

#[test]
fn a_device_that_hangs_in_a_read_ejects() {
    let dir = tempfile::tempdir().unwrap();
    let (devices, mount, stall) = connected(dir.path());
    stall.lock().armed = true;
    let read = devices.read_file(&mount, "documents/My Clippings.txt");
    assert_eq!(read.unwrap_err(), MtpError::Busy);
    assert_eq!(devices.eject(&mount), Ok(()));
    assert!(devices.connected(&mount).is_none());
}
