use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use parking_lot::Mutex;
use ryn_device::facts::{Space, begin_write};
use ryn_mtp::{Bus, KINDLE, Limits, MtpError, Plugged, Responder};

use crate::DeviceSync;
use crate::test_host::TestDeviceSyncHost;

const WAIT: Duration = Duration::from_secs(10);

#[test]
fn a_device_ejects_after_a_write_of_more_than_30_seconds() {
    let dir = tempfile::tempdir().unwrap();
    let mut host = ryn_host::TestHost::new();
    host.paths.mount_roots = vec![dir.path().join("Volumes")];
    let kobo = host.paths.mount_roots[0].join("KOBOeReader");
    ryn_fixtures::kobo::write_device(&kobo, &[]);
    let host = TestDeviceSyncHost::new(host);
    let core = DeviceSync::new(&host);
    let ejects = Arc::new(Mutex::new(0));
    let counted = ejects.clone();
    core.set_ejector(Box::new(move |_, _| {
        *counted.lock() += 1;
        Ok(())
    }));

    let write = begin_write(&kobo);
    std::thread::scope(|scope| {
        let write = write;
        let (ended, end) = mpsc::channel();
        let (core, kobo) = (&core, &kobo);
        scope.spawn(move || {
            let _ = ended.send(core.eject(kobo));
        });
        assert_eq!(
            end.recv_timeout(Duration::from_secs(31)),
            Err(RecvTimeoutError::Timeout),
            "the eject waits while the write goes on"
        );
        assert_eq!(*ejects.lock(), 0);
        drop(write);
        end.recv_timeout(WAIT)
            .expect("the write ended, and the eject goes on")
            .unwrap();
    });
    assert_eq!(*ejects.lock(), 1);
}

struct LateBus {
    closes: Mutex<Option<LateKindle>>,
}

impl Bus for LateBus {
    fn plugged(&self) -> Result<Vec<Plugged>, MtpError> {
        Ok(vec![Plugged {
            usb: KINDLE,
            location: 7,
            product: None,
        }])
    }

    fn open(&self, _: &Plugged, _: Limits) -> Result<Box<dyn Responder>, MtpError> {
        let kindle = self.closes.lock().take().ok_or(MtpError::Gone)?;
        Ok(Box::new(kindle))
    }
}

struct LateKindle {
    closes: u32,
    asked: mpsc::Sender<()>,
    write_ends: mpsc::Receiver<()>,
}

impl Responder for LateKindle {
    fn model(&mut self) -> Option<String> {
        None
    }
    fn space(&mut self) -> Result<Space, MtpError> {
        Err(MtpError::Busy)
    }
    fn list(&mut self, _: &str) -> Result<Vec<ryn_mtp::Entry>, MtpError> {
        Err(MtpError::Busy)
    }
    fn forget(&mut self) {}
    fn read(&mut self, _: &str, _: u64) -> Result<Vec<u8>, MtpError> {
        Err(MtpError::Busy)
    }
    fn read_range(&mut self, _: &str, _: u64, _: u32) -> Result<Vec<u8>, MtpError> {
        Err(MtpError::Busy)
    }
    fn reads_parts(&self) -> bool {
        false
    }
    fn write(&mut self, _: &str, _: Vec<u8>, _: Option<i64>) -> Result<(), MtpError> {
        Err(MtpError::Busy)
    }
    fn delete(&mut self, _: &str) -> Result<(), MtpError> {
        Err(MtpError::Busy)
    }
    fn busy(&self) -> bool {
        true
    }
    fn close(&mut self) -> Result<(), MtpError> {
        self.closes += 1;
        if self.closes < 3 {
            return Err(MtpError::Busy);
        }
        let _ = self.asked.send(());
        let _ = self.write_ends.recv_timeout(WAIT);
        Ok(())
    }
}

#[test]
fn an_mtp_device_ejects_after_a_write_past_its_time_limit() {
    let host = TestDeviceSyncHost::new(ryn_host::TestHost::new());
    let core = DeviceSync::new(&host);
    let (asked, waits) = mpsc::channel();
    let (write_ends, gate) = mpsc::channel();
    core.use_mtp_bus(Arc::new(LateBus {
        closes: Mutex::new(Some(LateKindle {
            closes: 0,
            asked,
            write_ends: gate,
        })),
    }));
    core.mtp_detect();
    let kindle = core.mtp_blocked().remove(0);
    assert!(!kindle.writing);
    let mount: &Path = &kindle.mount_point;

    std::thread::scope(|scope| {
        let write_ends = write_ends;
        let core = &core;
        let eject = scope.spawn(move || core.eject(mount));
        waits
            .recv_timeout(WAIT)
            .expect("the eject asks again while the Kindle writes");
        assert!(core.mtp_blocked()[0].writing);
        drop(write_ends);
        eject.join().unwrap().unwrap();
    });
    assert_eq!(core.mtp_blocked(), []);
    assert!(!ryn_device::facts::is_writing(mount));
}
