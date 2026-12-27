use gpui::{
    AppContext, ClickEvent, Context, Div, ElementId, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div,
    px,
};

use super::{TextStyled, c};
use crate::assets::{Icon, icon};
use crate::theme::{Rgba, Theme, shadows};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Normal,
    Ghost,
    Danger,
    Link,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Small,
    Medium,
    Large,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Joined {
    Right,
    Left,
}

/// A button that removes a row of a list ignores a repeated click: the next row takes the place of
/// the removed one.
pub fn repeats(event: &ClickEvent) -> bool {
    event.click_count() > 1
}

impl Size {
    /// The height, the side padding, the text size, and the corner radius.
    pub fn metrics(self) -> (f32, f32, f32, f32) {
        match self {
            Size::Small => (28., 10., 12.5, 7.),
            Size::Medium => (32., 13., 13.5, 8.),
            Size::Large => (40., 18., 14., 10.),
        }
    }
}

pub struct Button {
    id: ElementId,
    kind: Kind,
    size: Size,
    icon: Option<(Icon, f32)>,
    label: Option<SharedString>,
    badge: Option<u32>,
    caret: Option<f32>,
    pressed: bool,
    menu_open: bool,
    on: bool,
    disabled: bool,
    full_width: bool,
    tooltip: Option<SharedString>,
    fitted_icon: bool,
    icon_px: Option<f32>,
    icon_ink: Option<Rgba>,
    joined: Option<Joined>,
    spoken: Option<SharedString>,
    label_max: Option<f32>,
}

pub fn small_button(id: impl Into<ElementId>, kind: Kind, label: &str) -> Button {
    button(id, kind).size(Size::Small).label(label.to_owned())
}

pub fn button(id: impl Into<ElementId>, kind: Kind) -> Button {
    Button {
        id: id.into(),
        kind,
        size: Size::Medium,
        icon: None,
        label: None,
        badge: None,
        caret: None,
        pressed: false,
        menu_open: false,
        on: false,
        disabled: false,
        full_width: false,
        tooltip: None,
        fitted_icon: false,
        icon_px: None,
        icon_ink: None,
        joined: None,
        spoken: None,
        label_max: None,
    }
}

impl Button {
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        if let Some((icon, _)) = self.icon {
            self.icon = Some((icon, Self::icon_size(size)));
        }
        self
    }

    fn icon_size(size: Size) -> f32 {
        match size {
            Size::Small => 13.,
            Size::Medium => 14.,
            Size::Large => 15.,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some((icon, Self::icon_size(self.size)));
        self
    }

    pub fn fitted_icon(mut self) -> Self {
        self.fitted_icon = true;
        self
    }

    fn alone_icon_size(&self) -> f32 {
        if let Some(size) = self.icon_px {
            size
        } else if self.fitted_icon {
            Self::icon_size(self.size)
        } else if matches!(self.icon, Some((Icon::More, _))) {
            16.
        } else {
            15.
        }
    }

    pub fn icon_px(mut self, size: f32) -> Self {
        self.icon_px = Some(size);
        self
    }

    pub fn icon_ink(mut self, ink: Rgba) -> Self {
        self.icon_ink = Some(ink);
        self
    }

    fn label_icon_size(&self, size: f32) -> f32 {
        self.icon_px.unwrap_or(size)
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// For a name that no text of the app limits. A longer label ends with "…", so give
    /// [`Button::spoken`] too.
    pub fn label_max(mut self, width: f32) -> Self {
        self.label_max = Some(width);
        self
    }

    pub fn badge(mut self, count: u32) -> Self {
        self.badge = (count > 0).then_some(count);
        self
    }

    pub fn caret(mut self) -> Self {
        self.caret = Some(12.);
        self
    }

    pub fn caret_of(mut self, size: f32) -> Self {
        self.caret = Some(size);
        self
    }

    /// The drawn label is hidden from a screen reader: as a text of its own, Orca said it as the
    /// description of the dialog.
    pub fn spoken(mut self, name: impl Into<SharedString>) -> Self {
        self.spoken = Some(name.into());
        self
    }

    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn menu_open(mut self, open: bool) -> Self {
        self.menu_open = open;
        self
    }

    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    pub fn joined(mut self, side: Joined) -> Self {
        self.joined = Some(side);
        self
    }

    fn chevron_alone(&self) -> bool {
        self.label.is_none() && self.icon.is_none() && self.caret.is_some()
    }

    pub fn one_line_width(&self, window: &gpui::Window, t: &Theme) -> f32 {
        let (_, pad, size, _) = self.size.metrics();
        let weight = if self.kind == Kind::Primary {
            600.
        } else {
            500.
        };
        let icon = self.icon.map(|(_, s)| self.label_icon_size(s));
        let label = self
            .label
            .as_ref()
            .map(|label| super::text_width(window, label, t.text.body.family, size, weight).ceil());
        let parts: Vec<f32> = [icon, label, self.caret].into_iter().flatten().collect();
        let gaps = parts.len().saturating_sub(1) as f32 * 7.;
        parts.iter().sum::<f32>() + gaps + 2. * side_padding(self.kind, self.size, pad) + 2.
    }

    pub fn build(self, t: &Theme) -> Stateful<Div> {
        let colors = &t.colors;
        let alone_icon = self.alone_icon_size();
        let (height, pad, size, radius) = self.size.metrics();
        let (mut fill, mut ink, mut edge, mut shadow, weight) = match self.kind {
            Kind::Primary => (
                Some(colors.accent),
                colors.on_accent,
                Some(colors.accent),
                &[][..],
                600.,
            ),
            Kind::Normal => (
                Some(colors.ctrl),
                colors.ink,
                Some(colors.ctrl_line),
                t.shadow.ctrl,
                500.,
            ),
            Kind::Danger => (
                Some(colors.ctrl),
                colors.negative,
                Some(colors.ctrl_line),
                t.shadow.ctrl,
                500.,
            ),
            Kind::Ghost => (None, colors.ink, None, &[][..], 500.),
            Kind::Link => (None, colors.accent_ink, None, &[][..], 500.),
        };
        if self.on {
            fill = Some(colors.accent_wash);
            ink = colors.accent_ink;
            edge = Some(colors.accent_line);
            shadow = &[][..];
        }
        shadow = self.shadow_under(shadow);
        if self.menu_open && !self.on {
            if self.kind == Kind::Primary {
                fill = Some(colors.accent_lo);
                edge = Some(colors.accent_lo);
            } else {
                edge = Some(colors.ink_2);
            }
        }
        if self.pressed {
            match self.kind {
                Kind::Primary => fill = Some(colors.accent_lo),
                _ => {
                    fill = Some(colors.press);
                    if edge.is_some() {
                        edge = Some(colors.ink_2);
                    }
                }
            }
        }
        let group_fade = self.disabled && self.kind == Kind::Primary;
        if group_fade {
            let (faded_fill, faded_edge, faded_ink) = faded_primary(colors);
            fill = Some(faded_fill);
            edge = Some(faded_edge);
            ink = faded_ink;
        }
        let pad = side_padding(self.kind, self.size, pad);
        let label_icon = self.icon.map(|(_, s)| self.label_icon_size(s));
        let chevron_alone = self.chevron_alone();
        let mut b = div()
            .id(self.id)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(px(7.))
            .px(px(pad))
            .rounded(px(radius))
            .border_1()
            .border_color(c(edge.unwrap_or(0)))
            .text_color(c(ink))
            .whitespace_nowrap()
            .face(t.text.body.family, size, weight);
        b = if self.full_width {
            b.w_full()
                .min_h(px(height))
                .py(px(((height - LINE - 2.) / 2.).max(0.)))
        } else {
            b.h(px(height))
        };
        b = match self.joined {
            Some(Joined::Right) => b.rounded_tr(px(0.)).rounded_br(px(0.)),
            Some(Joined::Left) => b.rounded_tl(px(0.)).rounded_bl(px(0.)),
            None => b,
        };
        if chevron_alone {
            b = b.w(px(height)).px_0();
        }
        if let Some(fill) = fill {
            b = b.bg(c(fill));
        }
        if !shadow.is_empty() {
            b = b.shadow(shadows(shadow));
        }
        if self.disabled {
            if !group_fade {
                b = b.opacity(DISABLED_OPACITY);
            }
        } else {
            b = b.cursor_pointer();
            let hover_fill = colors.hover;
            let hover_edge = colors.ink_2;
            let accent_hi = colors.accent_hi;
            let accent_lo = colors.accent_lo;
            let press = colors.press;
            b = match self.kind {
                Kind::Primary => b
                    .hover(move |s| s.bg(c(accent_hi)).border_color(c(accent_hi)))
                    .active(move |s| s.bg(c(accent_lo)).border_color(c(accent_lo))),
                Kind::Normal | Kind::Danger => b
                    .hover(move |s| s.border_color(c(hover_edge)))
                    .active(move |s| s.bg(c(press))),
                Kind::Ghost | Kind::Link => b
                    .hover(move |s| s.bg(c(hover_fill)))
                    .active(move |s| s.bg(c(press))),
            };
        }
        let (glyph, chevron) = glyph_inks(t, self.kind, self.on, ink);
        let glyph = self.icon_ink.unwrap_or(glyph);
        if let Some((i, s)) = self.icon {
            if self.label.is_none() {
                b = b.w(px(height)).px_0();
                b = b.child(icon(i, alone_icon, c(glyph)));
            } else {
                b = b.child(icon(i, label_icon.unwrap_or(s), c(glyph)));
            }
        }
        if let Some(label) = self.label.clone() {
            // A box around the label changes the width that taffy gives the button
            // (`render_page_button`).
            b = match (self.full_width, self.spoken.is_some()) {
                (true, spoken) => {
                    let text = wrapping_label(div()).child(label);
                    b.child(if spoken { text.a11y_hidden() } else { text })
                }
                (false, true) => {
                    let text = div().a11y_hidden();
                    b.child(match self.label_max {
                        Some(width) => text.max_w(px(width)).child(crate::fit::fit_text(label, 1)),
                        None => text.child(label),
                    })
                }
                (false, false) => b.child(label),
            };
        }
        if let Some(count) = self.badge {
            b = b.child(badge(t, count));
        }
        if let Some(size) = self.caret {
            b = b.child(icon(Icon::Caret, size, c(chevron)));
        }
        let mut a11y = gpui::A11y::new(gpui::Role::Button).disabled(self.disabled);
        let named = self.spoken.as_ref().or(self.label.as_ref());
        if let Some(name) = &self.spoken {
            a11y = a11y.label(name.clone());
        }
        if self.label.is_none()
            && self.spoken.is_none()
            && let Some(text) = &self.tooltip
        {
            a11y = a11y.label(text.clone());
        } else if let Some(text) = &self.tooltip
            && named != Some(text)
        {
            a11y = a11y.description(text.clone());
        }
        if self.caret.is_some() {
            a11y = a11y.expanded(self.menu_open || self.pressed);
        }
        b = b.a11y(a11y);
        if let Some(text) = self.tooltip {
            b = b.tooltip(move |_, cx| cx.new(|_| Tooltip(text.clone())).into());
        }
        crate::chrome::claim(b)
    }
}

pub struct Tooltip(pub SharedString);

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = crate::theme::active(cx);
        let text = self.0.clone();
        div()
            .debug_selector(move || format!("tooltip {text}"))
            .px(px(8.))
            .py(px(4.))
            .rounded(px(6.))
            .bg(c(t.colors.panel))
            .text_color(c(t.colors.ink))
            .shadow(shadows(t.shadow.pop))
            .face(t.text.body.family, 12., 500.)
            .child(self.0.clone())
    }
}

pub fn say(t: &Theme, id: impl Into<ElementId>, speaking: bool) -> Stateful<Div> {
    let style = t.lookup;
    let button = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(24.))
        .rounded(px(t.shape.control))
        .cursor_pointer();
    if speaking {
        button
            .bg(c(style.speaking_fill))
            .edge(style.speaking_edge)
            .child(icon(Icon::SpeakOn, 14., c(style.speaking_ink)))
            .a11y(gpui::A11y::labeled(
                gpui::Role::Button,
                ryn_text::text!("ui-say-stop"),
            ))
            .tooltip(|_, cx| {
                cx.new(|_| Tooltip(ryn_text::text!("ui-say-stop").into()))
                    .into()
            })
    } else {
        let (hover, ink) = (t.colors.hover, t.colors.ink);
        button
            .group("say")
            .hover(move |s| s.bg(c(hover)))
            .child(
                icon(Icon::Speak, 14., c(t.colors.ink_2))
                    .group_hover("say", move |s| s.text_color(c(ink))),
            )
            .a11y(gpui::A11y::labeled(
                gpui::Role::Button,
                ryn_text::text!("ui-say-speak"),
            ))
            .tooltip(|_, cx| {
                cx.new(|_| Tooltip(ryn_text::text!("ui-say-speak").into()))
                    .into()
            })
    }
}

pub fn badge(t: &Theme, count: u32) -> Div {
    div()
        .a11y(gpui::A11y::new(gpui::Role::Label).value(count.to_string()))
        .flex()
        .items_center()
        .justify_center()
        .min_w(px(18.))
        .h(px(18.))
        .px(px(5.))
        .rounded(px(9.))
        .bg(c(t.colors.accent))
        .text_color(c(t.colors.on_accent))
        .face(t.text.body.family, 11., 600.)
        .line_height(px(18.))
        .tnum()
        .child(count.to_string())
}

const DISABLED_OPACITY: f32 = 0.42;

const LINE: f32 = 22.;

/// A label of one line keeps the alignment of its parent: a change would move it by a part of a
/// pixel, as GPUI rounds the width of a text up.
fn wrapping_label(text: Div) -> Div {
    text.min_w_0()
        .whitespace_normal()
        .wrapped_text_align(gpui::TextAlign::Center)
}

/// A browser fades the whole button as one picture. GPUI fades each layer: the edge over the fill,
/// and the label over the faded fill.
/// `well` is the ground of a sheet foot, where these buttons stand.
fn faded_primary(colors: &crate::theme::Colors) -> (Rgba, Rgba, Rgba) {
    let label = over(faded(colors.on_accent), colors.well);
    (faded(colors.accent), 0, label)
}

pub(super) fn faded(color: Rgba) -> Rgba {
    let alpha = (color & 0xff) as f32 * DISABLED_OPACITY;
    (color & !0xff) | alpha.round() as u32
}

pub(super) fn over(color: Rgba, ground: Rgba) -> Rgba {
    let alpha = (color & 0xff) as f32 / 255.;
    let channel = |shift: u32| {
        let top = ((color >> shift) & 0xff) as f32;
        let under = ((ground >> shift) & 0xff) as f32;
        ((top * alpha + under * (1. - alpha)).round() as u32) << shift
    };
    channel(24) | channel(16) | channel(8) | 0xff
}

/// `.btn-sm` and `.btn-lg` come after `.btn-link` in `quire.css`, so only a link of the medium size
/// has its 6 px.
fn side_padding(kind: Kind, size: Size, pad: f32) -> f32 {
    if kind == Kind::Link && size == Size::Medium {
        6.
    } else {
        pad
    }
}

fn glyph_inks(t: &Theme, kind: Kind, on: bool, ink: Rgba) -> (Rgba, Rgba) {
    let chevron = if matches!(kind, Kind::Normal | Kind::Ghost) && !on {
        t.colors.icon
    } else {
        ink
    };
    (ink, chevron)
}

impl Button {
    /// GPUI paints a shadow under the whole box, a browser only outside it: the shadow would darken
    /// the translucent fill of a pressed or a disabled button.
    fn shadow_under(
        &self,
        normal: &'static [crate::theme::Shadow],
    ) -> &'static [crate::theme::Shadow] {
        if self.pressed || self.disabled {
            &[]
        } else {
            normal
        }
    }
}

#[cfg(test)]
#[path = "button_tests.rs"]
mod button_tests;
