use super::*;

fn parse(value: &str) -> Rgba {
    if let Some(hex) = value.strip_prefix('#') {
        let rgb = u32::from_str_radix(hex, 16).unwrap();
        return if hex.len() == 6 { rgb << 8 | 0xff } else { rgb };
    }
    let inner = value
        .trim_start_matches("rgba(")
        .trim_end_matches(')')
        .split(',')
        .map(|p| p.trim().parse::<f32>().unwrap())
        .collect::<Vec<_>>();
    let alpha = (inner[3] * 255.0).round() as u32;
    (inner[0] as u32) << 24 | (inner[1] as u32) << 16 | (inner[2] as u32) << 8 | alpha
}

fn token(colors: &Colors, name: &str) -> Rgba {
    match name {
        "win" => colors.win,
        "side" => colors.side,
        "well" => colors.well,
        "panel" => colors.panel,
        "hover" => colors.hover,
        "press" => colors.press,
        "line" => colors.line,
        "ctrl" => colors.ctrl,
        "ctrl-line" => colors.ctrl_line,
        "ink" => colors.ink,
        "ink-2" => colors.ink_2,
        "icon" => colors.icon,
        "accent" => colors.accent,
        "accent-hi" => colors.accent_hi,
        "accent-lo" => colors.accent_lo,
        "on-accent" => colors.on_accent,
        "accent-ink" => colors.accent_ink,
        "accent-wash" => colors.accent_wash,
        "accent-line" => colors.accent_line,
        "sel" => colors.sel,
        "positive" => colors.positive,
        "positive-wash" => colors.positive_wash,
        "negative" => colors.negative,
        "negative-wash" => colors.negative_wash,
        "warn" => colors.warn,
        "warn-line" => colors.warn_line,
        "warn-wash" => colors.warn_wash,
        "star" => colors.star,
        "cover-blank" => colors.cover_blank,
        "seg" => colors.seg,
        "scrim" => colors.scrim,
        "find" => colors.find,
        "reader-page" => colors.reader_page,
        "reader-ground" => colors.reader_ground,
        "spine" => colors.spine,
        "reader-ink" => colors.reader_ink,
        "reader-ink-2" => colors.reader_ink_2,
        "mark-yellow" => colors.mark_yellow,
        "mark-pink" => colors.mark_pink,
        "mark-blue" => colors.mark_blue,
        "mark-green" => colors.mark_green,
        other => panic!("no colour field for the token `{other}`"),
    }
}

fn tokens() -> serde_json::Value {
    serde_json::from_str(include_str!("../../assets/design/tokens.json")).unwrap()
}

#[test]
fn every_colour_of_every_theme_is_the_token_value() {
    let tokens = tokens();
    let mut checked = 0;
    for dark in [false, true] {
        let scheme = if dark { "dark" } else { "light" };
        for accent in Accent::ALL {
            let theme = Theme::of(dark, accent);
            assert_eq!((theme.dark, theme.accent), (dark, accent));
            let base = tokens["appearance"][scheme].as_object().unwrap();
            let own = tokens["accent"][accent.id()][scheme].as_object().unwrap();
            for (name, value) in base.iter().chain(own.iter()) {
                let expected = parse(value.as_str().unwrap());
                let ours = token(&theme.colors, name);
                assert_eq!(
                    ours, expected,
                    "{scheme} {accent:?} {name}: {ours:08x} is not the token {expected:08x}"
                );
                checked += 1;
            }
            for color in HighlightColor::ALL {
                let name = format!("{color:?}").to_lowercase();
                assert_eq!(
                    theme.colors.swatch(color),
                    parse(tokens["highlight"][name.as_str()].as_str().unwrap())
                );
            }
        }
    }
    assert_eq!(checked, 10 * 41, "a colour token was added or removed");
}

#[test]
fn every_colour_of_sepia_is_the_token_value_over_light() {
    let tokens = tokens();
    let sepia = tokens["sepia"].as_object().unwrap();
    assert_eq!(sepia.len(), 15, "a sepia token was added or removed");
    for accent in Accent::ALL {
        let theme = Theme::sepia(accent);
        assert_eq!((theme.dark, theme.accent), (false, accent));
        let light = tokens["appearance"]["light"].as_object().unwrap();
        let own = tokens["accent"][accent.id()]["light"].as_object().unwrap();
        for (name, value) in light.iter().chain(own.iter()) {
            let value = sepia.get(name).unwrap_or(value);
            let expected = parse(value.as_str().unwrap());
            let ours = token(&theme.colors, name);
            assert_eq!(ours, expected, "sepia {accent:?} {name}");
        }
    }
}

#[test]
fn the_controls_of_sepia_take_the_sepia_colours() {
    let theme = Theme::sepia(Accent::Cobalt);
    assert_eq!(theme.field.fill, 0xfbf6eaff);
    assert_eq!(theme.field.edge, Some(0xd3c5a9ff));
    assert_eq!(theme.spread_shadow[1].color, 0x46321447);
}

#[test]
fn the_type_styles_are_the_token_styles() {
    let tokens = tokens();
    let styles = &tokens["type"]["styles"];
    let families = &tokens["type"]["families"];
    for (name, ours) in [
        ("h1", ty::H1),
        ("h2", ty::H2),
        ("h3", ty::H3),
        ("body", ty::BODY),
        ("sm", ty::SM),
        ("xs", ty::XS),
        ("book-title", ty::BOOK_TITLE),
        ("prose", ty::PROSE),
        ("quote", ty::QUOTE),
    ] {
        let token = &styles[name];
        let family = families[token["family"].as_str().unwrap()]
            .as_str()
            .unwrap();
        // `.h1` and `.btitle` have a letter spacing that GPUI cannot draw: their faces are
        // the faces of the family with that spacing in their advances.
        let family = match name {
            "h1" => format!("{family} Title"),
            "book-title" => format!("{family} Display"),
            _ => family.to_owned(),
        };
        assert_eq!(ours.family, family, "{name} family");
        assert_eq!(ours.size as f64, token["size"].as_f64().unwrap(), "{name}");
        assert_eq!(
            ours.line_height as f64,
            token["lineHeight"].as_f64().unwrap(),
            "{name}"
        );
        assert_eq!(
            ours.weight as f64,
            token["weight"].as_f64().unwrap(),
            "{name}"
        );
    }
}

#[test]
fn the_shapes_are_the_token_radii() {
    let tokens = tokens();
    let radius = |name: &str| tokens["radius"][name].as_f64().unwrap() as f32;
    let shape = Theme::default_theme().shape;
    assert_eq!(shape.cover, radius("cover"));
    assert_eq!(shape.control, radius("control"));
    assert_eq!(shape.card, radius("card"));
    assert_eq!(shape.sheet, radius("sheet"));
}

#[test]
fn the_highlight_swatches_are_the_same_in_every_theme() {
    let light = Theme::of(false, Accent::Cobalt);
    for dark in [false, true] {
        for accent in Accent::ALL {
            for color in HighlightColor::ALL {
                assert_eq!(
                    Theme::of(dark, accent).colors.swatch(color),
                    light.colors.swatch(color)
                );
            }
        }
    }
    assert_ne!(
        light.colors.mark(HighlightColor::Yellow),
        Theme::of(true, Accent::Cobalt)
            .colors
            .mark(HighlightColor::Yellow)
    );
}

#[test]
fn tracking_puts_hair_spaces_between_letters() {
    assert_eq!(tracked("OPTIONS", 0.0), "OPTIONS");
    assert_eq!(tracked("OPTIONS", -0.03), "OPTIONS");
    assert_eq!(tracked("AB", 0.02), "A\u{2060}\u{200A}B");
    assert_eq!(
        tracked("AB", 0.1).replace('\u{2060}', ""),
        "A\u{200A}\u{200A}\u{200A}\u{200A}\u{200A}B"
    );
    // A grapheme stays whole.
    assert_eq!(tracked("அறம்", 0.02).matches('\u{200A}').count(), 2);
}

/// A line of a tracked text breaks only after a space (`tracked`): a word joiner stands
/// before each hair space, and the spacing after a space goes before the space, so the next
/// line starts with a letter. The letters keep their order and their spacing.
#[test]
fn tracking_keeps_the_breaks_at_the_spaces() {
    let set = tracked("AB CD", 0.04);
    assert_eq!(
        set,
        "A\u{2060}\u{200A}\u{2060}\u{200A}B\u{2060}\u{200A}\u{2060}\u{200A}\u{2060}\u{200A}\u{2060}\u{200A} C\u{2060}\u{200A}\u{2060}\u{200A}D"
    );
    for (i, c) in set.char_indices() {
        if c == '\u{200A}' {
            assert_eq!(set[..i].chars().last(), Some('\u{2060}'), "{set:?} at {i}");
        }
    }
    // Two spaces keep a gap each.
    assert_eq!(
        tracked("A  B", 0.02),
        "A\u{2060}\u{200A}\u{2060}\u{200A} \u{2060}\u{200A} B"
    );
    assert_eq!(
        tracked("A  B", 0.02).replace(['\u{2060}', '\u{200A}'], ""),
        "A  B"
    );
}

/// `--sh-pop` of the toast and the menus: `0 18px 40px -12px`. CSS blurs with a standard
/// deviation of half the radius, and GPUI with the whole radius: the shadow of GPUI has
/// half the radius, and keeps the offset and the spread.
#[test]
fn a_shadow_blurs_as_the_css_of_the_board() {
    let pop = Shadow::new(0.0, 18.0, 40.0, -12.0, 0x0d101747);
    let shadow = &shadows(&[pop])[0];
    assert_eq!(shadow.blur_radius, px(20.0));
    assert_eq!(shadow.offset, point(px(0.0), px(18.0)));
    assert_eq!(shadow.spread_radius, px(-12.0));
    let ring = Shadow::new(0.0, 0.0, 0.0, 2.0, 0x2f5bffff);
    assert_eq!(shadows(&[ring])[0].blur_radius, px(0.0));
}

/// `.prose` of `quire.css` is the page of the reader at its default size: 19 px on lines
/// of 31 px, the line of the spacing Normal.
#[test]
fn the_prose_style_is_the_page_of_the_reader_at_its_default_size() {
    use ryn_api::{LineSpacing, ReaderSettings};
    let size = ReaderSettings::DEFAULT_FONT_SIZE;
    assert_eq!(ty::PROSE.size, size);
    let line = size * LineSpacing::Normal.factor();
    assert!((ty::PROSE.line_height - line).abs() < 1e-3, "{line}");
    let theme = Theme::of(false, ryn_api::Accent::Cobalt);
    assert_eq!(theme.text.reader.size, ty::PROSE.size);
    assert_eq!(theme.text.reader.line_height, ty::PROSE.line_height);
}
