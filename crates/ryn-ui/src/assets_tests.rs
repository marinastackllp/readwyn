use super::*;

#[test]
fn every_icon_loads() {
    for icon in Icon::ALL {
        let bytes = Assets.load(icon.path()).unwrap().unwrap();
        assert!(bytes.starts_with(b"<svg"), "{icon:?}");
    }
    assert!(Assets.load("icons/none.svg").unwrap().is_none());
}

/// GPUI draws an icon in the text colour of its element. GPUI keeps only the alpha
/// of the icon, so a colour that the SVG names has no effect, and a CSS variable
/// from a design board draws nothing (`docs/ui/gpui.md`, "Icons").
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

/// The down chevron is the mirror of the up chevron, as the boards draw the pair
/// (`.chev`, `EpubMerge.dc.html`: "Move up" and "Move down"). In the eighth capture check
/// the down chevron of "Move down" was 12 × 7 px beside an up chevron of 8 × 5 px.
#[test]
fn the_down_chevron_mirrors_the_up_chevron() {
    assert_eq!(path_of(Icon::ChevronUp), "M4.5 9.5L8 6l3.5 3.5");
    assert_eq!(path_of(Icon::ChevronDown), "M4.5 6.5L8 10l3.5-3.5");
}

/// The open twisty of a row that opens (`.tw`, `ReaderContents.dc.html`,
/// `NotebookWords.dc.html`) is the wide chevron, the closed one turned down.
#[test]
fn the_open_twisty_is_the_closed_one_turned_down() {
    assert_eq!(path_of(Icon::ChevronRight), "M6 3l5 5-5 5");
    assert_eq!(path_of(Icon::TwistyOpen), "M3 6l5 5 5-5");
}
