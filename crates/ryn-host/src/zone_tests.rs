use super::*;

fn at(s: &str) -> Timestamp {
    Timestamp::parse_rfc3339(s).unwrap()
}

#[test]
fn a_day_starts_at_local_midnight() {
    let berlin = Fixed(2 * 3600);
    assert_eq!(
        day_of(&berlin, at("2026-10-21T21:59:59Z")),
        Day::new(2026, 10, 21)
    );
    assert_eq!(
        day_of(&berlin, at("2026-10-21T22:00:00Z")),
        Day::new(2026, 10, 22)
    );
    let new_york = Fixed(-4 * 3600);
    assert_eq!(
        day_of(&new_york, at("2026-10-22T03:59:59Z")),
        Day::new(2026, 10, 21)
    );
    assert_eq!(
        day_start(&berlin, Day::new(2026, 10, 22)),
        at("2026-10-21T22:00:00Z").0 / 1000
    );
}

#[test]
fn a_date_without_a_time_keeps_its_date() {
    let new_york = Fixed(-5 * 3600);
    assert_eq!(
        read_day(&new_york, at("2026-01-01T00:00:00Z")),
        Day::new(2026, 1, 1)
    );
    assert_eq!(
        read_day(&new_york, at("2026-01-01T00:00:01Z")),
        Day::new(2025, 12, 31)
    );
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn named_zones_have_daylight_saving_time() {
    let berlin = Named::new("Europe/Berlin").unwrap();
    assert_eq!(berlin.offset(at("2026-07-01T12:00:00Z").0 / 1000), 7200);
    assert_eq!(berlin.offset(at("2026-12-01T12:00:00Z").0 / 1000), 3600);
    // Daylight saving time ends on 25 October 2026: the day after has its own midnight.
    assert_eq!(
        day_start(&berlin, Day::new(2026, 10, 26)),
        at("2026-10-25T23:00:00Z").0 / 1000
    );
    assert_eq!(
        day_start(&berlin, Day::new(2026, 10, 25)),
        at("2026-10-24T22:00:00Z").0 / 1000
    );
    assert!(Named::new("Nowhere/Nothing").is_none());
}

/// The kept changes of a zone give the offset of macOS at every time, also in zones
/// that change at midnight, by half an hour, or by a change of the standard offset.
#[cfg(target_os = "macos")]
#[test]
fn the_kept_changes_give_the_offset_of_macos() {
    for name in [
        "Europe/Berlin",
        "America/Santiago",
        "America/New_York",
        "Australia/Lord_Howe",
        "Asia/Kathmandu",
        "Pacific/Apia",
        "UTC",
    ] {
        let zone = Named::new(name).unwrap();
        let tz = objc2_foundation::NSTimeZone::timeZoneWithName(
            &objc2_foundation::NSString::from_str(name),
        )
        .unwrap();
        // Every 7 hours and 13 minutes from 1975 to 2040.
        let mut utc = 157_766_400i64;
        while utc < 2_208_988_800 {
            let date = objc2_foundation::NSDate::dateWithTimeIntervalSince1970(utc as f64);
            assert_eq!(
                zone.offset(utc),
                tz.secondsFromGMTForDate(&date) as i64,
                "{name} at {utc}"
            );
            utc += 7 * 3600 + 13 * 60;
        }
    }
}

/// The next change of the offset after a time: Berlin moves its clocks on 29 March
/// 2026 at 01:00 UTC and on 25 October 2026 at 01:00 UTC.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn the_next_change_of_a_zone() {
    let berlin = Named::new("Europe/Berlin").unwrap();
    let spring = at("2026-03-29T01:00:00Z").0 / 1000;
    let autumn = at("2026-10-25T01:00:00Z").0 / 1000;
    assert_eq!(
        berlin.next_change(at("2026-03-01T00:00:00Z").0 / 1000),
        Some(spring)
    );
    assert_eq!(berlin.next_change(spring), Some(autumn));
    assert_eq!(Fixed(3600).next_change(spring), None);
}
