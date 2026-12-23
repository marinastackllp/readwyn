use super::*;

#[test]
fn a_drawing_takes_the_colours_of_the_theme() {
    let colours = ArtColours {
        body: 0x112233ff,
        edge: 0x445566ff,
        screen: 0x778899ff,
        text: 0xaabbccff,
        empty: 0xddeeffff,
    };
    let generic = String::from_utf8_lossy(DRAWINGS[DRAWINGS.len() - 2].1);
    let svg = recolour(&generic, colours);
    for colour in ["#112233", "#445566", "#778899", "#aabbcc"] {
        assert!(svg.contains(colour), "{colour} in {svg}");
    }
    let none = recolour(
        &String::from_utf8_lossy(DRAWINGS[DRAWINGS.len() - 1].1),
        colours,
    );
    assert!(none.contains("#ddeeff"), "{none}");
    for drawing in [&svg, &none] {
        for fixed in [
            "#2a2a2e", "#47474d", "#ecebe5", "#b8b6ae", "#3d3d43", "#8a857b",
        ] {
            assert!(!drawing.contains(fixed), "{fixed} in {drawing}");
        }
    }
}

#[test]
fn red_and_blue_swap_in_six_digit_colours_only() {
    assert_eq!(
        swap_red_and_blue(r##"<rect fill="#1D9E75" stroke="#47474d"/><a href="#top">#abc</a>"##),
        r##"<rect fill="#759E1D" stroke="#4d4747"/><a href="#top">#abc</a>"##
    );
    assert_eq!(swap_red_and_blue("#1234567 #12"), "#1234567 #12");
}

#[test]
fn every_key_has_its_drawing_and_others_get_the_generic_one() {
    let colours = ArtColours {
        body: 0,
        edge: 0,
        screen: 0,
        text: 0,
        empty: 0,
    };
    let generic = device_art(None, colours);
    assert_ne!(device_art(Some("kobo-390"), colours).bytes, generic.bytes);
    assert_ne!(
        device_art(Some("kobo-310"), colours).bytes,
        device_art(Some("kobo-390"), colours).bytes
    );
    assert_eq!(device_art(Some("kobo-999"), colours).bytes, generic.bytes);
    assert_ne!(device_art(Some("kindle"), colours).bytes, generic.bytes);
    assert_ne!(
        device_art(Some("kindle-keyboard"), colours).bytes,
        device_art(Some("kindle"), colours).bytes
    );
    assert_eq!(device_art(Some("other-1"), colours).bytes, generic.bytes);
    for (name, bytes) in DRAWINGS {
        let text = std::str::from_utf8(bytes).unwrap();
        assert!(
            text.starts_with("<svg") && text.trim_end().ends_with("</svg>"),
            "{name}"
        );
    }
}

/// A grip makes the body wider than a slab of the same height. A new model with a grip
/// needs its key in `has_grip`.
#[test]
fn the_models_with_a_grip_are_the_wide_ones() {
    for (name, svg) in DRAWINGS
        .iter()
        .filter(|(name, _)| name.starts_with("kobo-"))
    {
        let svg = String::from_utf8_lossy(svg);
        let size: Vec<f32> = svg
            .split_once("viewBox=\"")
            .and_then(|(_, rest)| rest.split_once('"'))
            .map(|(numbers, _)| numbers.split(' ').filter_map(|n| n.parse().ok()).collect())
            .expect("a view box");
        assert_eq!(
            has_grip(Some(name)),
            size[2] / size[3] > 0.8,
            "{name} {size:?}"
        );
    }
    assert!(!has_grip(None));
}
