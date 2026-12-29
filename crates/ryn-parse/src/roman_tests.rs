use super::roman;

#[test]
fn a_roman_numeral_has_its_value_only_in_its_standard_form() {
    assert_eq!(roman("XIV"), Some(14));
    assert_eq!(roman("VIII"), Some(8));
    assert_eq!(roman("MDCCCXLII"), Some(1842));
    assert_eq!(roman("I"), Some(1));
    assert_eq!(roman("MMMDCCCLXXXVIII"), Some(3888));
    assert_eq!(roman("IIII"), None);
    assert_eq!(roman("IL"), None);
    assert_eq!(roman("CIVIL"), None);
    assert_eq!(roman("xiv"), None);
    assert_eq!(roman("Xiv"), None);
    assert_eq!(roman(""), None);
}
