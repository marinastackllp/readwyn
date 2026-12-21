//! The theme of the app: the design system Quire, in a colour scheme (light or dark)
//! and an accent.
//!
//! The colours come from `assets/design/tokens.json`, a copy of
//! `design/quire/tokens.json`; a test checks every colour against it. The type, the
//! shapes, and the shadows come from `design/quire/quire.css`. GPUI cannot draw some CSS
//! effects as they are; [`TextStyle`] and [`Shadow`] note the equivalent that the UI draws.

use std::sync::LazyLock;

use gpui::{App, BoxShadow, Global, Hsla, SharedString, WindowAppearance, point, px, rgba};
use ryn_api::{Accent, Appearance, HighlightColor, Scheme};
use unicode_segmentation::UnicodeSegmentation;

mod quire;

pub use quire::{BOOK_FACE, HEADLINE_FACE, KICKER, NUMBER_FACE, TITLE_FACE, UI_FACE, ty};

/// A colour as `0xRRGGBBAA`.
pub type Rgba = u32;

/// The colour tokens of Quire (`quire.css`, `tokens.json`). Every scheme and accent has
/// the same names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colors {
    pub win: Rgba,
    pub side: Rgba,
    pub well: Rgba,
    pub panel: Rgba,
    pub hover: Rgba,
    pub press: Rgba,
    pub line: Rgba,
    pub ctrl: Rgba,
    pub ctrl_line: Rgba,
    pub ink: Rgba,
    pub ink_2: Rgba,
    pub icon: Rgba,
    pub accent: Rgba,
    /// The primary button under the pointer.
    pub accent_hi: Rgba,
    /// The primary button while it is pressed.
    pub accent_lo: Rgba,
    pub on_accent: Rgba,
    /// Accent text on the ground.
    pub accent_ink: Rgba,
    pub accent_wash: Rgba,
    /// Thin accent marks on the ground: progress, tracks, switches, rings, underlines.
    pub accent_line: Rgba,
    /// The selection on the reader page: a fill of its own, so a selection never reads as a
    /// highlight colour.
    pub sel: Rgba,
    pub positive: Rgba,
    pub positive_wash: Rgba,
    pub negative: Rgba,
    pub negative_wash: Rgba,
    pub warn: Rgba,
    pub warn_line: Rgba,
    pub warn_wash: Rgba,
    pub star: Rgba,
    pub cover_blank: Rgba,
    pub seg: Rgba,
    pub scrim: Rgba,
    pub find: Rgba,
    pub reader_page: Rgba,
    pub reader_ground: Rgba,
    pub spine: Rgba,
    pub reader_ink: Rgba,
    pub reader_ink_2: Rgba,
    pub hl_yellow: Rgba,
    pub mark_yellow: Rgba,
    pub hl_pink: Rgba,
    pub mark_pink: Rgba,
    pub hl_blue: Rgba,
    pub mark_blue: Rgba,
    pub hl_green: Rgba,
    pub mark_green: Rgba,
}

/// The highlight swatches. They are user data shared with the Kobo, so they are the
/// same in every theme.
pub const HL_YELLOW: Rgba = 0xf2c230ff;
pub const HL_PINK: Rgba = 0xe8649eff;
pub const HL_BLUE: Rgba = 0x3f8ae0ff;
pub const HL_GREEN: Rgba = 0x4caf50ff;

impl Colors {
    pub fn swatch(&self, color: HighlightColor) -> Rgba {
        match color {
            HighlightColor::Yellow => self.hl_yellow,
            HighlightColor::Pink => self.hl_pink,
            HighlightColor::Blue => self.hl_blue,
            HighlightColor::Green => self.hl_green,
        }
    }

    /// The fill of a highlight behind words on the reader page (`mark-*`).
    pub fn mark(&self, color: HighlightColor) -> Rgba {
        match color {
            HighlightColor::Yellow => self.mark_yellow,
            HighlightColor::Pink => self.mark_pink,
            HighlightColor::Blue => self.mark_blue,
            HighlightColor::Green => self.mark_green,
        }
    }
}

/// A text style: a face, a size, and a line height in pixels.
///
/// GPUI has no letter spacing. A positive `tracking` (in ems) puts hair spaces between
/// the letters (see [`tracked`]); a negative one draws as no tracking.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextStyle {
    pub family: &'static str,
    pub size: f32,
    pub line_height: f32,
    pub weight: f32,
    pub tracking: f32,
    pub uppercase: bool,
}

impl TextStyle {
    pub fn set(&self, text: &str) -> SharedString {
        let text = if self.uppercase {
            text.to_uppercase()
        } else {
            text.to_owned()
        };
        tracked(&text, self.tracking).into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Type {
    pub display: TextStyle,
    pub display_weight: f32,
    pub body: TextStyle,
    pub label: TextStyle,
    pub number: TextStyle,
    pub reader: TextStyle,
    /// The body face slanted, at the body weight: the grammar labels of the lookup
    /// popover. The design system's previews slant the upright face, because they load
    /// no italic of it (`tools/make-fonts`).
    pub oblique: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    pub control: f32,
    pub card: f32,
    pub cover: f32,
    pub sheet: f32,
    pub border: f32,
}

/// A box shadow (`x y blur spread colour`). Inset shadows of the CSS draw as borders.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: Rgba,
}

impl Shadow {
    pub const fn new(x: f32, y: f32, blur: f32, spread: f32, color: Rgba) -> Shadow {
        Shadow {
            x,
            y,
            blur,
            spread,
            color,
        }
    }

    pub const fn hard(offset: f32, color: Rgba) -> Shadow {
        Shadow::new(offset, offset, 0.0, 0.0, color)
    }
}

/// The box shadows of GPUI for `list`. CSS draws a blur radius `b` as a Gaussian with a
/// standard deviation of `b / 2`; GPUI takes its blur radius as the standard deviation
/// (`docs/ui/gpui.md`, "Blur of a shadow"). The radius of GPUI is half the radius of the
/// board, or the shadow spreads twice as far: a wide halo round a toast or a menu
/// (`a_shadow_blurs_as_the_css_of_the_board`).
pub fn shadows(list: &[Shadow]) -> Vec<BoxShadow> {
    list.iter()
        .map(|s| BoxShadow {
            color: color(s.color),
            offset: point(px(s.x), px(s.y)),
            blur_radius: px(s.blur / 2.0),
            spread_radius: px(s.spread),
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Border {
    pub width: f32,
    pub color: Rgba,
}

impl Border {
    pub const fn new(width: f32, color: Rgba) -> Border {
        Border { width, color }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RailStyle {
    pub ground: Rgba,
    pub edge: Option<Border>,
    pub on_fill: Rgba,
    pub on_icon: Rgba,
    pub on_label: Rgba,
    pub on_edge: Option<Border>,
    pub mark_radius: f32,
    pub brand: Rgba,
}

/// Buttons (`.btn`). The primary button always fills with the accent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonStyle {
    pub fill: Option<Rgba>,
    pub edge: Option<Rgba>,
    pub primary_edge: Option<Rgba>,
    pub shadow: &'static [Shadow],
    pub primary_shadow: &'static [Shadow],
    pub label: Option<TextStyle>,
}

/// The status tabs of the filter bar (`.tab`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabStyle {
    pub radius: f32,
    pub on_fill: Option<Rgba>,
    pub on_ink: Rgba,
    pub on_edge: Option<Border>,
    pub on_underline: Option<Border>,
    pub label: Option<TextStyle>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeterStyle {
    pub height: Option<f32>,
    pub radius: f32,
    pub track: Rgba,
    pub fill: Rgba,
    pub reader_fill: Rgba,
    pub edge: Option<Border>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubtabStyle {
    pub rule: Border,
    pub on_line: Border,
    pub on_fill: Option<Rgba>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StickerStyle {
    pub fill: Rgba,
    pub ink: Rgba,
    pub text: TextStyle,
    pub pad_x: f32,
    pub pad_top: f32,
    pub pad_bottom: f32,
    pub edge: Option<Border>,
    pub rotation: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldStyle {
    pub fill: Rgba,
    pub edge: Option<Rgba>,
    pub changed_edge: Option<Rgba>,
    pub dot: Rgba,
    pub square_dot: bool,
    pub chip_ring: Option<Rgba>,
    pub chip_edge: Option<Border>,
    pub chip_label: Option<TextStyle>,
    pub rule: Border,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MenuStyle {
    pub hover_fill: Rgba,
    pub hover_icon: Rgba,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LookupStyle {
    pub mark_fill: Rgba,
    pub mark_line: Rgba,
    pub saved_fill: Option<Rgba>,
    pub saved_ink: Rgba,
    pub saved_edge: Option<Border>,
    pub speaking_fill: Rgba,
    pub speaking_ink: Rgba,
    pub speaking_edge: Option<Border>,
}

/// Find in the book (`ReaderFind.dc.html`): the marks of a match.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FindStyle {
    pub current_fill: Rgba,
    pub current_line: Rgba,
    pub wash: Rgba,
    pub square: bool,
    pub place_tick: Rgba,
    pub place_tick_size: (f32, f32),
}

/// Files dragged over the window (`LibraryDrop.dc.html`), and the dropped books in the grid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DropStyle {
    pub edge: Border,
    pub edge_radius: f32,
    pub refused_edge: Rgba,
    pub well_fill: Rgba,
    pub well_ink: Rgba,
    pub well_edge: Option<Border>,
    pub well_radius: f32,
    pub refused_well_fill: Rgba,
    pub pulse: Rgba,
}

/// The shadows of Quire (`--sh-*`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shadows {
    pub ctrl: &'static [Shadow],
    pub cover: &'static [Shadow],
    pub pop: &'static [Shadow],
    pub sheet: &'static [Shadow],
    pub page: &'static [Shadow],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
    pub accent: Accent,
    pub dark: bool,
    pub colors: Colors,
    pub shadow: Shadows,
    pub text: Type,
    pub shape: Shape,
    pub cover_shadow: &'static [Shadow],
    pub cover_edge: Option<Border>,
    pub sheet_shadow: &'static [Shadow],
    pub sheet_edge: Option<Border>,
    pub popover_shadow: &'static [Shadow],
    pub rail: RailStyle,
    pub button: ButtonStyle,
    pub tab: TabStyle,
    pub search_fill: Rgba,
    pub search_edge: Option<Border>,
    pub meter: MeterStyle,
    pub subtabs: SubtabStyle,
    pub check_radius: f32,
    pub check_edge: Border,
    pub check_on_edge: Rgba,
    pub square_switch: bool,
    pub step_fill: Rgba,
    pub step_ink: Rgba,
    pub highlight_bar: f32,
    pub page_rule: Option<(f32, Border)>,
    pub sticker: Option<StickerStyle>,
    pub spread_radius: f32,
    pub spread_edge: Option<Border>,
    pub spread_shadow: &'static [Shadow],
    pub field: FieldStyle,
    pub menu: MenuStyle,
    pub lookup: LookupStyle,
    pub find: FindStyle,
    pub drop: DropStyle,
}

/// The ten themes of the app: each accent in light, then each accent in dark.
static THEMES: LazyLock<Vec<Theme>> = LazyLock::new(|| {
    [false, true]
        .into_iter()
        .flat_map(|dark| {
            Accent::ALL
                .into_iter()
                .map(move |accent| quire::theme(dark, accent))
        })
        .collect()
});

static STRONG_THEMES: LazyLock<Vec<Theme>> =
    LazyLock::new(|| THEMES.iter().map(quire::stronger).collect());

static SEPIA_THEMES: LazyLock<Vec<Theme>> =
    LazyLock::new(|| Accent::ALL.into_iter().map(quire::sepia_theme).collect());

/// The themes of the page colour High contrast: each accent in light, then in dark.
static HIGH_CONTRAST_THEMES: LazyLock<Vec<Theme>> = LazyLock::new(|| {
    [false, true]
        .into_iter()
        .flat_map(|dark| {
            Accent::ALL
                .into_iter()
                .map(move |accent| quire::high_contrast_theme(dark, accent))
        })
        .collect()
});

impl Theme {
    pub fn of(dark: bool, accent: Accent) -> &'static Theme {
        let index = Accent::ALL.iter().position(|a| *a == accent).unwrap_or(0);
        &THEMES[usize::from(dark) * Accent::ALL.len() + index]
    }

    /// The theme of the page colour Sepia of the reader: Light on warm paper, with the
    /// `accent` of the app. Only the reader uses it.
    pub fn sepia(accent: Accent) -> &'static Theme {
        let index = Accent::ALL.iter().position(|a| *a == accent).unwrap_or(0);
        &SEPIA_THEMES[index]
    }

    /// The theme of the page colour High contrast of the reader, in the scheme `dark`.
    pub fn high_contrast(dark: bool, accent: Accent) -> &'static Theme {
        let index = Accent::ALL.iter().position(|a| *a == accent).unwrap_or(0);
        &HIGH_CONTRAST_THEMES[usize::from(dark) * Accent::ALL.len() + index]
    }

    /// The theme of `dark` and `accent`, with Stronger contrast if `strong`.
    pub fn of_contrast(dark: bool, accent: Accent, strong: bool) -> &'static Theme {
        let index = usize::from(dark) * Accent::ALL.len()
            + Accent::ALL.iter().position(|a| *a == accent).unwrap_or(0);
        if strong {
            &STRONG_THEMES[index]
        } else {
            &THEMES[index]
        }
    }

    pub fn default_theme() -> &'static Theme {
        Theme::of(false, Accent::Cobalt)
    }

    pub fn reader_family(&self) -> &'static str {
        self.text.reader.family
    }
}

pub struct ActiveTheme(pub &'static Theme);

impl Global for ActiveTheme {}

pub fn active(cx: &App) -> &'static Theme {
    cx.try_global::<ActiveTheme>()
        .map(|t| t.0)
        .unwrap_or_else(Theme::default_theme)
}

pub fn activate(dark: bool, accent: Accent, cx: &mut App) {
    let theme = Theme::of_contrast(dark, accent, crate::a11y::stronger_contrast(cx));
    cx.set_global(ActiveTheme(theme));
    cx.set_global(focus_ring(theme));
    cx.refresh_windows();
}

/// The focus ring of a control that has the focus from the keyboard
/// (`design/quire/FocusRing.dc.html`): `accent-line`, 2 px wide, 2 px off the edge.
pub fn focus_ring(theme: &Theme) -> gpui::FocusRing {
    gpui::FocusRing {
        color: color(theme.colors.accent_line),
        width: px(FOCUS_RING_WIDTH),
        offset: px(FOCUS_RING_OFFSET),
    }
}

pub const FOCUS_RING_WIDTH: f32 = 2.0;
pub const FOCUS_RING_OFFSET: f32 = 2.0;

pub struct ActiveAppearance(pub Appearance);

impl Global for ActiveAppearance {}

pub fn appearance(cx: &App) -> Appearance {
    cx.try_global::<ActiveAppearance>()
        .map(|a| a.0)
        .unwrap_or_default()
}

pub fn is_dark(scheme: Scheme, cx: &App) -> bool {
    match scheme {
        Scheme::Light => false,
        Scheme::Dark => true,
        Scheme::System => matches!(
            cx.window_appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ),
    }
}

/// Makes `appearance` the appearance of the app: the theme of its scheme and accent.
/// Call it again when macOS changes its appearance.
pub fn apply(appearance: Appearance, cx: &mut App) {
    cx.set_global(ActiveAppearance(appearance));
    let dark = is_dark(appearance.scheme, cx);
    activate(dark, appearance.accent, cx);
}

pub fn color(value: Rgba) -> Hsla {
    rgba(value).into()
}

/// The advance of the hair space that `tools/make-fonts` adds to every bundled font,
/// in ems: 0.02 em in each bundled font.
pub const HAIR_SPACE_EM: f32 = 0.02;

/// `text` with letter spacing `em`: hair spaces (U+200A) between its letters, as many as
/// make up `em`, for a positive letter spacing: GPUI has no letter spacing. A letter spacing
/// that rounds to less than one hair space ([`HAIR_SPACE_EM`]) leaves the text unchanged,
/// and so does zero or negative tracking: a negative letter spacing needs a face of its own
/// (`TRACKING` of `tools/make-fonts/src/main.rs`).
///
/// A line breaks only where the text without the spacing breaks. GPUI may break a line
/// before any hair space, and an upper-case kicker in Polish broke inside its last word
/// ("KSIĄŻK" / "A"). A word joiner (U+2060) thus stands before each hair space, and the
/// spacing after a space goes before the space: GPUI breaks after the space, as in a text
/// without the spacing, and the next line starts with its first letter. The letters keep
/// their places: a word joiner has no width.
pub fn tracked(text: &str, em: f32) -> String {
    let count = (em / HAIR_SPACE_EM).round();
    if count < 1.0 {
        return text.to_owned();
    }
    let gap: String = "\u{2060}\u{200A}".repeat(count as usize);
    let graphemes: Vec<&str> = text.graphemes(true).collect();
    let mut out = String::with_capacity(text.len() + gap.len() * graphemes.len());
    let mut after_space = false;
    for (i, grapheme) in graphemes.iter().enumerate() {
        let space = grapheme.chars().all(char::is_whitespace);
        // The gap before a space, and the gap after it, which the space moved before it.
        if i > 0 && !after_space {
            out.push_str(&gap);
        }
        if space && i + 1 < graphemes.len() {
            out.push_str(&gap);
        }
        out.push_str(grapheme);
        after_space = space;
    }
    out
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "contrast_tests.rs"]
mod contrast_tests;
