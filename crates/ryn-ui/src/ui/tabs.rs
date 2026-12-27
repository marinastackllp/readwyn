use gpui::{
    A11y, Div, ElementId, FocusHandle, FontWeight, InteractiveElement, ParentElement, Role,
    Stateful, Styled, div, px,
};

use super::{TextStyled, c};
use crate::assets::{Icon, icon};
use crate::theme::{Rgba, Theme, shadows};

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

/// GPUI paints a border over the children, so the control draws its line as its first child.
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

pub fn tab_mini(t: &Theme, id: impl Into<ElementId>, label: &str, on: bool) -> Stateful<Div> {
    tab(t, id, label, None, on)
        .h(px(22.))
        .px(px(8.))
        .rounded(px(6.))
        .text_size(px(12.))
}

pub fn tab(
    t: &Theme,
    id: impl Into<ElementId>,
    label: &str,
    count: Option<u32>,
    on: bool,
) -> Stateful<Div> {
    let shown = count.map(|count| ryn_view::state::grouped(u64::from(count)));
    // If the texts are nodes of their own, flat review reads each tab twice ("All 21 All 21").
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

fn spoken(label: &str, count: Option<&str>) -> String {
    match count {
        Some(count) => ryn_text::text!("ui-tab-count", label = label, count = count),
        None => label.to_owned(),
    }
}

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

/// GPUI paints the border of a div after its children: a `border_b` here would cover the lower
/// pixel of the line of the chosen tab.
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
    // A chip with a maximum width cuts its label.
    d.child(
        div()
            .min_w_0()
            .child(crate::fit::fit_text(label.to_owned(), 1)),
    )
}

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

pub fn seg_choice(t: &Theme, name: &str) -> Div {
    seg(t)
        .flex_nowrap()
        .a11y(A11y::labeled(Role::RadioGroup, name.to_owned()))
}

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
        .child(div().a11y_hidden().child(label.to_owned()));
    if on { item } else { item.no_tab() }
}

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

pub fn choice_move(event: &gpui::KeyDownEvent, now: usize, count: usize) -> Option<usize> {
    if count > 0
        && let Some(last) = choice_end(event)
    {
        return Some(if last { count - 1 } else { 0 });
    }
    choice_arrow_move(event, now, count)
}

/// Home and End are left to the parent: they scroll the tab of Settings that holds the choice.
pub fn choice_arrow_move(event: &gpui::KeyDownEvent, now: usize, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let step = choice_step(event)?;
    Some((now as isize + step).rem_euclid(count as isize) as usize)
}

pub fn roving(item: Stateful<Div>, on: bool, focus: &FocusHandle) -> Stateful<Div> {
    if on {
        item.track_focus(focus)
    } else {
        item.no_tab()
    }
}
