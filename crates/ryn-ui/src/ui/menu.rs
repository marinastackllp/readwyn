use gpui::prelude::FluentBuilder;
use std::time::Duration;

use gpui::{
    A11y, Bounds, Div, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Pixels, Point, Role, SharedString, Stateful, Styled, div, px,
};

use super::{Check, OptionalChild, TextStyled, c, check, switch};
use crate::assets::{Icon, icon};
use crate::theme::{Rgba, Theme, shadows};

gpui::actions!(readwyn_ui, [CloseMenu, FirstMenuItem, LastMenuItem]);

// Not UI text: a key context of GPUI.
pub const MENU_CONTEXT: &str = "Menu";

/// `TextInput` gives Up and Down to a menu with `MENU_ARROWS`. A dialog with `MENU_CONTEXT` alone
/// (Go to page) keeps its arrow keys.
// Not UI text: a key context of GPUI.
const MENU_WITH_ARROWS: &str = "Menu MenuArrows";

// Not UI text: a key context of GPUI.
pub const MENU_ARROWS: &str = "MenuArrows";

pub fn menu_bindings() -> Vec<gpui::KeyBinding> {
    [
        crate::keys::binding("escape", CloseMenu, Some(MENU_CONTEXT)),
        crate::keys::binding("home", FirstMenuItem, Some(MENU_CONTEXT)),
        crate::keys::binding("end", LastMenuItem, Some(MENU_CONTEXT)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub const MENU_TEXT_SIZE: f32 = 13.5;
pub const MENU_SECOND_LINE_SIZE: f32 = 12.;

pub fn menu(t: &Theme, id: impl Into<ElementId>) -> Stateful<Div> {
    menu_keys(t, id).tab_trap()
}

fn menu_keys(t: &Theme, id: impl Into<ElementId>) -> Stateful<Div> {
    menu_list(t, id)
        .key_context(MENU_WITH_ARROWS)
        .a11y(A11y::new(Role::Menu))
        .on_action(|_: &FirstMenuItem, window, _| window.focus_first())
        .on_action(|_: &LastMenuItem, window, _| window.focus_last())
        .on_key_down(|event: &KeyDownEvent, window, cx| {
            match event.keystroke.key.as_str() {
                "down" => window.focus_next(),
                "up" => window.focus_prev(),
                _ => return,
            }
            cx.stop_propagation();
        })
}

pub fn menu_list(t: &Theme, id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .a11y(A11y::new(Role::ListBox))
        .occlude()
        .flex()
        .flex_col()
        .p(px(5.))
        .min_w(px(220.))
        .rounded(px(10.))
        .bg(c(t.colors.panel))
        .text_color(c(t.colors.ink))
        .shadow(shadows(t.shadow.pop))
        .face(t.text.body.family, MENU_TEXT_SIZE, 400.)
        .line_height(px(20.))
}

fn item_group(id: &ElementId) -> SharedString {
    format!("mi-{id:?}").into()
}

fn item_base(
    t: &Theme,
    id: ElementId,
    hovered: bool,
    danger: bool,
) -> (Stateful<Div>, SharedString) {
    item_base_passing(t, id, hovered, danger, false)
}

fn item_base_passing(
    t: &Theme,
    id: ElementId,
    hovered: bool,
    danger: bool,
    passing: bool,
) -> (Stateful<Div>, SharedString) {
    let colors = &t.colors;
    let group = item_group(&id);
    let (fill, on) = (colors.accent, colors.on_accent);
    let ink = if danger { colors.negative } else { colors.ink };
    let mut item = div().id(id);
    if !passing {
        item = item.group(group.clone());
    }
    let mut item = item
        .a11y(A11y::new(Role::MenuItem))
        .focus_visible(move |s| s.bg(c(fill)).text_color(c(on)))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.))
        .w_full()
        .min_h(px(28.))
        .px(px(10.))
        .py(px(4.))
        .rounded(px(6.))
        .text_color(c(ink))
        .cursor_pointer();
    if hovered {
        item = item.bg(c(fill)).text_color(c(on));
    } else if !passing {
        item = item.hover(move |s| s.bg(c(fill)).text_color(c(on)));
    }
    (item, group)
}

/// A long translated line (Tamil "Kobo Clara 2E · நூலகத்தில் அப்படியே இருக்கும்") stays on one
/// line, so that the menu of a book fits the window.
pub const SECOND_LINE_MAX: f32 = 340.;

const SECOND_LINE_LINES: usize = 6;

fn wrapping_line(line: Div, text: SharedString) -> Div {
    line.max_w(px(SECOND_LINE_MAX))
        .child(crate::fit::fit_text(text, SECOND_LINE_LINES))
}

fn item_part(t: &Theme, group: &SharedString, color: Rgba, hovered: bool) -> Div {
    let on = t.colors.on_accent;
    let d = div().text_color(c(if hovered { on } else { color }));
    d.group_hover(group.clone(), move |s| s.text_color(c(on)))
}

fn item_check(t: &Theme, group: &SharedString, hovered: bool) -> impl IntoElement {
    let on = t.colors.on_accent;
    let ink = if hovered { on } else { t.colors.accent_ink };
    icon(Icon::Check, 12., c(ink)).group_hover(group.clone(), move |s| s.text_color(c(on)))
}

fn chosen_item(item: Stateful<Div>, chosen: bool) -> Stateful<Div> {
    if chosen {
        item.a11y(A11y::new(Role::MenuItemRadio).toggled(true))
            .first_focus()
    } else {
        item
    }
}

/// Each choice says its role and its state: otherwise Orca says "1.25×" with neither after "1×
/// selected radio menu item".
fn choice_item(item: Stateful<Div>, chosen: bool) -> Stateful<Div> {
    let item = item.a11y(A11y::new(Role::MenuItemRadio).toggled(chosen));
    if chosen { item.first_focus() } else { item }
}

pub fn menu_item(t: &Theme, id: impl Into<ElementId>, text: &str, chosen: bool) -> Stateful<Div> {
    menu_item_with(t, id, text, None, 1, chosen)
}

pub fn menu_item_counted(
    t: &Theme,
    id: impl Into<ElementId>,
    text: &str,
    count: String,
    chosen: bool,
) -> Stateful<Div> {
    menu_item_with(t, id, text, Some(count), 1, chosen)
}

pub fn menu_command(t: &Theme, id: impl Into<ElementId>, text: &str) -> Stateful<Div> {
    menu_item_with(t, id, text, None, 1, false).a11y(A11y::new(Role::MenuItem))
}

/// Orca joins the drawn texts with no pause, and says a description of a menu item only after a
/// pause.
fn lines_spoken(text: &str, line: &str) -> String {
    ryn_text::text!("ui-menu-item-lines-spoken", text = text, line = line)
}

pub fn menu_switch(
    t: &Theme,
    id: impl Into<ElementId>,
    text: &str,
    second_line: &str,
    on: bool,
) -> Stateful<Div> {
    let id = id.into();
    let (item, _) = item_base(t, id.clone(), false, false);
    let item = item
        .a11y(A11y::labeled(Role::MenuItemCheckBox, lines_spoken(text, second_line)).toggled(on));
    item.child(
        div()
            .a11y_hidden()
            .flex()
            .flex_col()
            .min_w_0()
            .child(text.to_owned())
            .child(
                div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .opacity(0.75)
                    .child(second_line.to_owned()),
            ),
    )
    .child(div().flex_1())
    .child(switch(t, (id, "switch"), on).a11y_hidden())
}

pub fn menu_check(t: &Theme, id: impl Into<ElementId>, text: &str, on: bool) -> Stateful<Div> {
    let (item, _) = item_base(t, id.into(), false, false);
    let name = text.to_owned();
    let state = if on { Check::On } else { Check::Off };
    item.a11y(A11y::new(Role::MenuItemCheckBox).toggled(on))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(crate::fit::fit_text(text.to_owned(), 1)),
        )
        .child(
            check(t, state)
                .debug_selector(move || format!("menu-check {name}"))
                .a11y_hidden(),
        )
}

fn menu_item_with(
    t: &Theme,
    id: impl Into<ElementId>,
    text: &str,
    count: Option<String>,
    lines: usize,
    chosen: bool,
) -> Stateful<Div> {
    let (item, group) = item_base(t, id.into(), false, false);
    choice_item(item, chosen)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .when(lines > 1, |d| d.py(px(2.)).line_height(px(19.)))
                .child(crate::fit::fit_text(text.to_owned(), lines)),
        )
        .when_some_child(count.map(|count| {
            let name = text.to_owned();
            item_part(t, &group, t.colors.ink_2, false)
                .debug_selector(move || format!("menu-count {name}"))
                .flex_none()
                .text_size(px(12.))
                .child(count)
        }))
        .child(
            div()
                .flex_none()
                .w(px(12.))
                .when(chosen, |d| d.child(item_check(t, &group, false))),
        )
}

pub fn menu_row(
    t: &Theme,
    id: impl Into<ElementId>,
    lead: impl IntoElement,
    text: &str,
    sub: Option<&str>,
    shortcut: Option<&str>,
    chosen: bool,
) -> Stateful<Div> {
    let (item, group) = item_base(t, id.into(), false, false);
    // GPUI's `truncate` keeps the width of the text's first layout, which a flex row asks without a
    // width, and then cuts a long name without "…".
    let mut tx = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().child(crate::fit::fit_text(text.to_owned(), 1)));
    if let Some(sub) = sub {
        tx = tx.child(
            second_line(t, &group, false, false).child(crate::fit::fit_text(sub.to_owned(), 1)),
        );
    }
    chosen_item(item, chosen)
        .child(lead)
        .child(tx)
        .when_some_child(shortcut.map(|k| {
            item_part(t, &group, t.colors.ink_2, false)
                .flex_none()
                .pl(px(16.))
                .text_size(px(12.))
                .child(k.to_owned())
        }))
        .when(chosen, |d| d.child(item_check(t, &group, false)))
}

pub fn menu_heading(t: &Theme, text: &str) -> Div {
    div()
        .px(px(10.))
        .pt(px(6.))
        .pb(px(4.))
        .text_size(px(11.5))
        .line_height(px(16.))
        .font_weight(FontWeight(600.))
        .text_color(c(t.colors.ink_2))
        .child(crate::keys::label(text))
}

pub fn menu_rule(t: &Theme) -> Div {
    div()
        .my(px(4.))
        .mx(px(8.))
        .h(px(1.))
        .flex_none()
        .bg(c(t.colors.line))
}

pub struct MenuAction {
    id: ElementId,
    icon: Icon,
    label: SharedString,
    kbd: Option<&'static str>,
    second_line: Option<SharedString>,
    danger: bool,
    hovered: bool,
    chosen: bool,
    disabled: bool,
    passing: bool,
    swatch: Option<Rgba>,
}

pub fn menu_action(
    id: impl Into<ElementId>,
    icon: Icon,
    label: impl Into<SharedString>,
) -> MenuAction {
    MenuAction {
        id: id.into(),
        icon,
        label: label.into(),
        kbd: None,
        second_line: None,
        danger: false,
        hovered: false,
        chosen: false,
        disabled: false,
        passing: false,
        swatch: None,
    }
}

impl MenuAction {
    pub fn kbd(mut self, kbd: &'static str) -> Self {
        self.kbd = Some(kbd);
        self
    }

    pub fn second_line(mut self, text: impl Into<SharedString>) -> Self {
        self.second_line = Some(text.into());
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    pub fn swatch(mut self, colour: Rgba) -> Self {
        self.swatch = Some(colour);
        self
    }

    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    pub fn passing(mut self, passing: bool) -> Self {
        self.passing = passing;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self, t: &Theme) -> Stateful<Div> {
        let colors = &t.colors;
        let hovered = self.hovered && !self.disabled;
        let (mut item, group) = if self.disabled {
            let group = item_group(&self.id);
            (
                div()
                    .id(self.id)
                    .a11y(A11y::new(Role::MenuItem).disabled(true))
                    .tab_control()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(10.))
                    .w_full()
                    .min_h(px(28.))
                    .px(px(10.))
                    .py(px(4.))
                    .rounded(px(6.))
                    .opacity(0.42),
                group,
            )
        } else {
            item_base_passing(t, self.id, hovered, self.danger, self.passing)
        };
        let glyph_ink = if self.danger {
            colors.negative
        } else {
            colors.icon
        };
        let on = colors.on_accent;
        let mut glyph = icon(self.icon, 16., c(if hovered { on } else { glyph_ink }));
        if !self.disabled {
            glyph = glyph.group_hover(group.clone(), move |s| s.text_color(c(on)));
        }
        let mut text = div().flex().flex_col().flex_1().min_w_0();
        // An item with a key keeps the name from its drawn texts, which say the key ("Edit details…
        // Ctrl+E").
        if let Some(sub) = self.second_line.as_ref().filter(|_| self.kbd.is_none()) {
            item = item.a11y(
                A11y::labeled(Role::MenuItem, lines_spoken(&self.label, sub))
                    .disabled(self.disabled),
            );
            text = text.a11y_hidden();
        }
        text = text.child(div().truncate().child(self.label));
        if let Some(sub) = self.second_line {
            text = text.child(wrapping_line(
                second_line(t, &group, self.danger, hovered),
                sub,
            ));
        }
        item = item.child(glyph).child(text);
        if let Some(colour) = self.swatch {
            item = item.child(div().flex_none().size(px(10.)).rounded_full().bg(c(colour)));
        }
        if let Some(kbd) = self.kbd {
            item = item.child(
                item_part(t, &group, colors.ink_2, hovered)
                    .flex_none()
                    .pl(px(16.))
                    .text_size(px(12.))
                    .child(crate::keys::label(kbd)),
            );
        }
        if self.chosen {
            item = item.child(item_check(t, &group, hovered));
        }
        item
    }
}

pub enum MenuLead {
    Icon(Icon),
    Dot(Rgba),
}

pub fn menu_parent(
    t: &Theme,
    id: impl Into<ElementId>,
    lead: MenuLead,
    text: &str,
    keys: &str,
    open: bool,
    passing: bool,
) -> Stateful<Div> {
    let colors = &t.colors;
    let (item, group) = item_base_passing(t, id.into(), open, false, passing && !open);
    let on = colors.on_accent;
    let lead = match lead {
        MenuLead::Icon(glyph) => icon(glyph, 16., c(if open { on } else { colors.icon }))
            .group_hover(group.clone(), move |s| s.text_color(c(on)))
            .into_any_element(),
        MenuLead::Dot(dot) => div()
            .flex_none()
            .w(px(16.))
            .flex()
            .justify_center()
            .child(div().size(px(8.)).rounded_full().bg(c(dot)))
            .into_any_element(),
    };
    item.a11y(
        A11y::labeled(Role::MenuItem, text.to_owned())
            .expanded(open)
            .description(keys.to_owned()),
    )
    .child(lead)
    .child(
        div()
            .flex_1()
            .min_w_0()
            .child(crate::fit::fit_text(text.to_owned(), 1)),
    )
    .child(
        icon(Icon::Submenu, 12., c(if open { on } else { colors.ink_2 }))
            .group_hover(group.clone(), move |s| s.text_color(c(on))),
    )
}

pub fn submenu(t: &Theme, id: impl Into<ElementId>, name: &str, focused: bool) -> Stateful<Div> {
    let menu = if focused {
        menu(t, id)
    } else {
        menu_keys(t, id)
    };
    menu.a11y(A11y::labeled(Role::Menu, name.to_owned()))
        .on_key_down(|event: &KeyDownEvent, window, cx| {
            if event.keystroke.key == "left" && !event.keystroke.modifiers.modified() {
                window.dispatch_action(Box::new(CloseMenu), cx);
                cx.stop_propagation();
            }
        })
}

fn second_line_inks(t: &Theme, danger: bool) -> (Hsla, Hsla) {
    let colors = &t.colors;
    let rest = if danger {
        c(colors.negative).opacity(0.75)
    } else {
        c(colors.ink_2)
    };
    (rest, c(colors.on_accent).opacity(0.75))
}

fn second_line(t: &Theme, group: &SharedString, danger: bool, hovered: bool) -> Div {
    let (rest, on) = second_line_inks(t, danger);
    div()
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(if hovered { on } else { rest })
        .group_hover(group.clone(), move |s| s.text_color(on))
}

pub fn menu_choice(
    t: &Theme,
    id: impl Into<ElementId>,
    text: &str,
    sub: &str,
    chosen: bool,
) -> Stateful<Div> {
    let (item, group) = item_base(t, id.into(), false, false);
    choice_item(item, chosen)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().child(text.to_owned()))
                .child(second_line(t, &group, false, false).child(sub.to_owned())),
        )
        .child(
            div()
                .flex_none()
                .w(px(12.))
                .when(chosen, |d| d.child(item_check(t, &group, false))),
        )
}

pub fn menu_option(
    t: &Theme,
    id: impl Into<ElementId>,
    text: &str,
    sub: Option<&str>,
    chosen: bool,
    hovered: bool,
) -> Stateful<Div> {
    let (item, group) = item_base(t, id.into(), hovered, false);
    let mut tx = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().truncate().child(text.to_owned()));
    if let Some(sub) = sub {
        tx = tx.child(
            second_line(t, &group, false, hovered)
                .truncate()
                .child(sub.to_owned()),
        );
    }
    choice_item(item, chosen)
        .child(tx)
        .when(chosen, |d| d.child(item_check(t, &group, hovered)))
}

pub fn menu_row_two_lines(
    t: &Theme,
    id: impl Into<ElementId>,
    text: &str,
    sub: &str,
    chosen: bool,
) -> Stateful<Div> {
    let (item, group) = item_base(t, id.into(), false, false);
    choice_item(item, chosen)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().child(crate::fit::fit_text(text.to_owned(), 1)))
                .child(
                    second_line(t, &group, false, false)
                        .child(crate::fit::fit_text(sub.to_owned(), 1)),
                ),
        )
        .when(chosen, |d| d.child(item_check(t, &group, false)))
}

pub fn menu_row_aside(
    t: &Theme,
    id: impl Into<ElementId>,
    text: &str,
    aside: &str,
    chosen: bool,
) -> Stateful<Div> {
    let (item, group) = item_base(t, id.into(), false, false);
    choice_item(item, chosen)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                // GPUI's `items_baseline` lines up the bottoms of the boxes, not the baselines: the
                // two texts share a line box of 20 px instead.
                .items_start()
                .gap(px(12.))
                .child(div().flex_none().h(px(20.)).child(text.to_owned()))
                .child(
                    second_line(t, &group, false, false)
                        .min_w_0()
                        .h(px(20.))
                        .line_height(px(20.))
                        .child(crate::fit::fit_text(aside.to_owned(), 1)),
                ),
        )
        .when(chosen, |d| d.child(item_check(t, &group, false)))
}

pub fn menu_row_lines(
    t: &Theme,
    id: impl Into<ElementId>,
    lead: impl IntoElement,
    text: &str,
    sub: Option<&str>,
    chosen: bool,
) -> Stateful<Div> {
    let (item, group) = item_base(t, id.into(), false, false);
    let mut tx = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().child(text.to_owned()));
    if let Some(sub) = sub {
        tx = tx.child(wrapping_line(
            second_line(t, &group, false, false),
            SharedString::from(sub.to_owned()),
        ));
    }
    choice_item(item, chosen)
        .child(lead)
        .child(tx)
        .when(chosen, |d| d.child(item_check(t, &group, false)))
}

#[allow(clippy::too_many_arguments)]
pub fn menu_row_offline(
    t: &Theme,
    id: impl Into<ElementId>,
    lead: impl IntoElement,
    text: &str,
    sub: Option<&str>,
    offline: Option<&str>,
    shortcut: Option<&str>,
    chosen: bool,
) -> Stateful<Div> {
    let Some(offline) = offline else {
        return menu_row(t, id, lead, text, sub, shortcut, chosen);
    };
    let (item, group) = item_base(t, id.into(), false, false);
    let (ink, on) = second_line_inks(t, false);
    let line = second_line(t, &group, false, false)
        .flex()
        .items_center()
        .gap(px(4.))
        .when_some(sub, |d, sub| d.child(format!("{sub} ·")))
        .child(icon(Icon::Download, 11., ink).group_hover(group.clone(), move |s| s.text_color(on)))
        .child(offline.to_owned());
    chosen_item(item, chosen)
        .child(lead)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().child(crate::fit::fit_text(text.to_owned(), 1)))
                .child(line),
        )
        .when_some_child(shortcut.map(|k| {
            item_part(t, &group, t.colors.ink_2, false)
                .flex_none()
                .pl(px(16.))
                .text_size(px(12.))
                .child(k.to_owned())
        }))
        .when(chosen, |d| d.child(item_check(t, &group, false)))
}

pub const SUBMENU_REST: Duration = Duration::from_millis(150);

pub const SUBMENU_AIM_WAIT: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SafeTriangle {
    apex: (f32, f32),
    edge: f32,
    top: f32,
    bottom: f32,
}

impl SafeTriangle {
    pub fn new(apex: Point<Pixels>, submenu: Bounds<Pixels>) -> SafeTriangle {
        let apex = (f32::from(apex.x), f32::from(apex.y));
        let (left, right) = (f32::from(submenu.left()), f32::from(submenu.right()));
        SafeTriangle {
            apex,
            edge: if left >= apex.0 { left } else { right },
            top: f32::from(submenu.top()),
            bottom: f32::from(submenu.bottom()),
        }
    }

    pub fn contains(&self, at: Point<Pixels>) -> bool {
        let p = (f32::from(at.x), f32::from(at.y));
        let (a, b, c) = (self.apex, (self.edge, self.top), (self.edge, self.bottom));
        let side =
            |u: (f32, f32), v: (f32, f32)| (v.0 - u.0) * (p.1 - u.1) - (v.1 - u.1) * (p.0 - u.0);
        let (d1, d2, d3) = (side(a, b), side(b, c), side(c, a));
        let negative = d1 < 0. || d2 < 0. || d3 < 0.;
        let positive = d1 > 0. || d2 > 0. || d3 > 0.;
        !(negative && positive)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPlace<K> {
    Parent(K),
    Item,
    Submenu,
    Outside,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubmenuRest {
    pub wait: Duration,
    pub token: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubmenuMoved {
    pub rest: Option<SubmenuRest>,
    pub changed: bool,
}

#[derive(Debug, Clone)]
pub struct SubmenuPointer<K> {
    open: Option<K>,
    focused: bool,
    apex: Option<Point<Pixels>>,
    aiming: bool,
    last: Option<Point<Pixels>>,
    /// `Some(None)`: the rest closes the open submenu.
    pending: Option<Option<K>>,
    token: u64,
}

impl<K> Default for SubmenuPointer<K> {
    fn default() -> Self {
        SubmenuPointer {
            open: None,
            focused: false,
            apex: None,
            aiming: false,
            last: None,
            pending: None,
            token: 0,
        }
    }
}

impl<K: Copy + Eq> SubmenuPointer<K> {
    pub fn open(&self) -> Option<K> {
        self.open
    }

    pub fn focused(&self) -> bool {
        self.open.is_some() && self.focused
    }

    pub fn aiming(&self) -> bool {
        self.aiming
    }

    pub fn press(&mut self, sub: K) {
        self.end_rest();
        self.aiming = false;
        self.open = Some(sub);
        self.focused = true;
    }

    pub fn close(&mut self) {
        self.end_rest();
        self.open = None;
        self.focused = false;
        self.apex = None;
        self.aiming = false;
    }

    /// `held` is true while a text field of the open submenu has the focus.
    pub fn moved(
        &mut self,
        at: Point<Pixels>,
        place: MenuPlace<K>,
        submenu: Option<Bounds<Pixels>>,
        held: bool,
    ) -> SubmenuMoved {
        // A scroll moves the items under a pointer that does not move.
        if self.last == Some(at) {
            return SubmenuMoved::default();
        }
        self.last = Some(at);
        self.end_rest();
        let aiming = self.aiming;
        let mut moved = SubmenuMoved::default();
        match place {
            MenuPlace::Submenu => {
                self.apex = None;
                self.aiming = false;
                moved.changed = aiming || (self.open.is_some() && !self.focused);
                self.focused |= self.open.is_some();
            }
            MenuPlace::Outside => {
                self.apex = None;
                self.aiming = false;
                moved.changed = aiming;
            }
            MenuPlace::Parent(sub) if self.open == Some(sub) => {
                self.apex = Some(at);
                self.aiming = false;
                moved.changed = aiming;
            }
            MenuPlace::Parent(_) | MenuPlace::Item => {
                let target = match place {
                    MenuPlace::Parent(sub) => Some(sub),
                    _ => None,
                };
                let inside = match (self.apex, submenu, self.open) {
                    (Some(apex), Some(bounds), Some(_)) => {
                        SafeTriangle::new(apex, bounds).contains(at)
                    }
                    _ => false,
                };
                if !inside {
                    self.apex = None;
                }
                self.aiming = inside || (held && self.open.is_some());
                moved.changed = aiming != self.aiming;
                if held || (self.open.is_none() && target.is_none()) {
                    return moved;
                }
                self.pending = Some(target);
                moved.rest = Some(SubmenuRest {
                    wait: if inside {
                        SUBMENU_AIM_WAIT
                    } else {
                        SUBMENU_REST
                    },
                    token: self.token,
                });
            }
        }
        moved
    }

    pub fn rested(&mut self, token: u64) -> bool {
        if token != self.token {
            return false;
        }
        let Some(target) = self.pending.take() else {
            return false;
        };
        let aiming = std::mem::take(&mut self.aiming);
        if self.open == target {
            return aiming;
        }
        self.open = target;
        self.focused = false;
        self.apex = target.and(self.last);
        true
    }

    fn end_rest(&mut self) {
        self.pending = None;
        self.token += 1;
    }
}

#[cfg(test)]
#[path = "menu_tests.rs"]
mod tests;
