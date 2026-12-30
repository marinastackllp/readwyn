//! The audiobook that the user asked for last, for all processes: a record beside the lock of the
//! audiobook. A run whose number the record does not name ends.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ryn_host::shared_work::SharedWork;
use serde::{Deserialize, Serialize};

/// A turn takes a few milliseconds, so a longer wait is for a process that hangs.
const TURN_WAIT: Duration = Duration::from_secs(2);

const TURN_PAUSE: Duration = Duration::from_millis(5);

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Record {
    issued: u64,
    /// The number of the last creation, stop, or removal. A request with a lower number came late.
    pub last: u64,
    pub run: Option<u64>,
}

/// The record only helps: without it, each request still works, and only the other processes do not
/// see its order.
pub(crate) struct Wanted {
    file: PathBuf,
}

/// Take it before the lock of the jobs, and never wait for the lock of the audiobook while you hold
/// it: the run that holds that lock takes a turn too.
pub(crate) struct Turn {
    _lock: Option<File>,
}

impl Wanted {
    pub fn of(work: &SharedWork) -> Wanted {
        Wanted {
            file: work.lock().with_extension("wanted"),
        }
    }

    pub fn turn(&self) -> Turn {
        Turn {
            _lock: self
                .lock()
                .inspect_err(|error| log::warn!("the turn of an audiobook: {error}"))
                .ok(),
        }
    }

    fn lock(&self) -> io::Result<File> {
        fs::create_dir_all(self.file.parent().unwrap_or(&self.file))?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.file.with_extension("turn"))?;
        let end = Instant::now() + TURN_WAIT;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(file),
                Err(TryLockError::WouldBlock) if Instant::now() < end => {
                    std::thread::sleep(TURN_PAUSE);
                }
                Err(error) => return Err(error.into()),
            }
        }
    }

    pub fn read(&self) -> Option<Record> {
        serde_json::from_slice(&fs::read(&self.file).ok()?).ok()
    }

    fn write(&self, record: &Record) {
        let written = serde_json::to_vec(record)
            .map_err(io::Error::other)
            .and_then(|json| ryn_api::fs_temp::replace_without_sync(&self.file, &json));
        if let Err(error) = written {
            log::warn!("the record of an audiobook: {error}");
        }
    }

    pub fn issue(&self) -> u64 {
        let _turn = self.turn();
        let mut record = self.read().unwrap_or_default();
        record.issued = record.next();
        self.write(&record);
        record.issued
    }

    pub fn apply(&self, number: u64, run: Option<u64>) {
        let issued = self.read().unwrap_or_default().issued.max(number);
        self.write(&Record {
            issued,
            last: number,
            run,
        });
    }

    pub fn end(&self) -> u64 {
        let number = self.read().unwrap_or_default().next();
        self.apply(number, None);
        number
    }

    /// `true` also if the record is lost or older than the run: a write can fail, and macOS can
    /// delete the folder of the caches.
    pub fn names(&self, run: u64) -> bool {
        self.read()
            .is_none_or(|record| record.run == Some(run) || record.last < run)
    }
}

impl Record {
    /// The time keeps the order of the numbers if the record is lost.
    fn next(&self) -> u64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let now = u64::try_from(now.as_nanos()).unwrap_or(u64::MAX);
        self.issued.max(self.last).saturating_add(1).max(now)
    }
}
