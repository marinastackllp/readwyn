use super::*;

#[test]
fn date_string_is_utc_date() {
    let ts = Timestamp::parse_rfc3339("2024-01-05T23:59:00Z").unwrap();
    assert_eq!(ts.date_string(), "2024-01-05");
    assert_eq!(Timestamp::parse_rfc3339(&ts.to_rfc3339()), Some(ts));
}

#[test]
fn the_entered_date_is_local_midnight_or_utc_midnight() {
    let date = |text: &str, offset: i64| {
        Timestamp::parse_rfc3339(text)
            .unwrap()
            .entered_date(|_| offset)
    };
    // Local midnight of a book file, in zones east and west of UTC.
    assert_eq!(date("2024-04-30T18:30:00+00:00", 19_800), "2024-05-01");
    assert_eq!(date("2024-04-30T11:00:00+00:00", 46_800), "2024-05-01");
    assert_eq!(date("2024-05-01T04:00:00+00:00", -14_400), "2024-05-01");
    // UTC midnight of `calibredb set_metadata`, in any zone.
    assert_eq!(date("2024-05-01T00:00:00+00:00", -14_400), "2024-05-01");
    assert_eq!(date("2024-05-01T00:00:00+00:00", 19_800), "2024-05-01");
    assert_eq!(date("2024-05-01T00:00:00+00:00", 0), "2024-05-01");
    // Another time: the date that calibre shows here.
    assert_eq!(date("2024-05-01T22:00:00+00:00", 19_800), "2024-05-02");
    assert_eq!(date("2024-05-01T02:00:00+00:00", -14_400), "2024-04-30");
    // A time with a fraction of a second is not a midnight.
    assert_eq!(date("2024-05-01T00:00:00.5+00:00", -14_400), "2024-04-30");
}

#[test]
fn the_entered_date_is_midnight_at_the_offset_of_the_day_when_calibre_ran() {
    let date = |text: &str, zone: &str| {
        let zone = jiff::tz::TimeZone::get(zone).unwrap();
        Timestamp::parse_rfc3339(text).unwrap().entered_date(|utc| {
            let at = jiff::Timestamp::from_second(utc).unwrap();
            i64::from(zone.to_offset(at).seconds())
        })
    };
    // calibre 7.6 wrote these instants for the dates on the right: the instant of a date
    // differs between a run in winter and a run in summer.
    for (instant, zone, entered) in [
        ("2024-01-14T23:00:00Z", "Europe/Paris", "2024-01-15"),
        ("2024-01-14T22:00:00Z", "Europe/Paris", "2024-01-15"),
        ("2024-07-14T23:00:00Z", "Europe/Paris", "2024-07-15"),
        ("2024-07-14T22:00:00Z", "Europe/Paris", "2024-07-15"),
        ("2024-01-15T05:00:00Z", "America/New_York", "2024-01-15"),
        ("2024-01-15T04:00:00Z", "America/New_York", "2024-01-15"),
        // The zone had another offset at the date than it has now.
        ("1913-11-13T23:00:00Z", "Europe/Paris", "1913-11-14"),
        ("1890-03-01T23:00:00Z", "Europe/Berlin", "1890-03-02"),
        ("2009-12-31T21:00:00Z", "Europe/Istanbul", "2010-01-01"),
        ("2009-12-31T11:00:00Z", "Pacific/Apia", "2010-01-01"),
    ] {
        assert_eq!(date(instant, zone), entered, "{instant} in {zone}");
    }
    // Moscow was at UTC+4 from 2011 to 2014 only, and calibre ran there in these years.
    assert_eq!(date("2007-12-31T20:00:00Z", "Europe/Moscow"), "2008-01-01");
}

#[test]
fn the_local_day_is_the_day_of_the_zone_and_utc_midnight_keeps_its_date() {
    let day = |text: &str, offset: i64| {
        let days = Timestamp::parse_rfc3339(text)
            .unwrap()
            .local_day(|_| offset);
        Timestamp(days * 86_400_000).date_string()
    };
    // 21:00 on 31 December in New York is 02:00 UTC on 1 January.
    assert_eq!(day("2026-01-01T02:00:00Z", -18_000), "2025-12-31");
    // 08:00 on 1 January in Sydney is 21:00 UTC on 31 December.
    assert_eq!(day("2025-12-31T21:00:00Z", 39_600), "2026-01-01");
    // A date without a time keeps its UTC date in every zone.
    assert_eq!(day("2026-01-01T00:00:00Z", -18_000), "2026-01-01");
    assert_eq!(day("2026-01-01T00:00:00Z", 39_600), "2026-01-01");
    // A time with a fraction of a second is not a midnight.
    assert_eq!(day("2026-01-01T00:00:00.5Z", -18_000), "2025-12-31");
}
