use ryn_api::{Day, Timestamp};

pub trait Zone {
    /// In seconds east of UTC, at `utc` seconds since the epoch.
    fn offset(&self, utc: i64) -> i64;

    /// `None` also if the zone does not know its changes.
    fn next_change(&self, _utc: i64) -> Option<i64> {
        None
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Fixed(pub i64);

impl Zone for Fixed {
    fn offset(&self, _utc: i64) -> i64 {
        self.0
    }
}

#[cfg(target_os = "macos")]
type Changes = Vec<(i64, i64)>;

#[cfg(target_os = "macos")]
const KEPT_FROM: i64 = 0;
#[cfg(target_os = "macos")]
const KEPT_TO: i64 = 4_102_444_800;

/// It keeps the offsets of a whole span: an offset is then a search in a short list, not a call to
/// macOS.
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

#[cfg(not(target_os = "macos"))]
pub struct Named {
    zone: jiff::tz::TimeZone,
    name: String,
}

#[cfg(not(target_os = "macos"))]
impl Named {
    pub fn new(name: &str) -> Option<Named> {
        // Windows gives old names such as "Asia/Calcutta", and `tzdata` of Debian leaves them out.
        let zone = jiff::tz::TimeZone::get(name)
            .or_else(|_| jiff::tz::TimeZoneDatabase::bundled().get(name))
            .ok()?;
        Some(Named {
            zone,
            name: name.to_owned(),
        })
    }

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
        // A transition can change only the abbreviation.
        self.zone
            .following(at)
            .find(|transition| transition.offset() != now)
            .map(|transition| transition.timestamp().as_second())
    }
}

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

pub fn local_seconds(zone: &dyn Zone, utc: i64) -> i64 {
    utc + zone.offset(utc)
}

pub fn day_of(zone: &dyn Zone, at: Timestamp) -> Day {
    let utc = at.0.div_euclid(1000);
    Day::from_epoch_days(local_seconds(zone, utc).div_euclid(86_400))
}

/// Midnight UTC is a date without a time (calibre, Goodreads, and a Kobo give dates): it keeps its
/// UTC date in every zone.
pub fn read_day(zone: &dyn Zone, at: Timestamp) -> Day {
    if at.0.rem_euclid(86_400_000) == 0 {
        Day::from_epoch_days(at.0.div_euclid(86_400_000))
    } else {
        day_of(zone, at)
    }
}

/// In UTC seconds.
pub fn day_start(zone: &dyn Zone, day: Day) -> i64 {
    let naive = day.days_from_epoch() * 86_400;
    let first = naive - zone.offset(naive);
    naive - zone.offset(first)
}

#[cfg(test)]
#[path = "zone_tests.rs"]
mod tests;

#[cfg(all(test, target_os = "linux"))]
#[path = "zone_of_another_computer_tests.rs"]
mod of_another_computer_tests;
