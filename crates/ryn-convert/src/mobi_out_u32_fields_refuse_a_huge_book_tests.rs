use super::*;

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
