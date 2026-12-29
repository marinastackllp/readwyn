//! `jiff` caches the system zone for minutes, so each zone has its own process.

use crate::support::pubdates_in_zone;

#[test]
fn the_publication_date_is_the_date_that_the_calibre_user_entered_east_of_utc() {
    ryn_test_rules::own_process!();
    assert_eq!(
        pubdates_in_zone(
            "Asia/Kolkata",
            &[
                (1, "2024-04-30 18:30:00+00:00"),
                (2, "1964-12-31 18:30:00+00:00"),
                (3, "2024-05-01 00:00:00+00:00"),
            ]
        ),
        [
            Some("2024-05-01".to_owned()),
            Some("1965-01-01".to_owned()),
            Some("2024-05-01".to_owned()),
        ]
    );
}
