//! Quire: the colours of each scheme and accent (`tokens.json`), and the type, shapes,
//! and shadows of `quire.css`.

use super::*;

// Not UI text: a font family.
pub const UI_FACE: &str = "Geist";
// Not UI text: a font family.
pub const BOOK_FACE: &str = "Literata";
/// The headlines of the cards of year in review (`.hd`) and the titles of books
/// (`.btitle`): Literata at the optical size of 34 px, with their letter spacing
/// (-0.015 em) in its advances (`crate::fonts`).
/// Not UI text: a font family.
pub const HEADLINE_FACE: &str = "Literata Display";
/// The big numbers of the cards of year in review (`.huge`): Geist SemiBold with the
/// letter spacing of `.huge` (-0.04 em) in its advances.
/// Not UI text: a font family.
pub const NUMBER_FACE: &str = "Geist Display";
/// The titles of the screens (`.h1`), and the other large titles and figures: Geist
/// SemiBold with the letter spacing of `.h1` (-0.02 em) in its advances.
/// Not UI text: a font family.
pub const TITLE_FACE: &str = "Geist Title";
/// The sentences of the introduction (`.say`): Geist Medium with the letter spacing of
/// `.say` (-0.01 em) in its advances.
/// Not UI text: a font family.
pub const SENTENCE_FACE: &str = "Geist Sentence";
/// The kicker of a card (`.kick` of the year in review and of the review card): 12.5/17
/// 600 in capitals, tracked 0.06 em. `KICKER.set` gives its letters; the review card draws
/// them at its own size.
pub const KICKER: TextStyle = TextStyle {
    family: UI_FACE,
    size: 12.5,
    line_height: 17.0,
    weight: 600.0,
    tracking: 0.06,
    uppercase: true,
};

pub mod ty {
    use super::{BOOK_FACE, HEADLINE_FACE, TITLE_FACE, TextStyle, UI_FACE};

    const fn style(family: &'static str, size: f32, line_height: f32, weight: f32) -> TextStyle {
        TextStyle {
            family,
            size,
            line_height,
            weight,
            tracking: 0.0,
            uppercase: false,
        }
    }

    /// `.h1`: the face of the titles has the letter spacing of -0.02 em in its advances.
    pub const H1: TextStyle = style(TITLE_FACE, 22.0, 28.0, 600.0);
    pub const H2: TextStyle = style(UI_FACE, 15.0, 22.0, 600.0);
    pub const H3: TextStyle = style(UI_FACE, 13.5, 20.0, 600.0);
    pub const BODY: TextStyle = style(UI_FACE, 13.5, 20.0, 400.0);
    pub const SM: TextStyle = style(UI_FACE, 12.5, 17.0, 400.0);
    pub const XS: TextStyle = style(UI_FACE, 11.5, 16.0, 400.0);
    /// The title of a book on its screen (`.btitle`).
    pub const BOOK_TITLE: TextStyle = style(HEADLINE_FACE, 42.0, 48.0, 500.0);
    /// The reader page (`.prose` at the default size).
    pub const PROSE: TextStyle = style(BOOK_FACE, 19.0, 31.0, 400.0);
    /// A highlight in the notebook and on the book screen (`.quote`).
    pub const QUOTE: TextStyle = style(BOOK_FACE, 17.0, 29.0, 400.0);
}

const HL_YELLOW: Rgba = 0xf2c230ff;
const HL_PINK: Rgba = 0xe8649eff;
const HL_BLUE: Rgba = 0x3f8ae0ff;
const HL_GREEN: Rgba = 0x4caf50ff;

/// The colours that depend on the scheme only. The accent fields are filled by
/// [`with_accent`].
const LIGHT: Colors = Colors {
    win: 0xffffffff,
    side: 0xf5f6f8ff,
    well: 0xf5f6f8ff,
    panel: 0xffffffff,
    hover: 0x0d10170d,
    press: 0x0d101717,
    line: 0xe7e9edff,
    ctrl: 0xffffffff,
    ctrl_line: 0x838a96ff,
    ink: 0x0d1017ff,
    ink_2: 0x5b6270ff,
    icon: 0x6b7280ff,
    accent: 0,
    accent_hi: 0,
    accent_lo: 0,
    on_accent: 0,
    accent_ink: 0,
    accent_wash: 0,
    accent_line: 0,
    sel: 0,
    positive: 0x0f7a45ff,
    positive_wash: 0xe2f4e9ff,
    negative: 0xc42a26ff,
    negative_wash: 0xfde8e7ff,
    warn: 0x8a5a00ff,
    warn_line: 0xefd8a3ff,
    warn_wash: 0xfff4dcff,
    star: 0xc27a00ff,
    cover_blank: 0xeceef2ff,
    seg: 0xeff1f4ff,
    scrim: 0x0d101752,
    find: 0x16181d29,
    reader_page: 0xffffffff,
    reader_ground: 0xeceef2ff,
    spine: 0x0d10170e,
    reader_ink: 0x16181dff,
    reader_ink_2: 0x5b6270ff,
    hl_yellow: HL_YELLOW,
    mark_yellow: 0xf6d34a99,
    hl_pink: HL_PINK,
    mark_pink: 0xf59ac099,
    hl_blue: HL_BLUE,
    mark_blue: 0x8cbcf599,
    hl_green: HL_GREEN,
    mark_green: 0x9bd88a99,
};

const DARK: Colors = Colors {
    win: 0x0f141dff,
    side: 0x0b0f16ff,
    well: 0x151b26ff,
    panel: 0x1a212dff,
    hover: 0xffffff0f,
    press: 0xffffff1a,
    line: 0x222a38ff,
    ctrl: 0x1b2230ff,
    ctrl_line: 0x67728aff,
    ink: 0xeef2f8ff,
    ink_2: 0x9ca7baff,
    icon: 0x9ca7baff,
    accent: 0,
    accent_hi: 0,
    accent_lo: 0,
    on_accent: 0,
    accent_ink: 0,
    accent_wash: 0,
    accent_line: 0,
    sel: 0,
    positive: 0x4ade80ff,
    positive_wash: 0x11291dff,
    negative: 0xfb7185ff,
    negative_wash: 0x3a1520ff,
    warn: 0xfcd34dff,
    warn_line: 0x5a4614ff,
    warn_wash: 0x33280cff,
    star: 0xfcd34dff,
    cover_blank: 0x1c2433ff,
    seg: 0x151b26ff,
    scrim: 0x0000008c,
    find: 0xdfe5ee33,
    reader_page: 0x141a26ff,
    reader_ground: 0x080b11ff,
    spine: 0x00000052,
    reader_ink: 0xdfe5eeff,
    reader_ink_2: 0x939eb2ff,
    hl_yellow: HL_YELLOW,
    mark_yellow: 0x9a7d1aa8,
    hl_pink: HL_PINK,
    mark_pink: 0x9a3d63a8,
    hl_blue: HL_BLUE,
    mark_blue: 0x2f5f9aa8,
    hl_green: HL_GREEN,
    mark_green: 0x3f7a35a8,
};

/// The accent colours: accent, accent-hi, accent-lo, on-accent, accent-ink,
/// accent-wash, accent-line, sel.
type AccentColors = [Rgba; 8];

fn accent_colors(dark: bool, accent: Accent) -> AccentColors {
    match (accent, dark) {
        (Accent::Cobalt, false) => [
            0x2f5bffff, 0x2449e0ff, 0x1f3fc7ff, 0xffffffff, 0x2448d8ff, 0xebf0ffff, 0x2f5bffff,
            0x2f5bff4f,
        ],
        (Accent::Cobalt, true) => [
            0x3b5fffff, 0x4f70ffff, 0x2f4fe0ff, 0xffffffff, 0x93a9ffff, 0x1a2550ff, 0x3b5fffff,
            0x3b5fff6b,
        ],
        (Accent::Mint, false) => [
            0x2dd4bfff, 0x22c3aeff, 0x14a897ff, 0x042420ff, 0x0f766eff, 0xe3f8f4ff, 0x0d9488ff,
            0x0d94884f,
        ],
        (Accent::Mint, true) => [
            0x2dd4bfff, 0x5eead4ff, 0x22b8a5ff, 0x042420ff, 0x5eead4ff, 0x0c2b29ff, 0x2dd4bfff,
            0x2dd4bf61,
        ],
        (Accent::Ember, false) => [
            0xff5a1fff, 0xf04e12ff, 0xd4430cff, 0x0c0c0dff, 0xb93a0bff, 0xfff0e9ff, 0xf04e12ff,
            0xff5a1f47,
        ],
        (Accent::Ember, true) => [
            0xff5a1fff, 0xff7a47ff, 0xe04a12ff, 0x0c0c0dff, 0xff9466ff, 0x36190eff, 0xff5a1fff,
            0xff5a1f66,
        ],
        (Accent::Lime, false) => [
            0xc8ff00ff, 0xb8ec00ff, 0xa3d400ff, 0x0a0a0aff, 0x4d6600ff, 0xf4ffd6ff, 0x5f8f00ff,
            0x5f8f004f,
        ],
        (Accent::Lime, true) => [
            0xc8ff00ff, 0xd6ff4dff, 0xb0e000ff, 0x0a0a0aff, 0xd4ff4dff, 0x26300bff, 0xc8ff00ff,
            0xc8ff004d,
        ],
        (Accent::Magenta, false) => [
            0xff2e88ff, 0xf0157aff, 0xd10f69ff, 0x0a0a0aff, 0xc4105eff, 0xffe9f2ff, 0xff2e88ff,
            0xff2e8847,
        ],
        (Accent::Magenta, true) => [
            0xff2e88ff, 0xff5aa1ff, 0xe01a72ff, 0x0a0a0aff, 0xff7ab3ff, 0x3a1226ff, 0xff2e88ff,
            0xff2e8866,
        ],
    }
}

fn with_accent(base: Colors, a: AccentColors) -> Colors {
    Colors {
        accent: a[0],
        accent_hi: a[1],
        accent_lo: a[2],
        on_accent: a[3],
        accent_ink: a[4],
        accent_wash: a[5],
        accent_line: a[6],
        sel: a[7],
        ..base
    }
}

pub fn colors(dark: bool, accent: Accent) -> Colors {
    with_accent(if dark { DARK } else { LIGHT }, accent_colors(dark, accent))
}

/// The tokens of the page colour Sepia over Light (`.rd-win.sepia`, `tokens.json`).
const SEPIA: Colors = Colors {
    reader_ground: 0xe7dcc5ff,
    reader_page: 0xf6efe0ff,
    reader_ink: 0x3a3025ff,
    reader_ink_2: 0x6f604eff,
    spine: 0x46321414,
    ink: 0x3a3025ff,
    ink_2: 0x6f604eff,
    icon: 0x7a6a55ff,
    line: 0xe2d6bdff,
    ctrl: 0xfbf6eaff,
    ctrl_line: 0xd3c5a9ff,
    panel: 0xfbf6eaff,
    well: 0xefe6d2ff,
    seg: 0xece2ccff,
    hover: 0x46321412,
    ..LIGHT
};

const LIGHT_SHADOWS: Shadows = Shadows {
    ctrl: &[Shadow::new(0.0, 1.0, 2.0, 0.0, 0x0d101712)],
    cover: &[
        Shadow::new(0.0, 1.0, 2.0, 0.0, 0x0d10171a),
        Shadow::new(0.0, 8.0, 20.0, -8.0, 0x0d10174d),
    ],
    pop: &[
        Shadow::new(0.0, 18.0, 40.0, -12.0, 0x0d101747),
        Shadow::new(0.0, 0.0, 0.0, 1.0, 0x0d101714),
    ],
    sheet: &[
        Shadow::new(0.0, 30.0, 70.0, -20.0, 0x0d101773),
        Shadow::new(0.0, 0.0, 0.0, 1.0, 0x0d101714),
    ],
    page: &[
        Shadow::new(0.0, 1.0, 2.0, 0.0, 0x0d10170f),
        Shadow::new(0.0, 14.0, 34.0, -14.0, 0x0d101738),
    ],
};

const DARK_SHADOWS: Shadows = Shadows {
    ctrl: &[Shadow::new(0.0, 1.0, 2.0, 0.0, 0x00000066)],
    cover: &[
        Shadow::new(0.0, 1.0, 2.0, 0.0, 0x00000080),
        Shadow::new(0.0, 10.0, 24.0, -8.0, 0x000000b3),
    ],
    pop: &[
        Shadow::new(0.0, 18.0, 40.0, -12.0, 0x000000cc),
        Shadow::new(0.0, 0.0, 0.0, 1.0, 0xffffff17),
    ],
    sheet: &[
        Shadow::new(0.0, 30.0, 70.0, -20.0, 0x000000cc),
        Shadow::new(0.0, 0.0, 0.0, 1.0, 0xffffff17),
    ],
    page: &[
        Shadow::new(0.0, 0.0, 0.0, 1.0, 0xffffff0d),
        Shadow::new(0.0, 18.0, 44.0, -16.0, 0x000000d9),
    ],
};

const SEPIA_SHADOWS: Shadows = Shadows {
    page: &[
        Shadow::new(0.0, 1.0, 2.0, 0.0, 0x46321414),
        Shadow::new(0.0, 14.0, 34.0, -14.0, 0x46321447),
    ],
    ..LIGHT_SHADOWS
};

pub fn theme(dark: bool, accent: Accent) -> Theme {
    let shadow = if dark { DARK_SHADOWS } else { LIGHT_SHADOWS };
    build(colors(dark, accent), shadow, dark, accent)
}

pub fn sepia_theme(accent: Accent) -> Theme {
    let colors = with_accent(SEPIA, accent_colors(false, accent));
    build(colors, SEPIA_SHADOWS, false, accent)
}

fn build(c: Colors, shadow: Shadows, dark: bool, accent: Accent) -> Theme {
    Theme {
        accent,
        dark,
        colors: c,
        shadow,
        text: Type {
            // Not UI text: a font family.
            oblique: "Geist Oblique",
            display: ty::H1,
            display_weight: 600.0,
            body: ty::BODY,
            label: TextStyle {
                weight: 500.0,
                ..ty::SM
            },
            number: TextStyle {
                weight: 600.0,
                ..ty::SM
            },
            reader: ty::PROSE,
        },
        shape: Shape {
            control: 8.0,
            card: 12.0,
            cover: 4.0,
            sheet: 14.0,
            border: 1.0,
        },
        cover_shadow: shadow.cover,
        sheet_shadow: shadow.sheet,
        sheet_edge: None,
        popover_shadow: shadow.pop,
        rail: RailStyle {
            ground: c.side,
            edge: Some(Border::new(1.0, c.line)),
            on_fill: c.accent_wash,
            on_icon: c.accent_ink,
            on_label: c.accent_ink,
            on_edge: None,
            mark_radius: 8.0,
            brand: c.accent,
        },
        button: ButtonStyle {
            fill: Some(c.ctrl),
            edge: Some(c.ctrl_line),
            primary_edge: None,
            shadow: shadow.ctrl,
            primary_shadow: &[],
            label: None,
        },
        tab: TabStyle {
            radius: 7.0,
            on_fill: Some(c.ctrl),
            on_ink: c.ink,
            on_edge: Some(Border::new(1.0, c.ctrl_line)),
            on_underline: None,
            label: None,
        },
        search_fill: c.ctrl,
        search_edge: Some(Border::new(1.0, c.ctrl_line)),
        meter: MeterStyle {
            height: None,
            radius: 2.0,
            track: c.line,
            fill: c.accent_line,
            reader_fill: c.accent_line,
            edge: None,
        },
        subtabs: SubtabStyle {
            rule: Border::new(1.0, c.line),
            on_line: Border::new(2.0, c.accent_line),
            on_fill: None,
        },
        check_radius: 4.0,
        check_edge: Border::new(1.0, c.ctrl_line),
        check_on_edge: c.accent,
        square_switch: false,
        step_fill: c.accent,
        step_ink: c.on_accent,
        highlight_bar: 3.0,
        page_rule: None,
        sticker: None,
        spread_radius: 14.0,
        spread_edge: None,
        spread_shadow: shadow.page,
        field: FieldStyle {
            fill: c.ctrl,
            edge: Some(c.ctrl_line),
            changed_edge: Some(c.accent),
            dot: c.accent,
            square_dot: false,
            chip_ring: Some(c.ctrl_line),
            chip_edge: None,
            chip_label: None,
            rule: Border::new(1.0, c.line),
        },
        menu: MenuStyle {
            hover_fill: c.accent,
            hover_icon: c.on_accent,
        },
        lookup: LookupStyle {
            mark_fill: c.accent_wash,
            mark_line: c.accent_line,
            saved_fill: None,
            saved_ink: c.accent_ink,
            saved_edge: None,
            speaking_fill: c.accent_wash,
            speaking_ink: c.accent_ink,
            speaking_edge: None,
        },
        find: FindStyle {
            current_fill: c.find,
            current_line: c.accent_line,
            wash: c.accent_wash,
            square: false,
            place_tick: c.reader_ink,
            place_tick_size: (2.0, 12.0),
        },
        drop: DropStyle {
            edge: Border::new(2.0, c.accent_line),
            edge_radius: 16.0,
            refused_edge: c.ctrl_line,
            well_fill: c.accent_wash,
            well_ink: c.accent_ink,
            well_edge: None,
            well_radius: 10.0,
            refused_well_fill: c.well,
            pulse: c.accent_line,
        },
    }
}

/// `theme` with Stronger contrast (`docs/ui/accessibility.md`): the lines, the edges of the
/// controls, the icons, the secondary text, and the scrim in the colours of the section
/// `contrast` of `design/quire/tokens.json` (`.light.strong` and `.dark.strong` of
/// `quire.css`). The secondary text is almost as dark as the main text (`ink-2` 13:1 or
/// more on `win`), and the scrim behind a sheet is lighter. Without Stronger contrast,
/// `ctrl-line` and `accent-line` of the tokens meet 3:1.
pub fn stronger(theme: &Theme) -> Theme {
    let mut t = *theme;
    let (line, ctrl_line, icon) = if theme.dark {
        STRONG_DARK
    } else {
        STRONG_LIGHT
    };
    t.colors.line = line;
    t.colors.ctrl_line = ctrl_line;
    t.colors.icon = icon;
    (t.colors.ink_2, t.colors.scrim) = if theme.dark {
        STRONG_DARK_TEXT
    } else {
        STRONG_LIGHT_TEXT
    };
    t
}

/// The line, the edge of a control, and the icon colour with Stronger contrast.
const STRONG_LIGHT: (Rgba, Rgba, Rgba) = (0x8a919dff, 0x5b6270ff, 0x4b515dff);
const STRONG_DARK: (Rgba, Rgba, Rgba) = (0x6b7689ff, 0x9ca7baff, 0xc2cad8ff);
/// The secondary text and the scrim with Stronger contrast.
const STRONG_LIGHT_TEXT: (Rgba, Rgba) = (0x2a2f3aff, 0x0d101733);
const STRONG_DARK_TEXT: (Rgba, Rgba) = (0xdce2ecff, 0x00000066);

/// The theme of the page colour High contrast of the reader (`.rd-win.hc` of
/// `design/quire/quire.css`): pure black on pure white in Light, pure white on pure black
/// in Dark. A 1 px line of the ink edges the sheet and the popovers; the accent and the
/// highlight colours stay. Only the reader uses it.
pub fn high_contrast_theme(dark: bool, accent: Accent) -> Theme {
    let mut c = colors(dark, accent);
    let (paper, ink, well, line, ink_2, hover) = if dark {
        (
            0x000000ff, 0xffffffff, 0x141414ff, 0xa6a6a6ff, 0xe6e6e6ff, 0xffffff29,
        )
    } else {
        (
            0xffffffff, 0x000000ff, 0xf0f0f0ff, 0x595959ff, 0x1f1f1fff, 0x0000001a,
        )
    };
    c.reader_ground = paper;
    c.reader_page = paper;
    c.reader_ink = ink;
    c.reader_ink_2 = ink;
    c.spine = 0x00000000;
    c.win = paper;
    c.side = paper;
    c.panel = paper;
    c.well = well;
    c.ctrl = paper;
    c.ctrl_line = ink;
    c.line = line;
    c.ink = ink;
    c.ink_2 = ink_2;
    c.icon = ink;
    c.seg = paper;
    c.hover = hover;
    let shadow = if dark {
        HIGH_CONTRAST_DARK_SHADOWS
    } else {
        HIGH_CONTRAST_LIGHT_SHADOWS
    };
    build(c, shadow, dark, accent)
}

const HIGH_CONTRAST_LIGHT_SHADOWS: Shadows = Shadows {
    page: &[Shadow::new(0.0, 0.0, 0.0, 1.0, 0x000000ff)],
    // GPUI paints the last shadow on top: the opposite of CSS.
    pop: &[
        Shadow::new(0.0, 18.0, 40.0, -12.0, 0x0000004d),
        Shadow::new(0.0, 0.0, 0.0, 1.0, 0x000000ff),
    ],
    ..LIGHT_SHADOWS
};

const HIGH_CONTRAST_DARK_SHADOWS: Shadows = Shadows {
    page: &[Shadow::new(0.0, 0.0, 0.0, 1.0, 0xffffffff)],
    pop: &[
        Shadow::new(0.0, 18.0, 40.0, -12.0, 0x000000cc),
        Shadow::new(0.0, 0.0, 0.0, 1.0, 0xffffffff),
    ],
    ..DARK_SHADOWS
};
