//! A length or an offset that does not fit in a `u32` field refuses the book. The input
//! that reaches the limit is a file of more than 4 GiB, so the tests call the conversion
//! that the writer uses for these fields, and the size check with lengths and no records.

use super::*;

/// The Palm header (78), the record list of two records (16), and its padding (2).
const OVERHEAD_OF_TWO_RECORDS: usize = 96;

#[test]
fn a_value_that_fits_is_written_as_it_is() {
    assert_eq!(u32_field(0).unwrap(), 0);
    assert_eq!(u32_field(u32::MAX as usize).unwrap(), u32::MAX);
}

#[test]
fn a_value_past_the_field_refuses_the_book() {
    assert!(matches!(
        u32_field(u32::MAX as usize + 1),
        Err(ConvertError::Unsupported(_))
    ));
}

#[test]
fn a_file_of_exactly_the_largest_u32_size_passes() {
    let records = u32::MAX as usize - OVERHEAD_OF_TWO_RECORDS;
    assert_eq!(
        file_size(2, [records - 1, 1].into_iter()).unwrap(),
        u32::MAX as usize
    );
}

#[test]
fn one_byte_past_the_largest_u32_size_refuses_the_book() {
    // The records alone fit in a `u32`. The header and the record list pass the limit.
    let records = u32::MAX as usize - OVERHEAD_OF_TWO_RECORDS + 1;
    assert!(matches!(
        file_size(2, [records - 1, 1].into_iter()),
        Err(ConvertError::Unsupported(_))
    ));
}

#[test]
fn many_large_images_refuse_the_book_when_the_record_count_fits_in_a_u16() {
    let count = 33_100;
    assert!(count <= usize::from(u16::MAX));
    assert!(matches!(
        file_size(count, std::iter::repeat_n(MAX_IMAGE, count)),
        Err(ConvertError::Unsupported(_))
    ));
}
