use super::*;

/// The weight of a fragment: bold 700, medium 500 (the chapter title of `.prose h2`),
/// else the regular weight.
#[test]
fn a_medium_fragment_draws_in_the_medium_weight() {
    let family = SharedString::from("Literata");
    let weight = |bold: bool, medium: bool| {
        let fragment = FragmentFont {
            bold,
            medium,
            ..FragmentFont::default()
        };
        gpui_font(&family, fragment, Spacing::NONE).weight
    };
    assert_eq!(weight(false, true), FontWeight::MEDIUM);
    assert_eq!(weight(true, false), FontWeight::BOLD);
    assert_eq!(weight(false, false), FontWeight::NORMAL);
}
