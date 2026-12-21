use super::*;

fn attrs(pairs: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    pairs.iter().map(|(k, v)| (*k, v.to_string())).collect()
}

#[test]
fn the_types_and_classes_name_the_styles() {
    assert_eq!(
        style_of("article", &attrs(&[("epub:type", "z3998:poem")])),
        ["poetry"]
    );
    assert_eq!(
        style_of(
            "p",
            &attrs(&[("class", "epub-type-contains-word-z3998-signature")])
        ),
        ["signature"]
    );
    assert_eq!(style_of("table", &[]), ["table"]);
    assert_eq!(
        style_of("span", &attrs(&[("class", "sc")])),
        ["small capitals"]
    );
    assert!(style_of("p", &attrs(&[("class", "scene")])).is_empty());
    assert!(style_of("section", &attrs(&[("epub:type", "copyright-page")])).is_empty());
    assert_eq!(
        style_of("p", &attrs(&[("class", "text-right")])),
        ["right-aligned text"]
    );
}
