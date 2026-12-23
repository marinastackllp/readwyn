//! The components of the screens, drawn in the active theme: text styles, buttons,
//! tabs, checkboxes, switches, progress lines, covers, menus. Each one follows its
//! class in the design system's `quire.css`.

use gpui::{
    AnyElement, Bounds, Corners, Div, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, SharedString, Styled, div, px,
};

use crate::theme::{Border, Rgba, TextStyle, Theme, color};

mod button;
mod controls;
mod cover;
mod field;
mod menu;
mod notice;
mod reveal;
mod skeleton;
mod tabs;

pub use button::*;
pub use controls::*;
pub use cover::*;
pub use field::*;
pub use menu::*;
pub use notice::*;
pub use reveal::*;
pub use skeleton::*;
pub use tabs::*;

pub fn c(value: Rgba) -> Hsla {
    color(value)
}

pub trait TextStyled: Styled + Sized {
    fn type_style(self, style: &TextStyle) -> Self {
        self.font_family(style.family)
            .text_size(px(style.size))
            .font_weight(FontWeight(style.weight))
            .line_height(px(style.line_height))
    }

    fn face(self, family: &'static str, size: f32, weight: f32) -> Self {
        self.font_family(family)
            .text_size(px(size))
            .font_weight(FontWeight(weight))
    }

    /// Tabular figures (`.tnum` of `quire.css`): each digit is as wide as the others, so
    /// that numbers under each other line up and a count that changes does not move.
    fn tnum(mut self) -> Self {
        let style = self.text_style().get_or_insert_with(Default::default);
        style.font_features = Some(tabular_figures());
        self
    }

    fn edge(self, border: Option<Border>) -> Self {
        match border {
            Some(b) => self.border(px(b.width)).border_color(c(b.color)),
            None => self,
        }
    }
}

impl<T: Styled + Sized> TextStyled for T {}

fn tabular_figures() -> gpui::FontFeatures {
    gpui::FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]))
}

/// The fill of a row of a list that scrolls in a round box, as the first child of the row.
/// The parent is `relative()`. The box clips to a rectangle (docs/ui/gpui.md, "Rounded
/// clips"), so the fill takes the round corners of the box where the row shows at its top
/// or its bottom, at each scroll offset. `radius` is the radius of the box less its line
/// of 1 px.
pub fn row_wash(color: crate::theme::Rgba, radius: f32) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        move |row, _, window, _| {
            let mut clip = window.content_mask().bounds;
            clip.origin.y += px(1.);
            clip.size.height -= px(2.);
            let (shown, corners) = wash_shape(row, clip, px(radius));
            if shown.size.height > px(0.) {
                window.paint_quad(gpui::fill(shown, c(color)).corner_radii(corners));
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The part of `row` inside `clip`, and the radii of its corners: `radius` where the part
/// ends at the top or the bottom of `clip`.
fn wash_shape(
    row: Bounds<Pixels>,
    clip: Bounds<Pixels>,
    radius: Pixels,
) -> (Bounds<Pixels>, Corners<Pixels>) {
    let shown = row.intersect(&clip);
    let near = |a: Pixels, b: Pixels| (a - b).abs() < px(0.5);
    let round = |at_end: bool| if at_end { radius } else { px(0.) };
    let top = round(near(shown.top(), clip.top()));
    let bottom = round(near(shown.bottom(), clip.bottom()));
    let corners = Corners {
        top_left: top,
        top_right: top,
        bottom_right: bottom,
        bottom_left: bottom,
    };
    (shown, corners)
}

/// A screen title.
pub fn display(t: &Theme, text: &str) -> Div {
    let style = t.text.display;
    div()
        .type_style(&style)
        .text_color(c(t.colors.ink))
        .whitespace_nowrap()
        .child(style.set(text))
}

pub fn label(t: &Theme, text: &str) -> Div {
    let style = t.text.label;
    div()
        .type_style(&style)
        .text_color(c(t.colors.ink_2))
        .whitespace_nowrap()
        .child(style.set(text))
}

/// Secondary text.
pub fn meta(t: &Theme) -> Div {
    div()
        .font_family(t.text.body.family)
        .text_size(px(13.))
        .font_weight(FontWeight(t.text.body.weight))
        .text_color(c(t.colors.ink_2))
}

/// Text in the number face at `size`, in the number weight.
pub fn number(t: &Theme, size: f32) -> Div {
    div()
        .tnum()
        .font_family(t.text.number.family)
        .text_size(px(size))
        .font_weight(FontWeight(t.text.number.weight))
}

/// Text in the number face at `size`, in the body weight.
pub fn number_meta(t: &Theme, size: f32) -> Div {
    div()
        .tnum()
        .font_family(t.text.number.family)
        .text_size(px(size))
        .font_weight(FontWeight(t.text.body.weight))
        .text_color(c(t.colors.ink_2))
}

/// The toolbar of a screen (`.tb`).
pub fn toolbar(t: &Theme, line: bool) -> Div {
    // On Linux, the empty parts of the toolbar move the window (`crate::chrome`).
    let d = crate::chrome::drag_area(div())
        .h(px(52.))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(10.))
        .pl(px(28.))
        .pr(px(24.));
    if line {
        d.border_b_1().border_color(c(t.colors.line))
    } else {
        d
    }
}

/// The title of a screen in its toolbar (`.h1`).
pub fn h1(t: &Theme, text: &str) -> Div {
    div()
        .flex_none()
        .type_style(&crate::theme::ty::H1)
        .text_color(c(t.colors.ink))
        .whitespace_nowrap()
        .child(text.to_owned())
}

/// A section title (`.h2`).
pub fn h2(t: &Theme, text: &str) -> Div {
    div()
        .type_style(&crate::theme::ty::H2)
        .text_color(c(t.colors.ink))
        .child(text.to_owned())
}

/// A small heading (`.h3`).
pub fn h3(t: &Theme, text: &str) -> Div {
    div()
        .type_style(&crate::theme::ty::H3)
        .text_color(c(t.colors.ink))
        .child(text.to_owned())
}

/// Secondary text (`.sm.muted`).
pub fn sm(t: &Theme) -> Div {
    div()
        .text_size(px(12.5))
        .line_height(px(17.))
        .text_color(c(t.colors.ink_2))
}

/// An old value, struck through (`s.old`, `.was s`): the text and its line in `ink-2`. A
/// site can give the text another colour, and the line stays `ink-2`: the old rating
/// "★★★★" of `SyncReview.dc.html` keeps the colour of the stars (`style="color:
/// var(--star)"`), and `s.old { text-decoration-color: var(--ink-2) }` keeps the line.
/// `text_decoration_color` of GPUI colours an underline, not the line through, so the
/// colour goes into the strikethrough itself.
pub fn struck(t: &Theme, text: &str) -> Div {
    let ink_2 = c(t.colors.ink_2);
    let mut old = div()
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_color(ink_2)
        .line_through();
    if let Some(line) = old
        .text_style()
        .as_mut()
        .and_then(|style| style.strikethrough.as_mut())
    {
        line.color = Some(ink_2);
    }
    old.child(text.to_owned())
}

pub trait OptionalChild: ParentElement + Sized {
    fn when_some_child(mut self, child: Option<impl IntoElement>) -> Self {
        if let Some(child) = child {
            self = self.child(child);
        }
        self
    }
}

impl<T: ParentElement + Sized> OptionalChild for T {}

/// True if `text` in the face fits in `width` on one line.
pub fn fits(
    window: &gpui::Window,
    text: &str,
    family: &'static str,
    size: f32,
    weight: f32,
    width: f32,
) -> bool {
    text_width(window, text, family, size, weight) <= width
}

/// The width of `text` in the face on one line. The shaped line uses the fallback faces,
/// so text in any script measures as it draws.
pub fn text_width(
    window: &gpui::Window,
    text: &str,
    family: &'static str,
    size: f32,
    weight: f32,
) -> f32 {
    font_width(window, text, family_font(family, weight), size)
}

/// [`text_width`] of a text with tabular figures ([`TextStyled::tnum`]).
pub fn tabular_width(
    window: &gpui::Window,
    text: &str,
    family: &'static str,
    size: f32,
    weight: f32,
) -> f32 {
    let font = gpui::Font {
        features: tabular_figures(),
        ..family_font(family, weight)
    };
    font_width(window, text, font, size)
}

fn family_font(family: &'static str, weight: f32) -> gpui::Font {
    gpui::Font {
        family: family.into(),
        weight: FontWeight(weight),
        ..gpui::font(family)
    }
}

fn font_width(window: &gpui::Window, text: &str, font: gpui::Font, size: f32) -> f32 {
    let run = gpui::TextRun {
        len: text.len(),
        font,
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size),
        &[run],
        None,
    );
    f32::from(line.width)
}

/// How many of the longest texts of a column [`widest_text`] measures: the widest text is
/// nearly always among the longest by letters, and a library of thousands of books does
/// not measure each of its titles.
pub const MEASURED_TEXTS: usize = 24;

/// The width of the widest of `texts` in the face on one line. Only the
/// [`MEASURED_TEXTS`] longest texts by letters are measured.
pub fn widest_text(
    window: &gpui::Window,
    texts: Vec<String>,
    family: &'static str,
    size: f32,
    weight: f32,
) -> f32 {
    widest_of(texts, |text| text_width(window, text, family, size, weight))
}

/// [`widest_text`] of texts with tabular figures ([`TextStyled::tnum`]).
pub fn widest_tabular(
    window: &gpui::Window,
    texts: Vec<String>,
    family: &'static str,
    size: f32,
    weight: f32,
) -> f32 {
    widest_of(texts, |text| {
        tabular_width(window, text, family, size, weight)
    })
}

fn widest_of(mut texts: Vec<String>, measure: impl Fn(&str) -> f32) -> f32 {
    texts.sort_by_key(|text| std::cmp::Reverse(text.chars().count()));
    texts.dedup();
    texts
        .iter()
        .take(MEASURED_TEXTS)
        .map(|text| measure(text))
        .fold(0., f32::max)
}

/// The width of the widest part of `text` that a line never breaks inside
/// (`ryn_text::line_break::unbreakable_parts`), in the face on one line: the narrowest
/// column in which `text` wraps without a break inside a word. A Japanese text is not one
/// long word.
pub fn widest_word_width(
    window: &gpui::Window,
    text: &str,
    family: &'static str,
    size: f32,
    weight: f32,
) -> f32 {
    ryn_text::line_break::unbreakable_parts(text)
        .into_iter()
        .map(|(_, word)| text_width(window, word, family, size, weight))
        .fold(0., f32::max)
}

/// The keyboard focus ring. GPUI has no outline, so the ring is a box over the element's
/// parent, which must be relative. GPUI draws the ring of other elements itself
/// ([`crate::theme::focus_ring`]). A cover draws the ring with this, because the tile is
/// wider than the cover.
pub fn focus_ring(t: &Theme, radius: f32) -> Div {
    div()
        .absolute()
        .top(px(-4.))
        .left(px(-4.))
        .right(px(-4.))
        .bottom(px(-4.))
        .rounded(px(if radius > 0. { radius + 4. } else { 0. }))
        .border_2()
        .border_color(c(t.colors.accent_line))
}

/// A hairline rule (`border-top: 1px solid var(--line)`).
pub fn rule(t: &Theme) -> Div {
    div().h(px(1.)).flex_none().bg(c(t.colors.line))
}

/// The thin upright line between two groups of a bar (`.vsep`).
pub fn vsep(t: &Theme) -> Div {
    div()
        .debug_selector(|| "vsep".into())
        .flex_none()
        .w(px(1.))
        .h(px(18.))
        .mx(px(4.))
        .bg(c(t.colors.line))
}

/// The width of the label column of a detail row (`.dl`).
pub const DL_LABEL: f32 = 150.0;

/// A row of details (`.dl`).
pub fn dl_row(t: &Theme, label: &str, value: impl IntoElement, action: Option<AnyElement>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .min_h(px(44.))
        .py(px(10.))
        .border_t_1()
        .border_color(c(t.colors.line))
        .child(
            div()
                .w(px(DL_LABEL))
                .flex_none()
                .text_color(c(t.colors.ink_2))
                .child(label.to_owned()),
        )
        .child(div().flex_1().min_w_0().child(value))
        .when_some_child(action.map(|a| div().flex_none().child(a)))
}

/// A list with a frame (`.lst`).
pub fn list(t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .border_1()
        .border_color(c(t.colors.line))
        .rounded(px(10.))
        .overflow_hidden()
}

/// A row of a list (`.lst .row`).
pub fn list_row(t: &Theme, first: bool) -> Div {
    let row = div()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(14.))
        .py(px(10.));
    if first {
        row
    } else {
        row.border_t_1().border_color(c(t.colors.line))
    }
}

/// The text column of a list row (`.row .tx`).
pub fn row_text() -> Div {
    div().flex_1().min_w_0().flex().flex_col()
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
