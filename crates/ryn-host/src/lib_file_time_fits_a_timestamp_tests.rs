//! A file time past the range of a [`Timestamp`] has no timestamp: it does not wrap to
//! another time.

use std::time::{Duration, UNIX_EPOCH};

use super::*;

#[test]
fn a_file_time_in_the_range_keeps_its_milliseconds() {
    let time = UNIX_EPOCH + Duration::from_millis(1_700_000_000_123);
    assert_eq!(timestamp(time), Some(Timestamp(1_700_000_000_123)));
}

#[test]
#[cfg_attr(
    windows,
    ignore = "the time of a file on Windows ends in the year 30828, inside the range"
)]
fn a_file_time_past_the_range_has_no_timestamp() {
    let time = UNIX_EPOCH
        .checked_add(Duration::from_secs(1u64 << 62))
        .expect("a time of the system 2^62 seconds after 1970");
    assert_eq!(timestamp(time), None);
}
