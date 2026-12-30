//! The audiobook that the user asked for last, for all processes: a record beside the lock of the
//! audiobook. A run that waits does not start if the record names a newer request.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use ryn_host::shared_work::SharedWork;
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
struct Record {
    /// The number of the last creation, stop, or removal. A request with a lower number came late.
    last: u64,
    run: Option<u64>,
}

/// The record only helps: without it, each request still works, and only the other processes do not
/// see its order.
pub(crate) struct Wanted {
    file: PathBuf,
}

impl Wanted {
    pub fn of(work: &SharedWork) -> Wanted {
        Wanted {
            file: work.lock().with_extension("wanted"),
        }
    }

    fn read(&self) -> Option<Record> {
        serde_json::from_slice(&fs::read(&self.file).ok()?).ok()
    }

    /// The time keeps the order of the numbers if the record is lost.
    pub fn next(&self) -> u64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let now = u64::try_from(now.as_nanos()).unwrap_or(u64::MAX);
        let last = self.read().unwrap_or_default().last;
        last.saturating_add(1).max(now)
    }

    /// `false` for a late request. The read is here, directly before the write: a process can sleep
    /// between its other steps, and a newer request can come in that time.
    pub fn apply(&self, number: u64, run: Option<u64>) -> bool {
        if !self.is_last(number) {
            return false;
        }
        let record = Record { last: number, run };
        let written = fs::create_dir_all(self.file.parent().unwrap_or(&self.file))
            .and_then(|()| Ok(serde_json::to_vec(&record)?))
            .and_then(|json| ryn_api::fs_temp::replace_without_sync(&self.file, &json));
        if let Err(error) = written {
            log::warn!("the record of an audiobook: {error}");
        }
        true
    }

    pub fn is_last(&self, number: u64) -> bool {
        self.read().is_none_or(|record| record.last <= number)
    }

    /// `true` also if the record is lost or older than the run: a write can fail, and macOS can
    /// delete the folder of the caches.
    pub fn names(&self, run: u64) -> bool {
        self.read()
            .is_none_or(|record| record.run == Some(run) || record.last < run)
    }

    pub fn has_run_after(&self, number: u64) -> bool {
        self.read().is_some_and(|record| record.run > Some(number))
    }
}
