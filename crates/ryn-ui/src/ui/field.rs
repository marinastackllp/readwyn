use gpui::prelude::FluentBuilder;
use gpui::{Div, FontWeight, InteractiveElement, ParentElement, SharedString, Styled, div, px};

use super::{OptionalChild, TextStyled, c, label};
use crate::theme::{Theme, shadows};

pub fn field(t: &Theme, focused: bool) -> Div {
    let colors = &t.colors;
    let d = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .h(px(32.))
        .pl(px(10.))
        .pr(px(8.))
        .rounded(px(8.))
        .bg(c(colors.ctrl))
        .border_1()
        .text_color(c(colors.ink_2))
        .text_size(px(13.5))
        .line_height(px(20.));
    if focused {
        d.border_color(c(colors.accent_line))
            .shadow(shadows(&[crate::theme::Shadow::new(
                0.,
                0.,
                0.,
                3.,
                colors.accent_wash,
            )]))
    } else {
        let hover = colors.ink_2;
        d.border_color(c(colors.ctrl_line))
            .shadow(shadows(t.shadow.ctrl))
            .hover(move |s| s.border_color(c(hover)))
    }
}

/// The parts of `field`: the padding, the icon and the gap after it, the edges, 1 px for the
/// rounding of the text, and the key with the gap before it.
pub fn field_width_for(window: &gpui::Window, t: &Theme, text: &str, kbd: Option<&str>) -> f32 {
    let family = t.text.body.family;
    let key = kbd.map_or(0., |kbd| {
        let label = crate::keys::label(kbd);
        8. + super::text_width(window, &label, family, 11., 500.).ceil() + 2. * 5. + 2.
    });
    super::text_width(window, text, family, 13.5, 400.).ceil() + 10. + 14. + 8. + 8. + 2. + 1. + key
}

pub fn field_label(t: &Theme, text: &str, changed: bool) -> Div {
    let style = &t.field;
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .when_some_child(changed.then(|| {
            div()
                .flex_none()
                .size(px(6.))
                .rounded(px(if style.square_dot { 0. } else { 3. }))
                .bg(c(style.dot))
        }))
        .child(label(t, text))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Well {
    Text,
    Small,
    Area,
    Chips,
}

pub fn well(t: &Theme, kind: Well, changed: bool) -> Div {
    let style = &t.field;
    let ctl = t.shape.control;
    let (radius, height) = match kind {
        Well::Text => (ctl, Some(36.)),
        Well::Small => (ctl, Some(30.)),
        Well::Area => (ctl.min(14.), None),
        Well::Chips => (ctl, None),
    };
    let edge = if changed {
        style.changed_edge.or(style.edge)
    } else {
        style.edge
    };
    let mut d = div()
        .relative()
        .flex()
        .w_full()
        .rounded(px(radius))
        .border(px(t.shape.border))
        .border_color(c(edge.unwrap_or(0)))
        .bg(c(if changed {
            t.colors.accent_wash
        } else {
            style.fill
        }))
        .text_color(c(t.colors.ink));
    d = match kind {
        Well::Text => d.items_center().px(px(12.)),
        Well::Small => d.items_center().px(px(10.)),
        Well::Area => d.min_h(px(96.)).px(px(12.)).py(px(9.)),
        Well::Chips => d
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .min_h(px(36.))
            .p(px(4.)),
    };
    if let Some(height) = height {
        d = d.h(px(height));
    }
    d
}

pub fn chip(t: &Theme, name: &str) -> Div {
    let style = &t.field;
    let mut d = div()
        .flex()
        .flex_none()
        .max_w_full()
        .min_w_0()
        .items_center()
        .gap(px(4.))
        .h(px(26.))
        .pl(px(10.))
        .pr(px(4.))
        .rounded(px(t.shape.control.min(13.)))
        .bg(c(t.colors.panel))
        .text_color(c(t.colors.ink))
        .edge(style.chip_edge);
    if let Some(ring) = style.chip_ring {
        d = d.shadow(shadows(&[crate::theme::Shadow::new(0., 0., 0., 1., ring)]));
    }
    let label = |text: SharedString| {
        div()
            .min_w_0()
            .overflow_hidden()
            .child(crate::fit::fit_text(text, 1))
    };
    match style.chip_label {
        Some(face) => d
            .face(face.family, face.size, face.weight)
            .child(label(face.set(name))),
        None => d
            .face(t.text.body.family, 13., 600.)
            .child(label(name.to_owned().into())),
    }
}

pub fn inp(t: &Theme, changed: bool, focused: bool) -> Div {
    let colors = &t.colors;
    let (fill, edge) = if changed {
        (colors.accent_wash, colors.accent)
    } else {
        (colors.ctrl, colors.ctrl_line)
    };
    let d = div()
        .relative()
        .flex()
        .items_center()
        .gap(px(8.))
        .w_full()
        .min_h(px(32.))
        .px(px(10.))
        .py(px(5.))
        .rounded(px(8.))
        .border_1()
        .border_color(c(if focused { colors.accent } else { edge }))
        .bg(c(fill))
        .text_color(c(colors.ink));
    if focused {
        d.shadow(shadows(&[crate::theme::Shadow::new(
            0.,
            0.,
            0.,
            3.,
            colors.accent_wash,
        )]))
    } else {
        d
    }
}

pub fn lbl(t: &Theme, text: &str, changed: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .mb(px(6.))
        .text_size(px(12.5))
        .line_height(px(17.))
        .font_weight(FontWeight(500.))
        .text_color(c(t.colors.ink_2))
        .when(changed, |d| {
            d.child(
                div()
                    .flex_none()
                    .size(px(6.))
                    .rounded_full()
                    .bg(c(t.colors.accent)),
            )
        })
        .child(text.to_owned())
}

pub fn tok(t: &Theme, name: &str) -> Div {
    tok_shell(t).child(tok_text(name))
}

/// The remove button says the name. As a loose text of the dialog, Orca reads the name in place of
/// the description of the dialog.
pub fn removable_tok(t: &Theme, name: &str) -> Div {
    tok_shell(t).child(tok_text(name).a11y_hidden())
}

fn tok_text(name: &str) -> Div {
    div()
        .min_w_0()
        .overflow_hidden()
        .child(crate::fit::fit_text(SharedString::from(name.to_owned()), 1))
}

fn tok_shell(t: &Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .max_w_full()
        .min_w_0()
        .items_center()
        .gap(px(4.))
        .h(px(22.))
        .pl(px(8.))
        .pr(px(4.))
        .rounded(px(6.))
        .bg(c(t.colors.well))
        .border_1()
        .border_color(c(t.colors.line))
        .text_size(px(12.5))
        .line_height(px(17.))
        .text_color(c(t.colors.ink))
}

pub fn format_badge(t: &Theme, text: &str) -> Div {
    div()
        .flex_none()
        .mr(px(8.))
        .px(px(6.))
        .rounded(px(5.))
        .bg(c(t.colors.well))
        .border_1()
        .border_color(c(t.colors.line))
        .text_size(px(11.))
        .line_height(px(18.))
        .font_weight(FontWeight(600.))
        .text_color(c(t.colors.ink_2))
        .child(crate::keys::label(text))
}

pub fn source_tag(t: &Theme, text: &str) -> Div {
    div()
        .flex_none()
        .ml_auto()
        .px(px(6.))
        .rounded(px(5.))
        .bg(c(t.colors.accent_wash))
        .text_size(px(11.))
        .line_height(px(16.))
        .font_weight(FontWeight(600.))
        .text_color(c(t.colors.accent_ink))
        .child(text.to_owned())
}
