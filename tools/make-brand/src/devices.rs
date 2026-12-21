//! The device drawings of `crates/ryn-ui/assets/devices/`.
//!
//! Each Kobo model, and the two Kindle forms, is a front view drawn from its size in mm, its
//! screen diagonal in inches (3:4 screen), and its layout: a home button, a symmetric slab, a
//! grip side with page-turn buttons, a grip side without buttons, or a keyboard. Colour models
//! show a colour page. The drawings are original; no product photo or logo is used.

use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// A home button under the screen.
    Button,
    Slab,
    /// A grip side with two page-turn buttons.
    Grip,
    /// A grip side without buttons.
    GripPlain,
    /// Four rows of keys under the screen and page-turn bars at both sides.
    Keyboard,
}

/// One device drawing: a name, the size in mm, the screen diagonal in inches, and the layout.
pub struct Model {
    pub id: u32,
    pub name: &'static str,
    pub width: f64,
    pub height: f64,
    pub diagonal: f64,
    pub layout: Layout,
    pub colour: bool,
}

const fn model(
    id: u32,
    name: &'static str,
    width: f64,
    height: f64,
    diagonal: f64,
    layout: Layout,
    colour: bool,
) -> Model {
    Model {
        id,
        name,
        width,
        height,
        diagonal,
        layout,
        colour,
    }
}

use Layout::{Button, Grip, GripPlain, Keyboard, Slab};

/// The Kobo models: each writes `kobo-<id>.svg`.
pub const MODELS: &[Model] = &[
    model(310, "Kobo Touch A/B", 114.0, 165.0, 6.0, Button, false),
    model(320, "Kobo Touch C", 114.0, 165.0, 6.0, Button, false),
    model(340, "Kobo Mini", 102.0, 133.0, 5.0, Slab, false),
    model(330, "Kobo Glo", 114.0, 157.0, 6.0, Slab, false),
    model(371, "Kobo Glo HD", 115.0, 157.0, 6.0, Slab, false),
    model(372, "Kobo Touch 2.0", 115.0, 157.0, 6.0, Slab, false),
    model(360, "Kobo Aura", 114.0, 150.0, 6.0, Slab, false),
    model(350, "Kobo Aura HD", 128.0, 175.0, 6.8, Slab, false),
    model(370, "Kobo Aura H2O", 129.0, 179.0, 6.8, Slab, false),
    model(
        374,
        "Kobo Aura H2O Edition 2",
        129.0,
        172.0,
        6.8,
        Slab,
        false,
    ),
    model(
        378,
        "Kobo Aura H2O Edition 2",
        129.0,
        172.0,
        6.8,
        Slab,
        false,
    ),
    model(373, "Kobo Aura ONE", 138.0, 195.0, 7.8, Slab, false),
    model(
        381,
        "Kobo Aura ONE Limited Edition",
        138.0,
        195.0,
        7.8,
        Slab,
        false,
    ),
    model(375, "Kobo Aura Edition 2", 113.0, 159.0, 6.0, Slab, false),
    model(379, "Kobo Aura Edition 2", 113.0, 159.0, 6.0, Slab, false),
    model(382, "Kobo Nia", 113.0, 159.0, 6.0, Slab, false),
    model(376, "Kobo Clara HD", 110.0, 157.0, 6.0, Slab, false),
    model(380, "Kobo Forma", 160.0, 177.7, 8.0, Grip, false),
    model(384, "Kobo Libra H2O", 144.0, 159.0, 7.0, Grip, false),
    model(387, "Kobo Elipsa", 193.0, 227.5, 10.3, GripPlain, false),
    model(383, "Kobo Sage", 160.5, 181.4, 8.0, Grip, false),
    model(388, "Kobo Libra 2", 144.6, 161.6, 7.0, Grip, false),
    model(386, "Kobo Clara 2E", 112.0, 159.0, 6.0, Slab, false),
    model(389, "Kobo Elipsa 2E", 193.0, 227.5, 10.3, GripPlain, false),
    model(390, "Kobo Libra Colour", 144.6, 161.6, 7.0, Grip, true),
    model(391, "Kobo Clara BW", 112.0, 159.0, 6.0, Slab, false),
    model(393, "Kobo Clara Colour", 112.0, 159.0, 6.0, Slab, true),
];

/// A Kindle: Readwyn does not know its model. Firmware 5 and later: a 6.8-inch slab;
/// firmware 1 to 4: a keyboard model with the size of a Kindle 2.
pub const KINDLES: &[(&str, Model)] = &[
    ("kindle", model(0, "Kindle", 116.0, 174.0, 6.8, Slab, false)),
    (
        "kindle-keyboard",
        model(
            0,
            "Kindle with a keyboard",
            134.6,
            203.2,
            6.0,
            Keyboard,
            false,
        ),
    ),
];

pub const GENERIC: Model = model(0, "Reading device", 112.0, 159.0, 6.0, Slab, false);

// The app draws these colours in the colours of the theme (`crates/ryn-ui/src/device_art.rs`).
const BODY: &str = "#2a2a2e";
const EDGE: &str = "#47474d";
const SCREEN: &str = "#ecebe5";
const INK: &str = "#b8b6ae";
const KEY: &str = "#3d3d43";
const MUTED: &str = "#8a857b";
const PAD: f64 = 3.0;
/// The pixel height of the SVG; the sidebar draws it at about a quarter of that.
const PIXELS: f64 = 256.0;

/// A size of the model table as the table writes it: a whole number without a decimal point.
fn size(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// The SVG of one model, without the final line break.
pub fn svg(m: &Model) -> String {
    let (w, h, diag, layout) = (m.width, m.height, m.diagonal, m.layout);
    let (sw, sh) = (diag * 0.6 * 25.4, diag * 0.8 * 25.4);
    let grip = matches!(layout, Grip | GripPlain);
    let (sx, sy) = match layout {
        Grip | GripPlain => ((h - sh) / 2.0, (h - sh) / 2.0),
        Button => ((w - sw) / 2.0, (h - sh) * 0.32),
        Keyboard => ((w - sw) / 2.0, 16.0),
        Slab => ((w - sw) / 2.0, (h - sh) * 0.44),
    };
    let radius = if grip { 9 } else { 7 };
    let mut parts = vec![
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {:.1} {:.1}" width="{:.0}" height="{}">"#,
            -PAD,
            -PAD,
            w + 2.0 * PAD,
            h + 2.0 * PAD,
            (w + 2.0 * PAD) * PIXELS / (h + 2.0 * PAD),
            PIXELS
        ),
        format!("<title>{}</title>", m.name),
        format!(
            r#"<rect x="0" y="0" width="{}" height="{}" rx="{radius}" fill="{BODY}" stroke="{EDGE}" stroke-width="3.4"/>"#,
            size(w),
            size(h)
        ),
        format!(
            r#"<rect x="{sx:.1}" y="{sy:.1}" width="{sw:.1}" height="{sh:.1}" rx="1.2" fill="{SCREEN}"/>"#
        ),
    ];
    let margin = sw * 0.11;
    let mut top = sy + sh * 0.1;
    let line_gap = sh * 0.062;
    let mut lines = ((sh * 0.8) / line_gap) as i64;
    if m.colour {
        let (cw, ch) = (sw * 0.42, sh * 0.3);
        let cx = sx + (sw - cw) / 2.0;
        parts.push(format!(
            r##"<rect x="{cx:.1}" y="{top:.1}" width="{cw:.1}" height="{ch:.1}" rx="1" fill="#1D9E75"/>"##
        ));
        parts.push(format!(
            r##"<rect x="{cx:.1}" y="{:.1}" width="{cw:.1}" height="{:.1}" fill="#D85A30"/>"##,
            top + ch * 0.62,
            ch * 0.38
        ));
        parts.push(format!(
            r##"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#FAC775"/>"##,
            cx + cw * 0.68,
            top + ch * 0.3,
            cw * 0.12
        ));
        top += ch + line_gap;
        lines = ((sy + sh * 0.9 - top) / line_gap) as i64;
    }
    for i in 0..lines {
        let y = top + i as f64 * line_gap;
        let mut length = sw - 2.0 * margin;
        if i % 5 == 4 {
            length *= 0.55;
        }
        parts.push(format!(
            r#"<rect x="{:.1}" y="{y:.1}" width="{length:.1}" height="{:.1}" rx="0.5" fill="{INK}"/>"#,
            sx + margin,
            line_gap * 0.32
        ));
    }
    if layout == Keyboard {
        let rows = 4;
        let top_keys = sy + sh + (h - sy - sh) * 0.2;
        let row_gap = (h - top_keys - 6.0) / rows as f64;
        for r in 0..rows {
            let count = if r < 3 { 10 } else { 7 };
            let kw = (sw * 0.96) / count as f64;
            let x0 = sx + (sw - kw * count as f64) / 2.0;
            for k in 0..count {
                parts.push(format!(
                    r#"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="1" fill="{KEY}"/>"#,
                    x0 + k as f64 * kw + 0.6,
                    top_keys + r as f64 * row_gap,
                    kw - 1.2,
                    row_gap * 0.62
                ));
            }
        }
        for x in [sx * 0.38, w - sx * 0.62] {
            parts.push(format!(
                r#"<rect x="{x:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="1" fill="{KEY}"/>"#,
                sy + sh * 0.3,
                sx * 0.24,
                sh * 0.4
            ));
        }
    }
    if layout == Button {
        let bw = w * 0.16;
        let by = sy + sh + (h - sy - sh) / 2.0 - 2.5;
        parts.push(format!(
            r#"<rect x="{:.1}" y="{by:.1}" width="{bw:.1}" height="5" rx="2.5" fill="{KEY}"/>"#,
            (w - bw) / 2.0
        ));
    }
    if layout == Grip {
        let gx = sx + sw + (w - sx - sw) / 2.0;
        let bh = h * 0.16;
        for y in [h / 2.0 - bh - 2.0, h / 2.0 + 2.0] {
            parts.push(format!(
                r#"<rect x="{:.1}" y="{y:.1}" width="3.6" height="{bh:.1}" rx="1.8" fill="{KEY}"/>"#,
                gx - 1.8
            ));
        }
    }
    parts.push("</svg>".to_string());
    parts.join("\n")
}

/// No device: a dashed outline. Without the final line break.
pub fn none() -> String {
    let (w, h) = (113.0, 159.0);
    let mut out = String::new();
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"{:.0}\" height=\"{}\">\n\
         <title>No device</title>\n\
         <rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" rx=\"16\" fill=\"none\" stroke=\"{MUTED}\" stroke-width=\"3.4\" stroke-dasharray=\"9 9\"/>\n\
         </svg>",
        -PAD,
        -PAD,
        size(w + 2.0 * PAD),
        size(h + 2.0 * PAD),
        (w + 2.0 * PAD) * PIXELS / (h + 2.0 * PAD),
        PIXELS,
        size(w),
        size(h),
    );
    out
}

/// Each drawing as its file name and its content, with the final line break.
pub fn drawings() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = MODELS
        .iter()
        .map(|m| (format!("kobo-{}.svg", m.id), svg(m) + "\n"))
        .collect();
    for (name, m) in KINDLES {
        out.push((format!("{name}.svg"), svg(m) + "\n"));
    }
    out.push(("generic.svg".to_string(), svg(&GENERIC) + "\n"));
    out.push(("none.svg".to_string(), none() + "\n"));
    out
}

#[cfg(test)]
#[path = "devices_tests.rs"]
mod tests;
