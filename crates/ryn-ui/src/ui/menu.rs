//! The menus (`.menu`), their items (`.mi`), and the menu actions.

use gpui::prelude::FluentBuilder;
use std::time::Duration;

use gpui::{
    A11y, Bounds, Div, ElementId, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Pixels, Point, Role, SharedString, Stateful, Styled, div, px,
};

use super::{Check, OptionalChild, TextStyled, c, check, switch};
use crate::assets::{Icon, icon};
use crate::theme::{Rgba, Theme, shadows};

gpui::actions!(readwyn_ui, [CloseMenu, FirstMenuItem, LastMenuItem]);

/// The key context of an open menu: Escape closes it (`CloseMenu`), and the owner of the
/// menu handles the action.
// Not UI text: a key context of GPUI.
pub const MENU_CONTEXT: &str = "Menu";

/// The key context of a menu whose arrow keys move through its items (`menu`): the context
/// `MENU_CONTEXT` and the mark `MENU_ARROWS`. A single-line field in such a menu gives Up
/// and Down to the menu (`crate::input::TextInput`). A dialog with the context
/// `MENU_CONTEXT` alone (Go to page) keeps its arrow keys.
// Not UI text: a key context of GPUI.
const MENU_WITH_ARROWS: &str = "Menu MenuArrows";

/// The mark of the key context of a menu whose arrow keys move through its items.
// Not UI text: a key context of GPUI.
pub const MENU_ARROWS: &str = "MenuArrows";

/// Escape closes the menu. Home and End go to its first and last item: the bindings of the
/// menu come before the bindings of the screen behind it (the ends of a book in the
/// reader), and a text field in the menu keeps its own Home and End
/// (`docs/ui/accessibility.md`, "The robots").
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

/// The size of the text of a menu item (`.menu`): a code that measures an item measures it
/// at this size, in the body face at weight 400.
pub const MENU_TEXT_SIZE: f32 = 13.5;
/// The size of the second line of a menu item (`.mi .sub`).
pub const MENU_SECOND_LINE_SIZE: f32 = 12.;

/// A menu (`.menu`). It takes the focus while it shows: Tab and the arrow keys move
/// through its items, Home and End go to its ends, Return chooses one, Escape closes it
/// ([`CloseMenu`] in the key context [`MENU_CONTEXT`]), and the focus goes back when it
/// closes. A chosen item is a radio item. A menu opens with the focus on its chosen item
/// (`trap_focus_first`), so that Return keeps the choice. A menu shows one highlight: after
/// an arrow key or Tab moves the focus, the hover highlight does not show until the pointer
/// moves (`Window::pointer_rests`, `vendor/gpui/READWYN.md`).
pub fn menu(t: &Theme, id: impl Into<ElementId>) -> Stateful<Div> {
    menu_keys(t, id).tab_trap()
}

/// A [`menu`] that does not take the focus: its keys work while the focus is in it.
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

/// A list in the look of a menu that keeps the focus in its text field: the results of
/// a search under the field. The field moves through it with the arrow keys.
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

/// The base of a menu item (`.mi`). `hovered` is true for the item of the keyboard too.
fn item_base(
    t: &Theme,
    id: ElementId,
    hovered: bool,
    danger: bool,
) -> (Stateful<Div>, SharedString) {
    item_base_passing(t, id, hovered, danger, false)
}

/// [`item_base`]. `passing` is true while the pointer passes over the item toward an open
/// submenu ([`SubmenuPointer::aiming`]): the item takes no highlight under the pointer.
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
    // Without the group, the parts of the item do not take the colours of the highlight.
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

/// The widest that the second line of an item makes its menu (`.menu.grows .mi .sub`,
/// `max-width`). A translated line (Tamil "Kobo Clara 2E · நூலகத்தில் அப்படியே
/// இருக்கும்") keeps one line, so that the menu of a book stays as high as in English and
/// fits the window; a longer line wraps.
pub const SECOND_LINE_MAX: f32 = 340.;

/// The most lines of a second line of an item: a longer line ends with "…".
const SECOND_LINE_LINES: usize = 6;

/// A second line of an item that wraps (`.mi .sub`): `line` with `text`. The line makes
/// the menu as wide as itself, up to [`SECOND_LINE_MAX`], and wraps in the width of the
/// menu. A menu of the width of its board keeps it there: an English line fits.
///
/// The text is a fitted text ([`crate::fit::fit_text`]): its smallest width is 0, so the
/// menu decides the width, and its widest width is its one line.
fn wrapping_line(line: Div, text: SharedString) -> Div {
    line.max_w(px(SECOND_LINE_MAX))
        .child(crate::fit::fit_text(text, SECOND_LINE_LINES))
}

fn item_part(t: &Theme, group: &SharedString, color: Rgba, hovered: bool) -> Div {
    let on = t.colors.on_accent;
    let d = div().text_color(c(if hovered { on } else { color }));
    d.group_hover(group.clone(), move |s| s.text_color(c(on)))
}

/// The check of the chosen item (`.ck`).
fn item_check(t: &Theme, group: &SharedString, hovered: bool) -> impl IntoElement {
    let on = t.colors.on_accent;
    let ink = if hovered { on } else { t.colors.accent_ink };
    icon(Icon::Check, 12., c(ink)).group_hover(group.clone(), move |s| s.text_color(c(on)))
}

/// The chosen item of a menu that also holds actions (`menu_row`): a screen reader hears
/// that it is chosen, and the menu opens with the focus on it (`first_focus`), so that the
/// reader starts at the choice that is on (`docs/ui/accessibility.md`, "The robots"). A site
/// that gives the item a name of its own keeps the first focus.
fn chosen_item(item: Stateful<Div>, chosen: bool) -> Stateful<Div> {
    if chosen {
        item.a11y(A11y::new(Role::MenuItemRadio).toggled(true))
            .first_focus()
    } else {
        item
    }
}

/// An item of a menu of choices: a radio menu item, on if `chosen`. Each choice says its
/// role and its state, not only the chosen one: otherwise Orca says "1.25×" with no role
/// and no state after "1× selected radio menu item" (`docs/ui/accessibility.md`, "The
/// robots"). The menu opens with the focus on the chosen item (`first_focus`). A site that
/// gives the item a name of its own keeps the first focus.
fn choice_item(item: Stateful<Div>, chosen: bool) -> Stateful<Div> {
    let item = item.a11y(A11y::new(Role::MenuItemRadio).toggled(chosen));
    if chosen { item.first_focus() } else { item }
}

/// A choice of a menu of choices: its text, and the check when it is `chosen`. A screen
/// reader hears a radio menu item. An action of a menu without an icon is a
/// [`menu_command`].
pub fn menu_item(t: &Theme, id: impl Into<ElementId>, text: &str, chosen: bool) -> Stateful<Div> {
    menu_item_with(t, id, text, None, 1, chosen)
}

/// An action of a menu without an icon (`.mi`): its text, drawn as a [`menu_item`] that is
/// not chosen. A screen reader hears a menu item, not a choice: "Voices…", the formats of
/// an export.
pub fn menu_command(t: &Theme, id: impl Into<ElementId>, text: &str) -> Stateful<Div> {
    menu_item_with(t, id, text, None, 1, false).a11y(A11y::new(Role::MenuItem))
}

/// The name of a menu item with a second line, for a screen reader: its text and its second
/// line, joined with a comma. Orca makes the name from the drawn texts and joins them with
/// no pause, "Group series One tile for each series", and a description of a menu item
/// comes only after a pause (`docs/ui/accessibility.md`, "The robots").
fn lines_spoken(text: &str, line: &str) -> String {
    ryn_text::text!("ui-menu-item-lines-spoken", text = text, line = line)
}

/// A switch in a menu (`.mi` with `.tx`, `.sub`, and `.sw`): a label, a second line, and
/// the switch at the end. A click on any part of the row changes it. Its name is the two
/// lines ([`lines_spoken`]), and the drawn lines are hidden from the tree.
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

/// A check box of a menu (`.mi` with `.cb`, `BookMenuShelf.dc.html`): its text, and at
/// the end a check box that is filled when `on` and empty when not. A screen reader hears
/// a menu item check box, on or off; the drawn box is hidden from the tree. The box has
/// the debug selector `menu-check <text>`.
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
    // `fit_text`: GPUI's `truncate` keeps the width of the text's first layout, which a
    // flex row asks without a width, and then cuts a long name without "…".
    let mut tx = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().child(crate::fit::fit_text(text.to_owned(), 1)));
    if let Some(sub) = sub {
        tx = tx.child(
            item_part(t, &group, t.colors.ink_2, false)
                .text_size(px(12.))
                .line_height(px(16.))
                .child(crate::fit::fit_text(sub.to_owned(), 1)),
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

/// A heading inside a menu (`.mh`).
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

/// A hairline inside a menu (`.msep`).
pub fn menu_rule(t: &Theme) -> Div {
    div()
        .my(px(4.))
        .mx(px(8.))
        .h(px(1.))
        .flex_none()
        .bg(c(t.colors.line))
}

/// An action of a menu (`.mi`): a line icon, a verb-first label, and an optional
/// shortcut (`.k`) or second line (`.sub`).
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

    /// A dot in `colour` at the right: the current highlight colour.
    pub fn swatch(mut self, colour: Rgba) -> Self {
        self.swatch = Some(colour);
        self
    }

    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// The pointer passes over the item toward an open submenu
    /// ([`SubmenuPointer::aiming`]): the item takes no highlight under the pointer.
    pub fn passing(mut self, passing: bool) -> Self {
        self.passing = passing;
        self
    }

    /// An item that does nothing (`.mi.dis`).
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
        // An item with a second line is named by its two lines ([`lines_spoken`]), and the
        // drawn lines are hidden from the tree. An item with a key keeps the name from its
        // drawn texts, which say the key ("Edit details… Ctrl+E"), and a disabled item keeps
        // its tree.
        if let Some(sub) = self.second_line.as_ref().filter(|_| self.kbd.is_none())
            && !self.disabled
        {
            item = item.a11y(A11y::labeled(
                Role::MenuItem,
                lines_spoken(&self.label, sub),
            ));
            text = text.a11y_hidden();
        }
        text = text.child(div().truncate().child(self.label));
        if let Some(sub) = self.second_line {
            // `.mi .sub` keeps the colour of its item at 75 %: the danger red under
            // "Remove from device" (`.mi.danger`, `BookMenu.dc.html`).
            let (ink, opacity) = second_line_ink(t, self.danger);
            text = text.child(wrapping_line(
                item_part(t, &group, ink, hovered)
                    .opacity(opacity)
                    .text_size(px(12.))
                    .line_height(px(16.)),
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

/// What stands before the text of an item that opens a submenu ([`menu_parent`]): a line
/// icon, the dot of a status, or a glyph of the face.
pub enum MenuLead {
    Icon(Icon),
    Dot(Rgba),
    Glyph(&'static str),
}

/// An item of a menu that opens a submenu (`.mi` with a chevron in `.k`,
/// `BookMenu.dc.html`): its lead, its text, and the chevron at the end. `open` is true
/// while its submenu shows: the item stays highlighted (`.mi.hl`), and a screen reader
/// hears that the submenu is expanded or collapsed. `keys` is its description: the keys
/// that open its submenu. `passing` is true while the pointer passes over the item toward
/// another open submenu ([`SubmenuPointer::aiming`]). The owner keeps a [`SubmenuPointer`]:
/// the submenu opens on a rest of the pointer, on a press, and on Right.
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
        MenuLead::Glyph(glyph) => item_part(t, &group, colors.icon, open)
            .flex_none()
            .w(px(16.))
            .flex()
            .justify_center()
            .child(glyph)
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
        icon(
            Icon::ChevronRight,
            12.,
            c(if open { on } else { colors.ink_2 }),
        )
        .group_hover(group.clone(), move |s| s.text_color(c(on))),
    )
}

/// A submenu (`.menu` beside its item, `BookMenuShelf.dc.html`): a [`menu`] whose Left
/// closes it as Escape does. The owner closes it on `CloseMenu` and does not pass the
/// action on, so that Escape closes only the submenu, and the focus goes back to the item
/// that opened it. `focused` is [`SubmenuPointer::focused`]: a submenu that a rest of the
/// pointer opened leaves the focus in its menu until the pointer enters it or Right.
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

/// The colour and the opacity of the second line of a menu action: the ink of the
/// item at 75 % for a danger item (`.mi.danger` with `.mi .sub`), else `ink-2`.
fn second_line_ink(t: &Theme, danger: bool) -> (Rgba, f32) {
    if danger {
        (t.colors.negative, 0.75)
    } else {
        (t.colors.ink_2, 1.)
    }
}

/// A choice of a menu with a second line (`.mi` with `.sub`), and a check on the chosen
/// one: the levels of a paired device.
pub fn menu_choice(
    t: &Theme,
    id: impl Into<ElementId>,
    text: &str,
    sub: &str,
    chosen: bool,
) -> Stateful<Div> {
    let (item, group) = item_base(t, id.into(), false, false);
    choice_item(item, chosen)
        .items_start()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().child(text.to_owned()))
                .child(
                    item_part(t, &group, t.colors.ink_2, false)
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .child(sub.to_owned()),
                ),
        )
        .child(
            div()
                .flex_none()
                .w(px(12.))
                .mt(px(4.))
                .when(chosen, |d| d.child(item_check(t, &group, false))),
        )
}

/// A choice of a select menu (`.mi`, with `.tx` and `.sub`): the text, an optional
/// second line, and the check of the current choice (`.ck`) at the right, in the middle
/// of the item. `hovered` fills it as the item under the pointer (`.mi.hl`).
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
            item_part(t, &group, t.colors.ink_2, hovered)
                .text_size(px(12.))
                .line_height(px(16.))
                .truncate()
                .child(sub.to_owned()),
        );
    }
    choice_item(item, chosen)
        .child(tx)
        .when(chosen, |d| d.child(item_check(t, &group, hovered)))
}

/// A choice of a menu with no icon: its text, a second line (`.mi .sub`), and a check
/// when it is chosen. "Automatic · Heart" over "The English voice in Settings".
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
                    item_part(t, &group, t.colors.ink_2, false)
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .child(crate::fit::fit_text(sub.to_owned(), 1)),
                ),
        )
        .when(chosen, |d| d.child(item_check(t, &group, false)))
}

/// A choice of a menu with a short word after its text on the same line (`.mi` with a
/// `.sub` beside the label): a voice and its accent, "Heart  American".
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
                // GPUI's `items_baseline` lines up the bottoms of the boxes, not the
                // baselines: the name and the aside share one line box of 20 px instead, so
                // that "Heart" and "American" sit on one baseline (`.vn`).
                .items_start()
                .gap(px(8.))
                .child(div().flex_none().h(px(20.)).child(text.to_owned()))
                .child(
                    item_part(t, &group, t.colors.ink_2, false)
                        .min_w_0()
                        .h(px(20.))
                        .text_size(px(12.))
                        .line_height(px(20.))
                        .child(crate::fit::fit_text(aside.to_owned(), 1)),
                ),
        )
        .when(chosen, |d| d.child(item_check(t, &group, false)))
}

/// A line of a menu with something before its text (a status dot), a second line that
/// wraps (`.mi .sub`), and a check when it is chosen: the status menu of a book.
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
            item_part(t, &group, t.colors.ink_2, false)
                .text_size(px(12.))
                .line_height(px(16.)),
            SharedString::from(sub.to_owned()),
        ));
    }
    choice_item(item, chosen)
        .child(lead)
        .child(tx)
        .when(chosen, |d| d.child(item_check(t, &group, false)))
}

/// A library of the switcher on another device (`LibrarySwitcherRemote.dc.html`): as
/// [`menu_row`], and after the count, the books available offline with the download
/// icon ("412 books · ⤓ 12 offline").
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
    let on = t.colors.on_accent;
    let line = item_part(t, &group, t.colors.ink_2, false)
        .flex()
        .items_center()
        .gap(px(4.))
        .text_size(px(12.))
        .line_height(px(16.))
        .when_some(sub, |d, sub| d.child(format!("{sub} ·")))
        .child(
            icon(Icon::Download, 11., c(t.colors.ink_2))
                .group_hover(group.clone(), move |s| s.text_color(c(on))),
        )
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

/// The rest of the pointer on an item before its submenu opens, or before a rest on another
/// item closes the open submenu (`docs/ui/components.md`, "ui::menu").
pub const SUBMENU_REST: Duration = Duration::from_millis(150);

/// The wait of a pointer that stops inside the safe triangle ([`SafeTriangle`]) before it
/// counts as a rest on the item under it.
pub const SUBMENU_AIM_WAIT: Duration = Duration::from_millis(300);

/// The safe triangle of an open submenu: the place where the pointer left the item of the
/// submenu, and the top corner and the bottom corner of the near edge of the submenu. A
/// submenu at the left of its menu makes a triangle that points to the left.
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

    /// True if `at` is inside the triangle or on its edges.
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

/// Where the pointer is, for a [`SubmenuPointer`]: on the item of the submenu `K`, on
/// another place of the menu, in the open submenu, or outside both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPlace<K> {
    Parent(K),
    Item,
    Submenu,
    Outside,
}

/// A wait that a move of the pointer starts. After `wait`, the owner calls
/// [`SubmenuPointer::rested`] with `token`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubmenuRest {
    pub wait: Duration,
    pub token: u64,
}

/// What a move of the pointer did: the rest that it started, and `changed` if the menu
/// draws differently (the highlight, the focus of the submenu).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubmenuMoved {
    pub rest: Option<SubmenuRest>,
    pub changed: bool,
}

/// The open submenu of a menu, and how the pointer opens and closes it, as the menus of
/// macOS, Windows, and GTK do (`BookMenu.dc.html`). The owner of a menu with a
/// [`menu_parent`] keeps one, sends each move of the pointer to [`SubmenuPointer::moved`],
/// and calls [`SubmenuPointer::rested`] when the wait of the rest ends. "More actions" of a
/// book does this in `crates/ryn-ui/src/book/submenus.rs`.
///
/// - A rest of [`SUBMENU_REST`] on an item opens its submenu, and a rest on another item
///   closes the open submenu. A submenu that the pointer opens leaves the focus in its menu.
/// - While the pointer moves inside the [`SafeTriangle`], a rest on another item does not
///   switch the submenu. A stop of [`SUBMENU_AIM_WAIT`] inside the triangle counts as a
///   rest on the item under the pointer. A move out of the triangle ends it.
/// - The focus moves into the submenu when the pointer enters it, on a press of its item,
///   and on Right ([`SubmenuPointer::press`]). A press on the item of the open submenu keeps
///   it open.
/// - A scroll moves the items under a pointer that does not move: it opens no submenu.
/// - The submenu stays while the pointer is outside the menus, and while a text field of the
///   submenu has the focus: then the items that the pointer crosses take no highlight.
#[derive(Debug, Clone)]
pub struct SubmenuPointer<K> {
    open: Option<K>,
    focused: bool,
    /// Where the pointer was last on the item of the open submenu: the apex of the triangle.
    apex: Option<Point<Pixels>>,
    aiming: bool,
    last: Option<Point<Pixels>>,
    /// The rest that runs: the submenu that it opens, `None` to close the open one.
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
    /// The open submenu.
    pub fn open(&self) -> Option<K> {
        self.open
    }

    /// True if the open submenu takes the keyboard focus ([`submenu`]).
    pub fn focused(&self) -> bool {
        self.open.is_some() && self.focused
    }

    /// True while the pointer moves inside the safe triangle, or over the menu while a text
    /// field of the open submenu has the focus: the items that it crosses take no highlight
    /// ([`menu_parent`], [`MenuAction::passing`]).
    pub fn aiming(&self) -> bool {
        self.aiming
    }

    /// A press on the item of `sub`, or Right on it: its submenu opens at once, or stays
    /// open, and takes the focus.
    pub fn press(&mut self, sub: K) {
        self.end_rest();
        self.aiming = false;
        self.open = Some(sub);
        self.focused = true;
    }

    /// Escape, Left, a choice, or a press outside the menus: the submenu closes.
    pub fn close(&mut self) {
        self.end_rest();
        self.open = None;
        self.focused = false;
        self.apex = None;
        self.aiming = false;
    }

    /// A move of the pointer to `at`, which is at `place`. `submenu` is where the open
    /// submenu is drawn. `held` is true while a text field of the open submenu has the
    /// focus: a rest on another item does not close the submenu.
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

    /// The wait of `token` ended. If the pointer did not move since, it rested: the submenu
    /// of the item under it opens, or the open submenu closes. True if the menu draws
    /// differently.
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
