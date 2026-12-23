//! The time zone of the computer, on every system: the Sync screen and the bookmarks give
//! local times and days.
//!
//! This test sets `TZ` of its process, so it is the only test of its binary. Tokyo has no
//! daylight saving time: its offset is 9 hours all year.

use ryn_api::Timestamp;
use ryn_ui::reader::bookmarks::date_text;

#[test]
fn the_times_and_the_days_are_those_of_the_zone_of_the_computer() {
    // SAFETY: this is the only test of the binary, and no other thread reads the
    // environment while it changes.
    unsafe { std::env::set_var("TZ", "Asia/Tokyo") };
    assert_eq!(
        ryn_ui::shared::local_offset(),
        9 * 3600,
        "local_offset gives 0 outside macOS: the Sync screen says \"Today, 03:05\" for a \
         sync at 12:05 in Tokyo"
    );
    // The evening of 15 June in Tokyo.
    let now = at("2026-06-15T11:00:00Z");
    assert_eq!(
        date_text(at("2026-06-15T01:00:00Z"), now),
        "Today",
        "a bookmark of 10:00 on the same day"
    );
    assert_eq!(
        date_text(at("2026-06-14T14:00:00Z"), now),
        "Yesterday",
        "a bookmark of 23:00 on the day before"
    );
    assert_eq!(
        date_text(at("2026-06-02T11:00:00Z"), now),
        "2\u{a0}Jun",
        "a bookmark of 20:00 on 2 June"
    );
}

fn at(time: &str) -> Timestamp {
    Timestamp::parse_rfc3339(time).unwrap()
}
