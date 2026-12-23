use std::fmt;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// A point in time, in milliseconds since the Unix epoch, UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(pub i64);

impl Timestamp {
    pub fn now() -> Timestamp {
        let now = OffsetDateTime::now_utc();
        Timestamp((now.unix_timestamp_nanos() / 1_000_000) as i64)
    }

    pub fn from_seconds(seconds: i64) -> Timestamp {
        Timestamp(seconds * 1000)
    }

    pub fn millis(self) -> i64 {
        self.0
    }

    pub fn to_datetime(self) -> OffsetDateTime {
        OffsetDateTime::from_unix_timestamp_nanos(self.0 as i128 * 1_000_000)
            .unwrap_or(OffsetDateTime::UNIX_EPOCH)
    }

    pub fn from_datetime(datetime: OffsetDateTime) -> Timestamp {
        Timestamp((datetime.unix_timestamp_nanos() / 1_000_000) as i64)
    }

    /// The UTC date as `YYYY-MM-DD`.
    pub fn date_string(self) -> String {
        let date = self.to_datetime().date();
        format!(
            "{:04}-{:02}-{:02}",
            date.year(),
            u8::from(date.month()),
            date.day()
        )
    }

    /// Parses an RFC 3339 date and time, for example `2024-01-05T10:20:30Z`.
    pub fn parse_rfc3339(text: &str) -> Option<Timestamp> {
        OffsetDateTime::parse(text, &time::format_description::well_known::Rfc3339)
            .ok()
            .map(Timestamp::from_datetime)
    }

    pub fn to_rfc3339(self) -> String {
        self.to_datetime()
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap_or_default()
    }

    /// The date that a calibre user entered, as `YYYY-MM-DD`, of a published date that
    /// calibre keeps as this instant.
    ///
    /// calibre keeps the date of a book file as local midnight at the offset of the day
    /// when calibre ran, not of the date: in New York, 1 January 1965 is `05:00:00+00:00`
    /// in winter and `04:00:00+00:00` in summer. `calibredb set_metadata` sets UTC midnight.
    /// Another time gives the local date. `offset_at` gives the offset of the local zone
    /// from UTC in seconds east at a time in UTC seconds ([`local_offset`]).
    pub fn entered_date(self, offset_at: impl Fn(i64) -> i64) -> String {
        const DAY: i64 = 86_400;
        const FIRST_CALIBRE: i64 = 1_162_252_800; // 2006-10-31
        let utc = self.0.div_euclid(1000);
        let whole_second = self.0.rem_euclid(1000) == 0;
        if whole_second && utc.rem_euclid(DAY) == 0 {
            return self.date_string();
        }
        // Steps of 4 weeks find each offset that the zone had for a month or more.
        let midnight =
            std::iter::successors(Some(Timestamp::now().0 / 1000), |run| Some(run - 28 * DAY))
                .take_while(|run| whole_second && *run >= FIRST_CALIBRE)
                .map(|run| utc + offset_at(run))
                .find(|local| local.rem_euclid(DAY) == 0);
        Timestamp::from_seconds(midnight.unwrap_or_else(|| utc + offset_at(utc))).date_string()
    }
}

impl Timestamp {
    /// The day of this instant on this computer, in days since 1970-01-01: the day that Stats
    /// counts it on. `offset_at` gives the offset of the local zone from UTC in seconds east at a
    /// time in UTC seconds ([`local_offset`]). A time at exactly 00:00:00 UTC is a date without a
    /// time: its day is its UTC date in every zone. The other screens give the same day as Stats
    /// with this rule: the read history and the status menu of the book screen, the dates of the
    /// lists, and every other date of `ryn_view::format`.
    pub fn local_day(self, offset_at: impl Fn(i64) -> i64) -> i64 {
        const DAY: i64 = 86_400_000;
        if self.0.rem_euclid(DAY) == 0 {
            return self.0.div_euclid(DAY);
        }
        let utc = self.0.div_euclid(1000);
        utc.saturating_add(offset_at(utc)).div_euclid(86_400)
    }
}

/// The offset of the time zone of this computer (`TZ`, else the system zone) from UTC in
/// seconds east, at `utc` seconds since the epoch. 0 if the zone cannot tell.
pub fn local_offset(utc: i64) -> i64 {
    jiff::Timestamp::from_second(utc)
        .map(|at| i64::from(jiff::tz::TimeZone::system().to_offset(at).seconds()))
        .unwrap_or(0)
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_rfc3339())
    }
}

#[cfg(test)]
#[path = "time_fmt_tests.rs"]
mod tests;
