use gpui::{
    A11y, A11yNumber, Div, ElementId, FontWeight, InteractiveElement, ParentElement, Role,
    SharedString, Stateful, Styled, div, px,
};
use ryn_api::ReadingStatus;

use super::button::{faded, over};
use super::{OptionalChild, c};
use crate::assets::{Icon, icon};
use crate::theme::{Rgba, Theme};

pub fn status_dot(t: &Theme, status: ReadingStatus) -> Rgba {
    match status {
        ReadingStatus::CurrentlyReading => t.colors.accent_line,
        ReadingStatus::Read => t.colors.positive,
        ReadingStatus::DidNotFinish => t.colors.negative,
        ReadingStatus::ToRead | ReadingStatus::NextUp => t.colors.ctrl_line,
    }
}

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

pub fn switch(t: &Theme, id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    switch_track(t, id, on).cursor_pointer()
}

/// The opacity of GPUI fades each layer, and the track would show through the knob: the knob takes
/// its faded colour over `win`, the ground of these switches.
pub fn switch_inactive(t: &Theme, id: impl Into<ElementId>) -> Stateful<Div> {
    let shadow = faded(SWITCH_SHADOW);
    switch_drawn(
        id,
        false,
        faded(t.colors.ctrl_line),
        inactive_knob(t),
        shadow,
    )
    .a11y(A11y::new(Role::Switch).toggled(false).disabled(true))
}

fn inactive_knob(t: &Theme) -> Rgba {
    over(faded(SWITCH_KNOB), t.colors.win)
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

pub fn meter(t: &Theme, percent: f32, height: f32, name: impl Into<SharedString>) -> Div {
    meter_of(
        t,
        percent,
        height,
        A11y::labeled(Role::ProgressIndicator, name),
    )
}

/// For a bar whose value another node already says: Orca said each change of a second bar twice.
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

pub const STAR_BOX: (f32, f32) = (16., 24.);

const STAR_GLYPH: f32 = 14.;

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

pub fn stars_width(size: f32) -> f32 {
    5. * size + 4. * STARS_GAP
}

/// Icons, not the glyph ★: it comes from a fallback font, about 10 px wide at 13 px on Linux and 13
/// px on macOS.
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

const STARS_GAP: f32 = 1.;

/// The ink of the glyph ★ fills about nine tenths of its em.
fn star_glyph(size: f32) -> f32 {
    (size * 0.9).round()
}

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
