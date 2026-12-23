//! The buttons of the screens (`.btn` and its variants), with their tooltip, the speak
//! button, and the count badge (`.badge`).

use gpui::{
    AppContext, ClickEvent, Context, Div, ElementId, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div,
    px,
};

use super::{TextStyled, c};
use crate::assets::{Icon, icon};
use crate::theme::{Rgba, Theme, shadows};

/// The kind of a button (`.btn` and its variants).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The one primary action of a screen or sheet (`.btn-primary`): an accent fill.
    Primary,
    /// A normal action (`.btn`): `ctrl` with a `ctrl-line` edge and a small shadow.
    Normal,
    /// No fill and no edge until the pointer is over it (`.btn-plain`).
    Ghost,
    /// A normal button in `negative` (`.btn-danger`): Remove and Delete.
    Danger,
    /// Accent text with no edge (`.btn-link`).
    Link,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Small,
    Medium,
    Large,
}

/// The side where a part of a split button (`.split`) meets its other part: that side has
/// square corners. "Add books" and its arrow are 1 px apart (`LibraryAddMenu.dc.html`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Joined {
    /// The action: the arrow is at its right.
    Right,
    /// The arrow: the action is at its left.
    Left,
}

/// True if `event` is the second or a later click of a double click. A button that removes
/// a row of a list ignores it: the next row takes the place of the removed one, and the
/// user did not choose that row. A press of a key or of a screen reader is a first click.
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

/// A button: an optional icon, a label, an optional count badge, an optional chevron. A
/// button with an icon and no label is square, and names its action in a tooltip.
pub struct Button {
    id: ElementId,
    kind: Kind,
    size: Size,
    icon: Option<(Icon, f32)>,
    label: Option<SharedString>,
    badge: Option<u32>,
    caret: Option<f32>,
    pressed: bool,
    /// The menu of the button is open and the button keeps its fill: an `ink-2` edge.
    menu_open: bool,
    /// A toggle that is on (the Filter button with filters): `accent-wash` with an
    /// `accent` edge.
    on: bool,
    disabled: bool,
    full_width: bool,
    tooltip: Option<SharedString>,
    /// An icon alone keeps the size of the button, not the size of `.btn-ic`.
    fitted_icon: bool,
    /// The size of the icon that the board gives, in place of the size of the button.
    icon_px: Option<f32>,
    /// The colour of the icon that a rule of the board gives (`.notice.info svg`), in
    /// place of `currentColor`.
    icon_ink: Option<Rgba>,
    /// A part of a split button: the side that meets the other part.
    joined: Option<Joined>,
    /// The name for a screen reader in place of the drawn label: the drawn label is then
    /// no text of its own in the tree.
    spoken: Option<SharedString>,
}

/// A small button (`.btn-sm`) with a label: the buttons of the rows of the settings and of
/// the details of a book.
pub fn small_button(id: impl Into<ElementId>, kind: Kind, label: &str) -> Button {
    button(id, kind).size(Size::Small).label(label.to_owned())
}

/// A button (`.btn`). A screen reader hears a button: its label is its name, or its tooltip
/// for an icon alone, and the tooltip of a labelled button is its description. A button
/// with a caret says whether its menu is open.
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

    /// An icon alone draws at the size of the button: 13 px in a small button, as the × of
    /// a panel on the boards.
    pub fn fitted_icon(mut self) -> Self {
        self.fitted_icon = true;
        self
    }

    /// The size of an icon without a label (`.btn-ic`): 15 px, and 16 px for the dots of a
    /// menu, or see [`Self::fitted_icon`].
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

    /// The icon at `size` px, whatever the size of the button: the boards draw the icon
    /// of "Ignore for this book" (`.btn-sm.btn-plain`) and the × of a notice at 14 px.
    pub fn icon_px(mut self, size: f32) -> Self {
        self.icon_px = Some(size);
        self
    }

    /// The icon in `ink`, where a rule of the board colours the `svg` of the button
    /// (`.notice.info svg`: `accent-ink`).
    pub fn icon_ink(mut self, ink: Rgba) -> Self {
        self.icon_ink = Some(ink);
        self
    }

    /// The size of an icon beside a label.
    fn label_icon_size(&self, size: f32) -> f32 {
        self.icon_px.unwrap_or(size)
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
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

    /// A caret of another size: the boards draw the chevron of some small buttons at
    /// 11 px (the level menus of `SettingsMacs.dc.html`).
    pub fn caret_of(mut self, size: f32) -> Self {
        self.caret = Some(size);
        self
    }

    /// The name that a screen reader says in place of the drawn label (the quiet "Skip" of
    /// the introduction says "Skip the introduction"). A screen reader hears the drawn
    /// label of a plain button as its name; a label of the node beside it left the drawn
    /// word as a text of its own, which Orca said as the description of the dialog.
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

    /// A part of a split button (`.split`): square corners on the side of the other part.
    pub fn joined(mut self, side: Joined) -> Self {
        self.joined = Some(side);
        self
    }

    /// A button with a chevron alone is square (`.btn-ic`): the arrow of a split button.
    fn chevron_alone(&self) -> bool {
        self.label.is_none() && self.icon.is_none() && self.caret.is_some()
    }

    /// The width of the button with its label on one line: its edges, its padding, its
    /// icon, its label, and its caret, without a badge. A button shows its whole label. A
    /// button whose place gives its width (`full_width`) wraps its label at the spaces and
    /// grows; each wrapped line is centred (`wrapped_text_align`), and a one-line label does
    /// not move. A button that takes its width from its label keeps one line. A site that
    /// gives the button its width gives it at least this width where the label must not
    /// wrap: the cover column of the edit sheet. A column that holds a button is as wide as
    /// the button on one line, and so is an alert (`ui::alert_width`).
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
        // The parts are 7 px apart (`.btn{gap:7px}`), inside the padding and the 1 px edges.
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
                // The arrow of "Add books" keeps the fill of a press while its menu is
                // open (`LibraryAddMenu.dc.html`).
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
        // A disabled primary button fades as one group: see `faded_primary`.
        let group_fade = self.disabled && self.kind == Kind::Primary;
        if group_fade {
            let (faded_fill, faded_edge, faded_ink) = faded_primary(colors);
            fill = Some(faded_fill);
            edge = Some(faded_edge);
            ink = faded_ink;
        }
        let pad = side_padding(self.kind, self.size, pad);
        // The size of the icon beside a label, before `self.id` moves into the element.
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
            // A label of one line keeps the height of the button; a longer label wraps,
            // and the button grows.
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
            // An icon alone is a square button (`.btn-ic`).
            if self.label.is_none() {
                b = b.w(px(height)).px_0();
                b = b.child(icon(i, alone_icon, c(glyph)));
            } else {
                b = b.child(icon(i, label_icon.unwrap_or(s), c(glyph)));
            }
        }
        if let Some(label) = self.label.clone() {
            // A label stays a bare text in a button that takes its width from its label:
            // a box around it changes the width that taffy gives the box of the button
            // (the page button of the reader footer, `render_page_button`).
            b = match (self.full_width, self.spoken.is_some()) {
                (true, spoken) => {
                    let text = wrapping_label(div()).child(label);
                    b.child(if spoken { text.a11y_hidden() } else { text })
                }
                (false, true) => b.child(div().a11y_hidden().child(label)),
                (false, false) => b.child(label),
            };
        }
        if let Some(count) = self.badge {
            b = b.child(badge(t, count));
        }
        if let Some(size) = self.caret {
            b = b.child(icon(Icon::Caret, size, c(chevron)));
        }
        // What the button tells a screen reader: its label, or the tooltip of an icon
        // alone; a button with a chevron opens a menu.
        let mut a11y = gpui::A11y::new(gpui::Role::Button).disabled(self.disabled);
        // A spoken name that is the tooltip says it once, as the name.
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
            a11y = a11y.expanded(self.menu_open);
        }
        b = b.a11y(a11y);
        if let Some(text) = self.tooltip {
            b = b.tooltip(move |_, cx| cx.new(|_| Tooltip(text.clone())).into());
        }
        // A press on a button in a top bar does not move the window (Linux).
        crate::chrome::claim(b)
    }
}

pub struct Tooltip(pub SharedString);

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = crate::theme::active(cx);
        div()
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

/// The speak button after a pronunciation. The caller adds the click.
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
        // The icon takes its own colour: the group gives it `ink` under the pointer.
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

/// A count on the accent (`.badge`).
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

/// The opacity of a disabled button (`.btn[disabled]`).
const DISABLED_OPACITY: f32 = 0.42;

/// The tallest line of a label that keeps the height of a button that wraps its label. The
/// label keeps the line height of its place (20 px in `theme::ty::BODY`), and the
/// padding of the button leaves this room for it: a label of one line stays where a
/// button of a fixed height centres it.
const LINE: f32 = 22.;

/// The label of a button whose width its site gives (`full_width`): a label that is wider
/// than the button wraps at its spaces onto more lines, and the button grows
/// (`.btn[style*="width"]` of `quire.css`). A translation is often longer than English, and a
/// button shows its whole label. The label measures its widest one-line width first, so a
/// label that fits keeps one line, and two such buttons side by side in a row that wraps
/// go to two rows before a label wraps (the crash card). A button that takes its width from
/// its label keeps the label on one line. The button centres the label, and the label
/// centres each line of a label that wraps (`text-align:center` of `.btn[style*="width"]`).
/// A label of one line keeps the alignment of its parent (`wrapped_text_align`): a change
/// would move it by a part of a pixel, as GPUI rounds the width of a text up.
fn wrapping_label(text: Div) -> Div {
    text.min_w_0()
        .whitespace_normal()
        .wrapped_text_align(gpui::TextAlign::Center)
}

/// The fill, the edge, and the text of a disabled primary button. A browser fades the
/// whole button as one picture (`.btn[disabled]{opacity:.42}`): the accent edge is the
/// fill, and the white label stays almost white. GPUI fades each layer: the edge over the
/// fill, and the label over the faded fill. On 2026-12-02 the disabled "Create shelf" of
/// the Linux captures had a darker edge (114,143,253) and a pale blue label (201,212,253),
/// where `LibrarySmartShelfEmpty.dc.html` draws a flat fill and a label of (249,249,250).
/// The fill is the accent at 42 %, the edge is the fill, and the label is the text at 42 %
/// over `well`, the ground of a sheet foot (`.sh-f`), where these buttons stand. On
/// another ground the label differs by 58 % of the difference of the grounds: a few
/// levels between `well` and `win`.
fn faded_primary(colors: &crate::theme::Colors) -> (Rgba, Rgba, Rgba) {
    let label = over(faded(colors.on_accent), colors.well);
    (faded(colors.accent), 0, label)
}

/// `color` at the opacity of a control that is off.
pub(super) fn faded(color: Rgba) -> Rgba {
    let alpha = (color & 0xff) as f32 * DISABLED_OPACITY;
    (color & !0xff) | alpha.round() as u32
}

/// The opaque colour that `color` gives over the opaque `ground`.
pub(super) fn over(color: Rgba, ground: Rgba) -> Rgba {
    let alpha = (color & 0xff) as f32 / 255.;
    let channel = |shift: u32| {
        let top = ((color >> shift) & 0xff) as f32;
        let under = ((ground >> shift) & 0xff) as f32;
        ((top * alpha + under * (1. - alpha)).round() as u32) << shift
    };
    channel(24) | channel(16) | channel(8) | 0xff
}

/// The side padding of a button of `kind` and `size`, whose size gives `pad`. `.btn-link`
/// sets `padding: 0 6px`, and `.btn-sm` and `.btn-lg` come after it in `quire.css`: a small
/// or a large link keeps the padding of its size (10 px, 18 px), and only a link of the
/// medium size has 6 px.
fn side_padding(kind: Kind, size: Size, pad: f32) -> f32 {
    if kind == Kind::Link && size == Size::Medium {
        6.
    } else {
        pad
    }
}

/// The colours of the icon and of the chevron of a button whose text is `ink`. The icon
/// takes the colour of the text (`.btn svg` sets none: `currentColor`); the chevron of a
/// normal or plain button is in `icon` (`.btn .chev`).
fn glyph_inks(t: &Theme, kind: Kind, on: bool, ink: Rgba) -> (Rgba, Rgba) {
    let chevron = if matches!(kind, Kind::Normal | Kind::Ghost) && !on {
        t.colors.icon
    } else {
        ink
    };
    (ink, chevron)
}

impl Button {
    /// The shadow of the button: `normal`, or none while it is pressed or disabled. The
    /// fill of a pressed button is translucent, and a disabled button fades to 42 %.
    /// GPUI paints a shadow under the whole box, where a browser paints it only outside
    /// the box: the shadow would darken the fill of the boards.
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
