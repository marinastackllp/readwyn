//! The audiobook that the user asked for last, for all processes: a record beside the lock of the
//! audiobook. A run whose number the record does not name ends.

use std::fs::{self, File, OpenOptions};
use std::path::PathBuf;

use ryn_api::ApiResult;
use ryn_host::shared_work::SharedWork;
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Record {
    pub issued: u64,
    /// The number of the last creation, stop, or removal. A request with a lower number came late.
    pub last: u64,
    pub run: Option<Run>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Run {
    pub number: u64,
    pub voice: String,
}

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

    /// Without the lock, only the order of two processes at the same moment is not sure.
    pub fn turn(&self) -> Turn {
        let folder = self.file.parent().unwrap_or(&self.file);
        let lock = fs::create_dir_all(folder).and_then(|()| {
            let file = OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(self.file.with_extension("turn"))?;
            file.lock()?;
            Ok(file)
        });
        Turn {
            _lock: lock
                .inspect_err(|error| log::warn!("the turn of an audiobook: {error}"))
                .ok(),
        }
    }

    pub fn read(&self) -> Option<Record> {
        serde_json::from_slice(&fs::read(&self.file).ok()?).ok()
    }

    pub fn write(&self, record: &Record) -> ApiResult<()> {
        serde_json::to_vec(record)
            .map_err(std::io::Error::other)
            .and_then(|json| ryn_api::fs_temp::replace_without_sync(&self.file, &json))
            .map_err(|error| ryn_api::fault::io_error(&self.file, &error))
    }

    pub fn issue(&self) -> ApiResult<u64> {
        let _turn = self.turn();
        let mut record = self.read().unwrap_or_default();
        record.issued += 1;
        self.write(&record)?;
        Ok(record.issued)
    }

    /// macOS can delete the folder of the caches during a run: the run then goes on.
    pub fn names(&self, number: u64) -> bool {
        self.read()
            .is_none_or(|record| record.run.is_some_and(|run| run.number == number))
    }

    pub fn end(&self) -> u64 {
        let Some(mut record) = self.read() else {
            return 0;
        };
        record.issued += 1;
        record.last = record.issued;
        record.run = None;
        if let Err(error) = self.write(&record) {
            log::warn!("the end of an audiobook: {}", error.message);
        }
        record.last
    }
}
