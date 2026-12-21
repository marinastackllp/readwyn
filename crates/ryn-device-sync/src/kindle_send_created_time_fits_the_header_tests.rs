//! The date of a book that does not fit the `u32` of a MOBI header stays at the nearest
//! end of the field: it does not wrap around.

use ryn_api::Timestamp;

use super::mobi_created;

#[test]
fn a_date_in_the_range_keeps_its_seconds() {
    assert_eq!(mobi_created(Timestamp(1_700_000_000_500)), 1_700_000_000);
}

#[test]
fn a_date_before_1970_is_the_start_of_the_field() {
    assert_eq!(mobi_created(Timestamp(-86_400_000)), 0);
}

#[test]
fn a_date_past_the_field_is_its_last_value() {
    assert_eq!(mobi_created(Timestamp(5_000_000_000_000)), u32::MAX);
}
