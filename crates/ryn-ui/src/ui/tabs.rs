//! The segmented control (`.seg`) and its items, the underlined tab (`.tab`), and the
//! round chips (`.chip`).

use gpui::{
    A11y, Div, ElementId, FocusHandle, FontWeight, InteractiveElement, ParentElement, Role,
    Stateful, Styled, div, px,
};

use super::{TextStyled, c};
use crate::assets::{Icon, icon};
use crate::theme::{Rgba, Theme, shadows};

/// A segmented control (`.seg`). Its items are [`tab`]s.
pub fn seg(t: &Theme) -> Div {
    seg_ground(t)
        .rounded(px(9.))
        .border_1()
        .border_color(c(t.colors.line))
}

fn seg_ground(t: &Theme) -> Div {
    div()
        .a11y(A11y::new(Role::TabList))
        .flex()
        .flex_none()
        .flex_wrap()
        .gap(px(2.))
        .p(px(1.))
        .bg(c(t.colors.seg))
}

/// The small segmented control in the label of a field (`.seg.mini`). Its items are
/// [`tab_mini`]s. The line of the chosen item lies on the line of the control. GPUI paints
/// a border over the children, so the control draws its line as its first child
/// (docs/ui/gpui.md, "Borders over children").
pub fn seg_mini(t: &Theme) -> Div {
    seg_ground(t).relative().rounded(px(7.)).child(
        div()
            .absolute()
            .inset_0()
            .rounded(px(7.))
            .border_1()
            .border_color(c(t.colors.line)),
    )
}

/// An item of [`seg_mini`] (`.seg.mini button`).
pub fn tab_mini(t: &Theme, id: impl Into<ElementId>, label: &str, on: bool) -> Stateful<Div> {
    tab(t, id, label, None, on)
        .h(px(22.))
        .px(px(8.))
        .rounded(px(6.))
        .text_size(px(12.))
}

/// An item of a segmented control (`.seg button`). A screen reader hears a tab with its
/// state, and the row is a tab list.
pub fn tab(
    t: &Theme,
    id: impl Into<ElementId>,
    label: &str,
    count: Option<u32>,
    on: bool,
) -> Stateful<Div> {
    let shown = count.map(|count| ryn_view::state::grouped(u64::from(count)));
    // The tab has its words as its name, and its texts are not nodes of their own:
    // otherwise flat review reads each tab twice ("All 21 All 21", `docs/ui/accessibility.md`,
    // "The robots").
    let mut words = div()
        .a11y_hidden()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(label.to_owned());
    if let Some(shown) = &shown {
        words = words.child(div().text_size(px(12.)).tnum().child(shown.clone()));
    }
    let d = tab_base(t, id, on)
        .a11y(A11y::labeled(Role::Tab, spoken(label, shown.as_deref())).selected(on))
        .child(words);
    crate::chrome::claim(d)
}

/// The name of a tab for a screen reader: its label, and the count that it shows.
fn spoken(label: &str, count: Option<&str>) -> String {
    match count {
        Some(count) => ryn_text::text!("ui-tab-count", label = label, count = count),
        None => label.to_owned(),
    }
}

/// An item of a segmented control whose label is a name that can be long: it shrinks
/// with its row, never past `max` px, and the name ends with "…" (Stats › the library).
pub fn tab_name(
    t: &Theme,
    id: impl Into<ElementId>,
    name: &str,
    on: bool,
    max: f32,
) -> Stateful<Div> {
    let d = tab_base(t, id, on)
        .a11y(A11y::labeled(Role::Tab, name.to_owned()).selected(on))
        .flex_shrink()
        .min_w_0()
        .max_w(px(max))
        .child(
            div()
                .a11y_hidden()
                .min_w_0()
                .child(crate::fit::fit_text(name.to_owned(), 1)),
        );
    crate::chrome::claim(d)
}

fn tab_base(t: &Theme, id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    let colors = &t.colors;
    let mut d = div()
        .id(id)
        .a11y(A11y::new(Role::Tab).selected(on))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .h(px(28.))
        .px(px(11.))
        .rounded(px(7.))
        .whitespace_nowrap()
        .cursor_pointer()
        .face(t.text.body.family, 13.5, 500.)
        .text_color(c(colors.ink_2));
    if on {
        d = d
            .bg(c(colors.ctrl))
            .text_color(c(colors.ink))
            .font_weight(FontWeight(600.))
            .shadow(shadows(&[
                crate::theme::Shadow::new(0., 1., 2., 0., 0x0d10171f),
                crate::theme::Shadow::new(0., 0., 0., 1., colors.ctrl_line),
            ]));
    } else {
        let hover = colors.ink;
        d = d.hover(move |s| s.text_color(c(hover)));
    }
    d
}

/// An icon item of a segmented control: the grid, the list, and the 3D library. As
/// `.seg a` of `quire.css`: 28 px high, 11 px in on each side of the 14 px icon (36 px).
/// `label` names the item for a screen reader.
pub fn tab_icon(
    t: &Theme,
    id: impl Into<ElementId>,
    glyph: Icon,
    label: &str,
    on: bool,
) -> Stateful<Div> {
    let colors = &t.colors;
    let ink = if on { colors.ink } else { colors.ink_2 };
    let d = div()
        .id(id)
        .a11y(A11y::labeled(Role::Tab, label.to_owned()).selected(on))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(28.))
        .px(px(11.))
        .rounded(px(7.))
        .cursor_pointer()
        .child(icon(glyph, 14., c(ink)));
    let d = crate::chrome::claim(d);
    if on {
        d.bg(c(colors.ctrl)).shadow(shadows(&[
            crate::theme::Shadow::new(0., 1., 2., 0., 0x0d10171f),
            crate::theme::Shadow::new(0., 0., 0., 1., colors.ctrl_line),
        ]))
    } else {
        d
    }
}

/// The row of [`underline_tab`]s (`.tabs`): 24 px between the tabs and a hairline under
/// the row. The line of the chosen tab covers the hairline, as `margin-bottom: -1px`
/// does in `quire.css`. GPUI paints the border of a div after its children, so a
/// `border_b` of the row would cover the lower pixel of that line: the hairline is the
/// first child of the row instead, and the tabs paint over it. If the tabs do not fit the
/// row (a translation, Larger text), the last tabs wrap to a second row over the hairline.
pub fn tab_bar(t: &Theme) -> Div {
    div()
        .relative()
        .flex()
        .flex_wrap()
        .gap_x(px(24.))
        // The 1 px of the hairline, under the 1 px that each tab gives back (`mb(-1)`).
        .pb(px(1.))
        .child(
            div()
                .debug_selector(|| "tab-bar-rule".into())
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(px(1.))
                .bg(c(t.colors.line)),
        )
}

/// A tab with a line under it (`.tab`): the sections of the book screen.
pub fn underline_tab(
    t: &Theme,
    id: impl Into<ElementId>,
    label: &str,
    count: Option<u32>,
    on: bool,
) -> Stateful<Div> {
    let colors = &t.colors;
    let hover = colors.ink;
    let shown = count.map(|count| count.to_string());
    let mut d = div()
        .id(id)
        .a11y(A11y::labeled(Role::Tab, spoken(label, shown.as_deref())).selected(on))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .pt(px(10.))
        .pb(px(9.))
        .mb(px(-1.))
        .border_b_2()
        .border_color(c(if on { colors.accent_line } else { 0 }))
        .cursor_pointer()
        .whitespace_nowrap()
        .face(t.text.body.family, 13.5, if on { 600. } else { 500. })
        .text_color(c(if on { colors.ink } else { colors.ink_2 }));
    if !on {
        d = d.hover(move |s| s.text_color(c(hover)));
    }
    // The texts are in the name of the tab, not nodes of their own.
    let mut words = div()
        .a11y_hidden()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(label.to_owned());
    if let Some(shown) = shown {
        words = words.child(
            div()
                .text_size(px(12.5))
                .font_weight(FontWeight(500.))
                .text_color(c(colors.ink_2))
                .child(shown),
        );
    }
    d.child(words)
}

/// A round chip (`.chip`). `dot` puts a colour dot before the label.
pub fn round_chip(
    t: &Theme,
    id: impl Into<ElementId>,
    label: &str,
    dot: Option<Rgba>,
    on: bool,
) -> Stateful<Div> {
    let colors = &t.colors;
    let (fill, edge, ink) = if on {
        (colors.accent_wash, colors.accent_line, colors.accent_ink)
    } else {
        (colors.ctrl, colors.ctrl_line, colors.ink)
    };
    let hover = colors.ink_2;
    let mut d = div()
        .id(id)
        .a11y(A11y::new(Role::Button).toggled(on))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .h(px(28.))
        .px(px(11.))
        .rounded(px(14.))
        .border_1()
        .border_color(c(edge))
        .bg(c(fill))
        .text_color(c(ink))
        .face(t.text.body.family, 12.5, 500.)
        .whitespace_nowrap()
        .cursor_pointer();
    if !on {
        d = d.hover(move |s| s.border_color(c(hover)));
    }
    if let Some(dot) = dot {
        d = d.child(div().flex_none().size(px(9.)).rounded_full().bg(c(dot)));
    }
    d.child(label.to_owned())
}

/// The dashed chip that adds (`.chip.add`): "+ Add to shelf".
pub fn add_chip(t: &Theme, id: impl Into<ElementId>, label: &str) -> Stateful<Div> {
    let colors = &t.colors;
    let hover = colors.ink_2;
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .h(px(28.))
        .px(px(11.))
        .rounded(px(14.))
        .border_1()
        .border_dashed()
        .border_color(c(colors.ctrl_line))
        .bg(c(colors.ctrl))
        .text_color(c(colors.ink_2))
        .face(t.text.body.family, 12.5, 500.)
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |s| s.border_color(c(hover)))
        .child(icon(Icon::Plus, 12., c(colors.ink_2)))
        .child(label.to_owned())
}

/// A choice of a few values in the look of a segmented control (`.seg`): for a screen
/// reader a radio group with the name `name`. Its items are [`seg_option`]s. The site
/// gives the arrow keys with [`choice_step`].
pub fn seg_choice(t: &Theme, name: &str) -> Div {
    seg(t)
        .flex_nowrap()
        .a11y(A11y::labeled(Role::RadioGroup, name.to_owned()))
}

/// An item of [`seg_choice`]: a radio button with its state, the item `index` of `count`.
/// Only the chosen item is a tab stop: Tab leaves the group, and the arrow keys of the site
/// move in it.
pub fn seg_option(
    t: &Theme,
    id: impl Into<ElementId>,
    label: &str,
    on: bool,
    index: usize,
    count: usize,
) -> Stateful<Div> {
    let item = tab_base(t, id, on)
        .a11y(
            A11y::labeled(Role::RadioButton, label.to_owned())
                .toggled(on)
                .position(index + 1, count),
        )
        // The radio button has its label as its name: the text is not a node of its own.
        .child(div().a11y_hidden().child(label.to_owned()));
    if on { item } else { item.no_tab() }
}

/// The step of an arrow key in a radio group: +1 for → and ↓, -1 for ← and ↑.
pub fn choice_step(event: &gpui::KeyDownEvent) -> Option<isize> {
    if event.keystroke.modifiers.modified() {
        return None;
    }
    match event.keystroke.key.as_str() {
        "right" | "down" => Some(1),
        "left" | "up" => Some(-1),
        _ => None,
    }
}

/// The end that Home or End of `event` chooses in a row of tabs: `Some(false)` for the
/// first item, `Some(true)` for the last, `None` for any other key.
pub fn choice_end(event: &gpui::KeyDownEvent) -> Option<bool> {
    if event.keystroke.modifiers.modified() {
        return None;
    }
    match event.keystroke.key.as_str() {
        "home" => Some(false),
        "end" => Some(true),
        _ => None,
    }
}

/// The item that a key chooses in a row of tabs, or in a choice of one, whose item `now` of
/// `count` is chosen: the arrow keys choose the item after or before, round the ends
/// ([`choice_step`]), and Home and End the first and the last item ([`choice_end`]). `None`
/// for any other key, and in an empty row (`docs/ui/accessibility.md`, "The robots").
pub fn choice_move(event: &gpui::KeyDownEvent, now: usize, count: usize) -> Option<usize> {
    if count > 0
        && let Some(last) = choice_end(event)
    {
        return Some(if last { count - 1 } else { 0 });
    }
    choice_arrow_move(event, now, count)
}

/// The item that an arrow key chooses in a choice of one whose item `now` of `count` is
/// chosen: the item after or before, round the ends ([`choice_step`]). Home and End are left
/// to the parent: a choice in a tab of Settings takes only the arrow keys, and Home and End
/// scroll the tab (`docs/ui/accessibility.md`, "The robots").
pub fn choice_arrow_move(event: &gpui::KeyDownEvent, now: usize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let step = choice_step(event)?;
    Some((now as isize + step).rem_euclid(count as isize) as usize)
}

/// An item of a row of tabs that is one tab stop, as a radio group: the chosen item holds
/// `focus`, and the others are not tab stops. The row moves the choice with the arrow keys
/// ([`choice_step`]) and gives `focus` to the new item.
pub fn roving(item: Stateful<Div>, on: bool, focus: &FocusHandle) -> Stateful<Div> {
    if on {
        item.track_focus(focus)
    } else {
        item.no_tab()
    }
}
