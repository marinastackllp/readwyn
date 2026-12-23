use super::*;

#[test]
fn every_icon_loads() {
    for icon in Icon::ALL {
        let bytes = Assets.load(icon.path()).unwrap().unwrap();
        assert!(bytes.starts_with(b"<svg"), "{icon:?}");
    }
    assert!(Assets.load("icons/none.svg").unwrap().is_none());
}

/// GPUI keeps only the alpha of an icon. A CSS variable from a design board draws nothing.
#[test]
fn every_icon_takes_the_text_colour() {
    for icon in Icon::ALL {
        let text = std::str::from_utf8(Icon::bytes(icon.path()).unwrap()).unwrap();
        assert!(!text.contains("var("), "{icon:?}");
    }
}

fn path_of(icon: Icon) -> String {
    let text = std::str::from_utf8(Icon::bytes(icon.path()).unwrap()).unwrap();
    let start = text.find(" d=\"").unwrap() + 4;
    let end = text[start..].find('"').unwrap() + start;
    text[start..end].to_owned()
}

#[test]
fn the_down_chevron_mirrors_the_up_chevron() {
    assert_eq!(path_of(Icon::ChevronUp), "M4.5 9.5L8 6l3.5 3.5");
    assert_eq!(path_of(Icon::ChevronDown), "M4.5 6.5L8 10l3.5-3.5");
}

#[test]
fn the_open_twisty_is_the_closed_one_turned_down() {
    assert_eq!(path_of(Icon::ChevronRight), "M6 3l5 5-5 5");
    assert_eq!(path_of(Icon::TwistyOpen), "M3 6l5 5 5-5");
}
