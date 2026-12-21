//! The contrast of each edge and text colour in each scheme and with each accent
//! (`docs/ui/accessibility.md`, "Colour"): WCAG 2.2, 4.5:1 for text and 3:1 for the edges of
//! controls, the focus ring, and icons.

use super::*;

fn channel(c: u32, shift: u32) -> f64 {
    let v = f64::from((c >> shift) & 0xff) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance(c: Rgba) -> f64 {
    0.2126 * channel(c, 24) + 0.7152 * channel(c, 16) + 0.0722 * channel(c, 8)
}

/// `top` over `ground`, with the alpha of `top`.
fn over(top: Rgba, ground: Rgba) -> Rgba {
    let a = f64::from(top & 0xff) / 255.0;
    let mix = |shift: u32| {
        let t = f64::from((top >> shift) & 0xff);
        let g = f64::from((ground >> shift) & 0xff);
        ((t * a + g * (1.0 - a)).round() as u32) << shift
    };
    mix(24) | mix(16) | mix(8) | 0xff
}

pub(crate) fn contrast(a: Rgba, b: Rgba) -> f64 {
    let a = over(a, b);
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn themes() -> Vec<(String, &'static Theme)> {
    let mut out = Vec::new();
    for dark in [false, true] {
        for accent in Accent::ALL {
            for strong in [false, true] {
                let name = format!(
                    "{} {}{}",
                    if dark { "dark" } else { "light" },
                    accent.id(),
                    if strong { " strong" } else { "" }
                );
                out.push((name, Theme::of_contrast(dark, accent, strong)));
            }
        }
    }
    out
}

fn check(failures: &mut Vec<String>, theme: &str, what: &str, fg: Rgba, bg: Rgba, least: f64) {
    let ratio = contrast(fg, bg);
    if ratio < least {
        failures.push(format!(
            "{theme}: {what} {fg:08x} on {bg:08x} is {ratio:.2}:1, needs {least}:1"
        ));
    }
}

#[test]
fn every_edge_and_text_colour_has_its_contrast() {
    let mut failures = Vec::new();
    for (name, t) in themes() {
        let c = &t.colors;
        let grounds = [
            ("win", c.win),
            ("side", c.side),
            ("well", c.well),
            ("panel", c.panel),
            ("ctrl", c.ctrl),
        ];
        for (ground, bg) in grounds {
            check(
                &mut failures,
                &name,
                &format!("ctrl-line on {ground}"),
                c.ctrl_line,
                bg,
                3.0,
            );
            check(
                &mut failures,
                &name,
                &format!("accent-line on {ground}"),
                c.accent_line,
                bg,
                3.0,
            );
            check(
                &mut failures,
                &name,
                &format!("icon on {ground}"),
                c.icon,
                bg,
                3.0,
            );
            check(
                &mut failures,
                &name,
                &format!("ink on {ground}"),
                c.ink,
                bg,
                4.5,
            );
            check(
                &mut failures,
                &name,
                &format!("ink-2 on {ground}"),
                c.ink_2,
                bg,
                4.5,
            );
        }
        check(
            &mut failures,
            &name,
            "accent-ink on win",
            c.accent_ink,
            c.win,
            4.5,
        );
        check(
            &mut failures,
            &name,
            "accent-ink on accent-wash",
            c.accent_ink,
            c.accent_wash,
            4.5,
        );
        check(
            &mut failures,
            &name,
            "on-accent on accent",
            c.on_accent,
            c.accent,
            4.5,
        );
        check(
            &mut failures,
            &name,
            "negative on win",
            c.negative,
            c.win,
            4.5,
        );
        check(
            &mut failures,
            &name,
            "ctrl-line on seg",
            c.ctrl_line,
            c.seg,
            3.0,
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn stronger_contrast_takes_the_colours_of_the_tokens() {
    let tokens: serde_json::Value =
        serde_json::from_str(include_str!("../../assets/design/tokens.json")).unwrap();
    let hex = |s: &str| u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap() << 8 | 0xff;
    for dark in [false, true] {
        let scheme = if dark { "dark" } else { "light" };
        let want = &tokens["contrast"][scheme];
        let c = Theme::of_contrast(dark, Accent::Cobalt, true).colors;
        assert_eq!(c.line, hex(want["line"].as_str().unwrap()), "{scheme} line");
        assert_eq!(
            c.ctrl_line,
            hex(want["ctrl-line"].as_str().unwrap()),
            "{scheme} ctrl-line"
        );
        assert_eq!(c.icon, hex(want["icon"].as_str().unwrap()), "{scheme} icon");
        assert_eq!(
            c.ink_2,
            hex(want["ink-2"].as_str().unwrap()),
            "{scheme} ink-2"
        );
        assert_eq!(
            c.scrim,
            rgba(want["scrim"].as_str().unwrap()),
            "{scheme} scrim"
        );
    }
}

/// `rgba(r,g,b,a)` of `tokens.json` as an `Rgba`.
fn rgba(value: &str) -> Rgba {
    let parts = value
        .trim_start_matches("rgba(")
        .trim_end_matches(')')
        .split(',')
        .map(|p| p.trim().parse::<f32>().unwrap())
        .collect::<Vec<_>>();
    let alpha = (parts[3] * 255.0).round() as u32;
    (parts[0] as u32) << 24 | (parts[1] as u32) << 16 | (parts[2] as u32) << 8 | alpha
}

/// With Stronger contrast the secondary text is almost as dark as the main text (almost
/// as light in Dark), and the dark layer behind a sheet is lighter
/// (`docs/ui/accessibility.md`, "The choices").
#[test]
fn stronger_contrast_darkens_the_secondary_text_and_lightens_the_scrim() {
    for dark in [false, true] {
        for accent in Accent::ALL {
            let plain = Theme::of_contrast(dark, accent, false).colors;
            let strong = Theme::of_contrast(dark, accent, true).colors;
            let ratio = contrast(strong.ink_2, strong.win);
            assert!(
                ratio >= 13.0,
                "dark {dark}: ink-2 on win is {ratio:.2}:1, needs 13:1 (docs/ui/accessibility.md, \"Colour\")"
            );
            assert!(
                (strong.scrim & 0xff) < (plain.scrim & 0xff),
                "dark {dark}: the scrim {:08x} is not lighter than {:08x}",
                strong.scrim,
                plain.scrim
            );
        }
    }
}
