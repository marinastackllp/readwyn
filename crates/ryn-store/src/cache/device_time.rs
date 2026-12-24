use rusqlite::{Connection, OptionalExtension, params};
use ryn_api::Timestamp;

use super::{MAX_SECONDS, ReadingState, clamp_u64};

/// The time read on one e-reader. The time without a `device` can be the time of any of them, so it
/// counts only if no e-reader gave its own time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceTime {
    pub device: Option<String>,
    pub seconds: u64,
    pub at: Timestamp,
}

impl DeviceTime {
    pub fn total(times: &[DeviceTime]) -> u64 {
        let sum = |with_device: bool| {
            times
                .iter()
                .filter(|t| t.device.is_some() == with_device)
                .map(|t| t.seconds)
                .reduce(u64::saturating_add)
        };
        sum(true).or_else(|| sum(false)).unwrap_or(0)
    }

    pub fn put(times: &mut Vec<DeviceTime>, time: DeviceTime) {
        match times.iter_mut().find(|t| t.device == time.device) {
            Some(found) => *found = time,
            None => times.push(time),
        }
    }
}

impl ReadingState {
    pub fn time_on(&self, device: &str) -> Option<&DeviceTime> {
        let of = |key: Option<&str>| self.device_time.iter().find(|t| t.device.as_deref() == key);
        of(Some(device))
            .or_else(|| of(None).filter(|_| self.device_time.iter().all(|t| t.device.is_none())))
    }

    pub fn time_spent_with(&self, time: DeviceTime) -> u64 {
        let mut times = self.device_time.clone();
        DeviceTime::put(&mut times, time);
        time_read(self.time_in_reader, &times)
    }
}

/// An overflow of the sum would store a REAL, which the reads of the column refuse.
fn time_read(in_reader: u64, on_devices: &[DeviceTime]) -> u64 {
    in_reader
        .saturating_add(DeviceTime::total(on_devices))
        .min(MAX_SECONDS)
}

pub(super) fn device_times(conn: &Connection, book: i64) -> rusqlite::Result<Vec<DeviceTime>> {
    conn.prepare_cached(
        "SELECT device, seconds, at FROM device_time WHERE book = ?1 ORDER BY device",
    )?
    .query_map([book], |r| {
        Ok(DeviceTime {
            device: Some(r.get::<_, String>(0)?).filter(|d| !d.is_empty()),
            seconds: clamp_u64(r.get(1)?),
            at: Timestamp(r.get(2)?),
        })
    })?
    .collect()
}

pub(super) fn set_time_spent(tx: &Connection, book: i64) -> rusqlite::Result<()> {
    let in_reader: Option<i64> = tx
        .prepare_cached("SELECT time_in_reader FROM books WHERE id = ?1")?
        .query_row([book], |r| r.get(0))
        .optional()?;
    let Some(in_reader) = in_reader else {
        return Ok(());
    };
    let total = time_read(clamp_u64(in_reader), &device_times(tx, book)?);
    tx.prepare_cached("UPDATE books SET time_spent = ?2 WHERE id = ?1")?
        .execute(params![book, total as i64])?;
    Ok(())
}
