//! The time zone of the days of the stats, and the days of a time in it. A day starts at
//! midnight in the time zone of the computer that shows the stats. The system gives the
//! offset of each time, with daylight saving time. On macOS the zones come from Foundation;
//! on Linux they come from the time zone database of the system, `/usr/share/zoneinfo`; on
//! Windows they come from the database that jiff bundles.

use ryn_api::{Day, Timestamp};

/// A time zone: the offset from UTC at each time.
pub trait Zone {
    /// The offset from UTC in seconds east, at `utc` seconds since the epoch.
    fn offset(&self, utc: i64) -> i64;

    /// The first time after `utc` at which the offset changes, if the zone knows it.
    fn next_change(&self, _utc: i64) -> Option<i64> {
        None
    }
}

/// A zone with one offset all year.
#[derive(Debug, Clone, Copy)]
pub struct Fixed(pub i64);

impl Zone for Fixed {
    fn offset(&self, _utc: i64) -> i64 {
        self.0
    }
}

/// The changes of a zone from [`KEPT_FROM`] to [`KEPT_TO`]: each time from which an
/// offset holds, in order. The first entry holds from `KEPT_FROM`.
#[cfg(target_os = "macos")]
type Changes = Vec<(i64, i64)>;

/// 1 January 1970 and 1 January 2100, in UTC seconds.
#[cfg(target_os = "macos")]
const KEPT_FROM: i64 = 0;
#[cfg(target_os = "macos")]
const KEPT_TO: i64 = 4_102_444_800;

/// A zone of the time zone database of macOS, by its name, with its daylight saving time.
/// The offsets of a whole span are kept: an offset is a search in a short list, not a
/// call to macOS.
#[cfg(target_os = "macos")]
pub struct Named {
    zone: objc2::rc::Retained<objc2_foundation::NSTimeZone>,
    changes: std::sync::Arc<Changes>,
}

#[cfg(target_os = "macos")]
fn seconds_from_gmt(zone: &objc2_foundation::NSTimeZone, utc: i64) -> i64 {
    let date = objc2_foundation::NSDate::dateWithTimeIntervalSince1970(utc as f64);
    zone.secondsFromGMTForDate(&date) as i64
}

/// The changes of each zone that a count used, by name. The rules of a zone do not change
/// while the app runs.
#[cfg(target_os = "macos")]
static KNOWN_CHANGES: parking_lot::Mutex<
    Option<std::collections::HashMap<String, std::sync::Arc<Changes>>>,
> = parking_lot::Mutex::new(None);

#[cfg(target_os = "macos")]
fn changes_of(zone: &objc2_foundation::NSTimeZone) -> std::sync::Arc<Changes> {
    let name = zone.name().to_string();
    let mut known = KNOWN_CHANGES.lock();
    let known = known.get_or_insert_with(Default::default);
    if let Some(changes) = known.get(&name) {
        return changes.clone();
    }
    let mut changes = vec![(KEPT_FROM, seconds_from_gmt(zone, KEPT_FROM))];
    let mut at = KEPT_FROM;
    while at < KEPT_TO {
        let date = objc2_foundation::NSDate::dateWithTimeIntervalSince1970(at as f64);
        let Some(next) = zone.nextDaylightSavingTimeTransitionAfterDate(&date) else {
            break;
        };
        let next = next.timeIntervalSince1970().round() as i64;
        if next <= at {
            break;
        }
        at = next;
        let offset = seconds_from_gmt(zone, at);
        if changes.last().is_some_and(|&(_, o)| o != offset) {
            changes.push((at, offset));
        }
    }
    let changes = std::sync::Arc::new(changes);
    known.insert(name, changes.clone());
    changes
}

#[cfg(target_os = "macos")]
impl Named {
    pub fn new(name: &str) -> Option<Named> {
        let name = objc2_foundation::NSString::from_str(name);
        objc2_foundation::NSTimeZone::timeZoneWithName(&name).map(Named::of)
    }

    pub fn system() -> Named {
        objc2_foundation::NSTimeZone::resetSystemTimeZone();
        Named::of(objc2_foundation::NSTimeZone::systemTimeZone())
    }

    fn of(zone: objc2::rc::Retained<objc2_foundation::NSTimeZone>) -> Named {
        let changes = changes_of(&zone);
        Named { zone, changes }
    }

    pub fn name(&self) -> String {
        self.zone.name().to_string()
    }

    fn kept(utc: i64) -> bool {
        (KEPT_FROM..KEPT_TO).contains(&utc)
    }
}

#[cfg(target_os = "macos")]
impl Zone for Named {
    fn offset(&self, utc: i64) -> i64 {
        if !Named::kept(utc) {
            return seconds_from_gmt(&self.zone, utc);
        }
        let i = self.changes.partition_point(|&(from, _)| from <= utc);
        self.changes[i - 1].1
    }

    fn next_change(&self, utc: i64) -> Option<i64> {
        if !Named::kept(utc) {
            return None;
        }
        let i = self.changes.partition_point(|&(from, _)| from <= utc);
        self.changes.get(i).map(|&(from, _)| from)
    }
}

/// A zone of the time zone database (of the Linux system, or the one that jiff bundles on
/// Windows), by its name, with its daylight saving time. jiff gives each offset, so this
/// zone keeps no list of changes.
#[cfg(not(target_os = "macos"))]
pub struct Named {
    zone: jiff::tz::TimeZone,
    name: String,
}

#[cfg(not(target_os = "macos"))]
impl Named {
    pub fn new(name: &str) -> Option<Named> {
        let zone = jiff::tz::TimeZone::get(name).ok()?;
        Some(Named {
            zone,
            name: name.to_owned(),
        })
    }

    /// The time zone of this computer: `TZ`, else `/etc/localtime` on Linux, or the zone of
    /// Windows mapped to its IANA name. A zone without an
    /// IANA name is UTC by name; its offsets are still those of the system.
    pub fn system() -> Named {
        let zone = jiff::tz::TimeZone::system();
        let name = zone.iana_name().unwrap_or("UTC").to_owned();
        Named { zone, name }
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }
}

#[cfg(not(target_os = "macos"))]
impl Zone for Named {
    fn offset(&self, utc: i64) -> i64 {
        match jiff::Timestamp::from_second(utc) {
            Ok(at) => self.zone.to_offset(at).seconds() as i64,
            Err(_) => 0,
        }
    }

    fn next_change(&self, utc: i64) -> Option<i64> {
        let at = jiff::Timestamp::from_second(utc).ok()?;
        let now = self.zone.to_offset(at);
        // A transition can change only the abbreviation; the next change is the first
        // that changes the offset.
        self.zone
            .following(at)
            .find(|transition| transition.offset() != now)
            .map(|transition| transition.timestamp().as_second())
    }
}

/// The zone of `name`, or the zone of this computer for `None` or a name that the system
/// does not know.
pub fn zone(name: Option<&str>) -> Box<dyn Zone> {
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    {
        if let Some(named) = name.and_then(Named::new) {
            return Box::new(named);
        }
        Box::new(Named::system())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    {
        let _ = name;
        Box::new(Fixed(0))
    }
}

/// The name of the time zone of this computer, for a query to another computer.
pub fn local_zone_name() -> Option<String> {
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    {
        Some(Named::system().name())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    {
        None
    }
}

/// Seconds since the epoch, in local time: UTC seconds plus the offset.
pub fn local_seconds(zone: &dyn Zone, utc: i64) -> i64 {
    utc + zone.offset(utc)
}

pub fn day_of(zone: &dyn Zone, at: Timestamp) -> Day {
    let utc = at.0.div_euclid(1000);
    Day::from_epoch_days(local_seconds(zone, utc).div_euclid(86_400))
}

/// The day of a read's start or finish. A time at exactly midnight UTC is a date without a
/// time (calibre, Goodreads, and a Kobo give dates): it is its UTC date in every zone, so a
/// read of 1 January stays in its year west of UTC. Any other time counts on its local day.
pub fn read_day(zone: &dyn Zone, at: Timestamp) -> Day {
    if at.0.rem_euclid(86_400_000) == 0 {
        Day::from_epoch_days(at.0.div_euclid(86_400_000))
    } else {
        day_of(zone, at)
    }
}

/// The time of the start of `day` in `zone`, in UTC seconds.
pub fn day_start(zone: &dyn Zone, day: Day) -> i64 {
    let naive = day.days_from_epoch() * 86_400;
    let first = naive - zone.offset(naive);
    naive - zone.offset(first)
}

#[cfg(test)]
#[path = "zone_tests.rs"]
mod tests;
