use super::*;

#[test]
fn a_key_with_modifiers_gives_the_codes_of_the_us_layout() {
    assert_eq!(parse_key("ctrl-q"), Ok((vec![37], 24)));
    assert_eq!(parse_key("shift-tab"), Ok((vec![50], 23)));
    assert_eq!(parse_key("right"), Ok((vec![], 114)));
    assert_eq!(parse_key("ctrl-="), Ok((vec![37], 21)));
    assert_eq!(parse_key("ctrl--"), Ok((vec![37], 20)));
    assert_eq!(parse_key("1"), Ok((vec![], 10)));
    assert_eq!(parse_key("0"), Ok((vec![], 19)));
    assert_eq!(parse_key("m"), Ok((vec![], 58)));
    assert_eq!(parse_key("a"), Ok((vec![], 38)));
}

#[test]
fn an_unknown_key_or_modifier_is_an_error() {
    assert!(parse_key("hyper-q").is_err());
    assert!(parse_key("ctrl-nokey").is_err());
}

#[test]
fn a_role_number_gives_its_atspi_name() {
    assert_eq!(role_name(43), "push button");
    assert_eq!(role_name(75), "application");
    assert_eq!(role_name(82), "document frame");
    assert_eq!(role_name(130), "switch");
    assert_eq!(role_name(9999), "unknown");
}
