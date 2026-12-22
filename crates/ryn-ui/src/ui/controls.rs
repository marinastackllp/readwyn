//! The small controls: the status dot, the key hint, the checkbox, the switch, the radio
//! button, the progress bar, the connected marker, and the rating stars.

use gpui::{
    A11y, A11yNumber, Div, ElementId, FontWeight, InteractiveElement, ParentElement, Role,
    SharedString, Stateful, Styled, div, px,
};
use ryn_api::ReadingStatus;

use super::button::{faded, over};
use super::{OptionalChild, c};
use crate::assets::{Icon, icon};
use crate::theme::{Rgba, Theme};

/// The colour of the dot of a reading status.
pub fn status_dot(t: &Theme, status: ReadingStatus) -> Rgba {
    match status {
        ReadingStatus::CurrentlyReading => t.colors.accent_line,
        ReadingStatus::Read => t.colors.positive,
        ReadingStatus::DidNotFinish => t.colors.negative,
        ReadingStatus::ToRead | ReadingStatus::NextUp => t.colors.ctrl_line,
    }
}

/// The shape of a reading status (`.stm`, `LibraryShapes.dc.html`), 12 × 12 px, in the
/// colour of the status: the reading status shows a shape next to its colour. The
/// strip under a cover always shows it; the list shows it while "Shapes, not only
/// colours" is on. A screen reader hears the status in the words of its row.
pub fn status_shape(t: &Theme, status: ReadingStatus) -> gpui::Svg {
    let (shape, color) = match status {
        ReadingStatus::CurrentlyReading => (Icon::StatusReading, t.colors.accent_line),
        ReadingStatus::Read => (Icon::StatusRead, t.colors.positive),
        ReadingStatus::NextUp => (Icon::StatusNext, t.colors.ink_2),
        ReadingStatus::ToRead => (Icon::StatusToRead, t.colors.ink_2),
        ReadingStatus::DidNotFinish => (Icon::StatusStopped, t.colors.negative),
    };
    icon(shape, 12., c(color)).flex_none()
}

/// A key hint (`.kbd`).
pub fn kbd(t: &Theme, text: &str) -> Div {
    div()
        .flex_none()
        .ml_auto()
        .px(px(5.))
        .rounded(px(5.))
        .border_1()
        .border_color(c(t.colors.line))
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight(500.))
        .text_color(c(t.colors.ink_2))
        .child(crate::keys::label(text))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Check {
    Off,
    On,
    Mixed,
}

/// A checkbox (`.cb`). It shows a bar when some of its rows are on. A screen reader hears
/// a check box with its state.
pub fn check(t: &Theme, state: Check) -> Div {
    let a11y = A11y::new(Role::CheckBox);
    let a11y = match state {
        Check::Off => a11y.toggled(false),
        Check::On => a11y.toggled(true),
        Check::Mixed => a11y.mixed(),
    };
    let d = div()
        .a11y(a11y)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(16.))
        .rounded(px(4.));
    match state {
        Check::Off => d
            .bg(c(t.colors.ctrl))
            .border_1()
            .border_color(c(t.colors.ctrl_line)),
        Check::On => d
            .bg(c(t.colors.accent))
            .child(icon(Icon::Check, 12., c(t.colors.on_accent))),
        Check::Mixed => d.bg(c(t.colors.accent)).child(
            div()
                .w(px(8.))
                .h(px(2.))
                .rounded(px(1.))
                .bg(c(t.colors.on_accent)),
        ),
    }
}

/// A switch (`.sw`). A screen reader hears a switch with its state.
pub fn switch(t: &Theme, id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    switch_track(t, id, on).cursor_pointer()
}

/// A switch that is off and takes no click, for example while its value loads
/// (`.sw.inactive`). A screen reader hears it as off and unavailable. A browser fades the
/// whole switch as one picture, so the knob covers its track. The opacity of GPUI fades
/// each layer, and the track then shows through the knob (docs/ui/gpui.md, "Opacity of a
/// group"): the knob takes its faded colour over `win`, the ground of these switches.
pub fn switch_inactive(t: &Theme, id: impl Into<ElementId>) -> Stateful<Div> {
    let knob = over(faded(SWITCH_KNOB), t.colors.win);
    let shadow = faded(SWITCH_SHADOW);
    switch_drawn(id, false, faded(t.colors.ctrl_line), knob, shadow)
        .a11y(A11y::new(Role::Switch).toggled(false).disabled(true))
}

fn switch_track(t: &Theme, id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    let track = if on {
        t.colors.accent_line
    } else {
        t.colors.ctrl_line
    };
    switch_drawn(id, on, track, SWITCH_KNOB, SWITCH_SHADOW)
}

const SWITCH_KNOB: Rgba = 0xffffffff;
const SWITCH_SHADOW: Rgba = 0x00000040;

fn switch_drawn(
    id: impl Into<ElementId>,
    on: bool,
    track: Rgba,
    knob: Rgba,
    shadow: Rgba,
) -> Stateful<Div> {
    div()
        .id(id)
        .a11y(A11y::new(Role::Switch).toggled(on))
        .relative()
        .flex_none()
        .w(px(36.))
        .h(px(22.))
        .rounded_full()
        .bg(c(track))
        .child(
            div()
                .absolute()
                .top(px(2.))
                .left(px(if on { 16. } else { 2. }))
                .size(px(18.))
                .rounded_full()
                .bg(c(knob))
                .shadow(crate::theme::shadows(&[crate::theme::Shadow::new(
                    0.0, 1.0, 2.0, 0.0, shadow,
                )])),
        )
}

/// A progress bar (`.bar`) whose node has the name `name` for a screen reader: what goes on
/// ("Downloading Open English WordNet"). A bar without a name says only "2 percent", so no
/// constructor makes a bar without a name: a bar that a screen reader must not hear is
/// [`meter_hidden`].
pub fn meter(t: &Theme, percent: f32, height: f32, name: impl Into<SharedString>) -> Div {
    meter_of(
        t,
        percent,
        height,
        A11y::labeled(Role::ProgressIndicator, name),
    )
}

/// A progress bar (`.bar`) that is hidden from the tree for screen readers: another node
/// already says its value (the name of its row, a text beside it, or a second bar of the
/// same job). Orca said each change of the value of a second bar twice.
pub fn meter_hidden(t: &Theme, percent: f32, height: f32) -> Div {
    meter_of(t, percent, height, A11y::new(Role::ProgressIndicator)).a11y_hidden()
}

fn meter_of(t: &Theme, percent: f32, height: f32, a11y: A11y) -> Div {
    let share = (percent / 100.).clamp(0., 1.);
    let radius = height / 2.;
    div()
        .a11y(a11y.number(A11yNumber {
            value: f64::from(share * 100.),
            min: 0.,
            max: 100.,
            step: None,
        }))
        .h(px(height))
        .rounded(px(radius))
        .bg(c(t.colors.line))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(share))
                .bg(c(t.colors.accent_line))
                .rounded(px(radius)),
        )
}

/// A connected marker (`.live`).
pub fn live(t: &Theme, text: &str, size: f32) -> Div {
    div()
        .a11y(A11y::new(Role::Status))
        .flex()
        .items_center()
        .gap(px(7.))
        .text_color(c(t.colors.ink_2))
        .text_size(px(size))
        .child(
            div()
                .flex_none()
                .size(px(7.))
                .rounded_full()
                .bg(c(t.colors.positive)),
        )
        .child(text.to_owned())
}

/// The width and height of the box of one rating star. The width is the pitch of
/// the stars: a 14 px glyph and 2 px of letter-spacing. The box takes the click, the
/// boxes touch, and every star has the same box, so a star in part does not move the others.
pub const STAR_BOX: (f32, f32) = (16., 24.);

/// The width of the glyph of one rating star.
const STAR_GLYPH: f32 = 14.;

/// One rating star in a box of [`STAR_BOX`]. A star in part is on from its left edge: a
/// quarter, a half, or three quarters of the glyph. The 2 px of letter-spacing come before
/// the glyph, so the last star ends at the end of the row.
pub fn star(t: &Theme, fill: ryn_view::state::Star) -> Div {
    let (width, height) = STAR_BOX;
    let glyph = |colour: Rgba| {
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(STAR_GLYPH))
            .h(px(height))
            .text_color(c(colour))
            .child("★")
    };
    let base = if fill.is_full() {
        t.colors.star
    } else {
        t.colors.ctrl_line
    };
    div()
        .a11y_hidden()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .child(
            div()
                .relative()
                .ml(px(width - STAR_GLYPH))
                .w(px(STAR_GLYPH))
                .h(px(height))
                .child(glyph(base))
                .when_some_child(fill.is_part().then(|| {
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .w(px(STAR_GLYPH * fill.share()))
                        .h(px(height))
                        .overflow_hidden()
                        .child(glyph(t.colors.star))
                })),
        )
}

/// The width of the five stars of [`stars_text`]. The width of the text "★★★★★" is not it.
pub fn stars_width(size: f32) -> f32 {
    5. * size + 4. * STARS_GAP
}

/// A rating as a line of stars (`.star`). A star in part is as the stars of the Review
/// tab draw it. Each star is the icon [`Icon::Star`], `size` px wide, 1 px apart (the
/// `letter-spacing` of `.star`): the glyph ★ of the boards comes from a fallback font,
/// about 10 px wide at 13 px on Linux and 13 px on macOS. A screen reader hears a picture
/// with the rating in words. The stars of the review are one slider.
pub fn stars_text(t: &Theme, rating: Option<u8>, size: f32) -> Div {
    let glyph = |colour: Rgba| icon(Icon::Star, star_glyph(size), c(colour));
    let cell = || {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(size))
            .h(px(size + 4.))
    };
    let mut d = div()
        .a11y(A11y::labeled(
            Role::Image,
            ryn_view::format::rating_words(rating),
        ))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(STARS_GAP))
        .h(px(size + 4.));
    for star in ryn_view::state::stars(rating) {
        d = d.child(if star.is_full() {
            cell().child(glyph(t.colors.star))
        } else if !star.is_part() {
            cell().child(glyph(t.colors.ctrl_line))
        } else {
            // The star in `ctrl-line` fills the cell; the star in `star` over it shows
            // through the left part of the glyph only: the margin of the cell beside the
            // glyph, and the share of the glyph that is on.
            let margin = (size - star_glyph(size)) / 2.;
            cell()
                .debug_selector(|| "star-part-of".into())
                .relative()
                .child(glyph(t.colors.ctrl_line))
                .child(
                    cell()
                        .debug_selector(|| "star-part".into())
                        .absolute()
                        .top_0()
                        .left_0()
                        .w(px(margin + star_glyph(size) * star.share()))
                        .justify_start()
                        .overflow_hidden()
                        .child(
                            div()
                                .flex()
                                .flex_none()
                                .items_center()
                                .justify_center()
                                .w(px(size))
                                .h(px(size + 4.))
                                .child(glyph(t.colors.star)),
                        ),
                )
        });
    }
    d
}

/// The space between two stars of [`stars_text`]: the 1 px `letter-spacing` of `.star`.
const STARS_GAP: f32 = 1.;

/// The size of the icon of a star in a line of stars at `size` px: the ink of the glyph
/// ★ fills about nine tenths of its em.
fn star_glyph(size: f32) -> f32 {
    (size * 0.9).round()
}

/// A choice of one (`.rd`). A screen reader hears a radio button with its state.
pub fn radio(t: &Theme, on: bool) -> Div {
    let d = div()
        .a11y(A11y::new(Role::RadioButton).toggled(on))
        .flex_none()
        .size(px(16.))
        .mt(px(2.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center();
    if on {
        d.bg(c(t.colors.accent))
            .child(div().size(px(6.)).rounded_full().bg(c(t.colors.on_accent)))
    } else {
        d.bg(c(t.colors.ctrl))
            .border_1()
            .border_color(c(t.colors.ctrl_line))
    }
}

/// A row of a list with a switch (`.swr`): the name, a line that explains it, an optional
/// note on the setting of the system that the choice starts from (`.sysn`), and the
/// switch at the right. The site adds the click, on the row. Settings › Accessibility and
/// the first-run sheet share it (`SettingsAccessibility.dc.html`,
/// `FirstRunAccessibility.dc.html`). A screen reader hears one switch: its name, its
/// state, and its explanation as the description; the parts in it are hidden.
pub fn switch_row(
    t: &Theme,
    id: impl Into<ElementId>,
    name: &str,
    text: &str,
    system: Option<&str>,
    on: bool,
    first: bool,
) -> Stateful<Div> {
    let id = id.into();
    let colors = &t.colors;
    let mut tx = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(div().font_weight(FontWeight(500.)).child(name.to_owned()))
        .child(super::sm(t).child(text.to_owned()));
    if let Some(system) = system {
        tx = tx.child(
            // The note wraps beside its icon: a translation can be longer than its line
            // (docs/ui/gpui.md, "Text that sizes its parent"). The icon stays at the
            // middle of the first line.
            div()
                .flex()
                .items_start()
                .gap(px(6.))
                .mt(px(4.))
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(c(colors.ink_2))
                .child(icon(Icon::Display, 12., c(colors.icon)).mt(px(2.)))
                .child(div().flex_1().min_w_0().child(system.to_owned())),
        );
    }
    // The row is the switch for a screen reader: its name, its state, and its
    // explanation (with the note of the system setting) as the description.
    let description = match system {
        Some(system) => ryn_text::join_sentences([text, system]),
        None => text.to_owned(),
    };
    let row = div()
        .id(id.clone())
        .a11y(
            A11y::labeled(Role::Switch, name.to_owned())
                .description(description)
                .toggled(on),
        )
        .flex()
        .items_start()
        .gap(px(16.))
        .px(px(16.))
        .py(px(12.))
        .cursor_pointer()
        .child(tx.a11y_hidden())
        .child(
            div()
                .mt(px(1.))
                .a11y_hidden()
                .child(switch(t, (id, "switch"), on)),
        );
    if first {
        row
    } else {
        row.border_t_1().border_color(c(colors.line))
    }
}

#[cfg(test)]
#[path = "controls_tests.rs"]
mod tests;
