use super::*;

fn list() -> AddedFonts {
    let mut fonts = AddedFonts::new();
    fonts.show(1, || "zeta Serif");
    fonts.show(2, || "Alpha Sans");
    fonts.show(3, || "beta Mono");
    fonts.sort();
    fonts
}

#[test]
fn the_added_fonts_follow_their_family_without_regard_to_case() {
    let fonts = list();
    let families: Vec<&str> = fonts.entries().iter().map(|f| f.family).collect();
    assert_eq!(families, ["Alpha Sans", "beta Mono", "zeta Serif"]);
    assert_eq!(
        fonts.shown(),
        [
            ReaderFont::Added(2),
            ReaderFont::Added(3),
            ReaderFont::Added(1)
        ]
    );
}

#[test]
fn the_font_menu_offers_the_fonts_of_the_app_then_the_added_fonts() {
    let mut fonts = list();
    fonts.hide(3);
    let choices = fonts.choices();
    assert_eq!(choices[..ReaderFont::ALL.len()], ReaderFont::ALL);
    assert_eq!(
        choices[ReaderFont::ALL.len()..],
        [ReaderFont::Added(2), ReaderFont::Added(1)]
    );
}

#[test]
fn a_removed_font_stops_showing_and_shows_again_with_its_old_family() {
    let mut fonts = list();
    fonts.hide(2);
    assert!(!fonts.shown().contains(&ReaderFont::Added(2)));
    assert_eq!(
        fonts.family_of(ReaderFont::Added(2)),
        ReaderFont::Literata.family()
    );
    fonts.show(2, || panic!("a known font keeps its family"));
    assert_eq!(fonts.family_of(ReaderFont::Added(2)), "Alpha Sans");
    assert_eq!(fonts.entries().len(), 3);
}

#[test]
fn an_added_font_has_the_name_of_its_family() {
    let fonts = list();
    assert_eq!(fonts.label_of(ReaderFont::Added(3)), "beta Mono");
    assert_eq!(fonts.family_of(ReaderFont::Added(3)), "beta Mono");
    assert_eq!(
        fonts.label_of(ReaderFont::Atkinson),
        ReaderFont::Atkinson.label()
    );
    assert_eq!(
        fonts.family_of(ReaderFont::Atkinson),
        ReaderFont::Atkinson.family()
    );
}

#[test]
fn a_font_that_is_gone_gives_the_default_family() {
    let fonts = list();
    assert_eq!(fonts.family_of(ReaderFont::Added(9)), "Literata");
    assert_eq!(fonts.label_of(ReaderFont::Added(9)), "Literata");
}

#[test]
fn a_font_of_the_app_is_on_this_computer_only_if_the_text_system_has_its_family() {
    let families = ["Literata", "georgia", "Avenir"].map(str::to_owned);
    assert!(on_this_computer(ReaderFont::Literata, &families));
    assert!(
        on_this_computer(ReaderFont::Georgia, &families),
        "without regard to case"
    );
    assert!(
        !on_this_computer(ReaderFont::Avenir, &families),
        "the family of Avenir is Avenir Next"
    );
    assert!(!on_this_computer(ReaderFont::Palatino, &families));
    assert!(
        on_this_computer(ReaderFont::Added(4), &[]),
        "an added font is on this computer"
    );
}
