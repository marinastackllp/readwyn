use super::*;

#[test]
fn a_weight_outside_regular_and_bold_is_a_legacy_family_of_its_own() {
    let names = names("Literata Display", 500, false).unwrap();
    assert_eq!(names[0], (1, "Literata Display Medium".to_owned()));
    assert_eq!(names[1], (2, "Regular".to_owned()));
    assert_eq!(names[4], (6, "LiterataDisplay-Medium".to_owned()));
    assert_eq!(names[5], (16, "Literata Display".to_owned()));
    assert_eq!(names[6], (17, "Medium".to_owned()));
}

#[test]
fn bold_italic_is_in_the_legacy_family() {
    let names = names("Literata", 700, true).unwrap();
    assert_eq!(names[0], (1, "Literata".to_owned()));
    assert_eq!(names[1], (2, "Bold Italic".to_owned()));
    assert_eq!(names[3], (4, "Literata Bold Italic".to_owned()));
    assert_eq!(
        postscript_name("Literata 14", 400, true).unwrap(),
        "Literata14-Italic"
    );
}
