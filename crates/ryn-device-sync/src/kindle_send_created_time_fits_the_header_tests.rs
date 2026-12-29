use ryn_api::Timestamp;

use super::mobi_created;

#[test]
fn a_date_outside_the_field_of_the_header_takes_its_nearest_value() {
    for (created, seconds) in [
        (1_700_000_000_500, 1_700_000_000),
        (-86_400_000, 0),
        (5_000_000_000_000, u32::MAX),
    ] {
        assert_eq!(mobi_created(Timestamp(created)), seconds, "{created}");
    }
}
