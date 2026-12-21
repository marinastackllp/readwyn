use super::*;

#[test]
fn the_year_is_the_first_part_of_the_date() {
    assert_eq!(year("1965-08-01"), Some(1965));
    assert_eq!(year("2003-04"), Some(2003));
    assert_eq!(year("1871"), Some(1871));
    assert_eq!(year("x"), None);
}
