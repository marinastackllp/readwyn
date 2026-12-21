use super::*;

#[test]
fn a_colour_has_five_decimals() {
    assert_eq!(
        icon_color("#7ff0df"),
        "srgb:0.49804,0.94118,0.87451,1.00000"
    );
}

#[test]
fn the_keys_are_in_order_and_the_text_ends_with_a_newline() {
    let json = icon_json(crate::theme::theme("mint"));
    assert!(json.starts_with("{\n  \"fill-specializations\": [\n"));
    assert!(json.find("\"groups\"").unwrap() < json.find("\"supported-platforms\"").unwrap());
    assert!(json.ends_with("}\n"));
}
