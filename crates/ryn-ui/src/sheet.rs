use gpui::{
    AnyElement, App, ClickEvent, Context, Div, ElementId, Entity, FocusHandle, Focusable,
    FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement, ScrollHandle,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};

use crate::assets::{Icon, icon};
use crate::input::TextInput;
use crate::theme::{self, Theme};
use crate::ui::{self, Kind, TextStyled, c};
use crate::window::CloseDialog;

pub const ALERT_CONTEXT: &str = "BookAlert";

pub fn width(window: &Window, max: f32) -> f32 {
    (f32::from(window.viewport_size().width) - 48.).clamp(0., max)
}

pub fn height(window: &Window, top: f32, bottom: f32) -> f32 {
    (f32::from(window.viewport_size().height) - top - bottom).max(0.)
}

pub fn head_shell(t: &Theme) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .pt(px(20.))
        .px(px(24.))
        .pb(px(16.))
        .border_b_1()
        .border_color(c(t.colors.line))
}

pub fn title(text: impl IntoElement) -> Div {
    div()
        .text_size(px(17.))
        .line_height(px(24.))
        .font_weight(FontWeight(600.))
        .child(text)
}

pub fn head(t: &Theme, heading: impl IntoElement, line: impl IntoElement) -> Div {
    head_shell(t)
        .child(title(heading))
        .child(ui::sm(t).child(line))
}

pub fn lead_head(t: &Theme, lead: Div, heading: impl IntoElement) -> Div {
    head_shell(t)
        .child(lead)
        .child(title(heading).text_color(c(t.colors.ink)))
}

/// The sheet clips to a rectangle, so the foot needs its own round corners.
pub fn foot(t: &Theme) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .py(px(14.))
        .px(px(24.))
        .border_t_1()
        .border_color(c(t.colors.line))
        .bg(c(t.colors.well))
        .rounded_b(px(t.shape.sheet))
}

pub struct TickFoot {
    pub cancel: &'static str,
    pub apply: &'static str,
    pub summary: String,
    pub apply_label: String,
    pub enabled: bool,
}

pub fn tick_foot(
    t: &Theme,
    foot_text: TickFoot,
    on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_apply: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let enabled = foot_text.enabled;
    foot(t)
        .child(ui::sm(t).tnum().flex_1().min_w_0().child(foot_text.summary))
        .child(
            ui::button(foot_text.cancel, Kind::Normal)
                .label(ryn_text::text!("ui-sheet-cancel"))
                .build(t)
                .on_click(on_cancel),
        )
        .child(
            ui::button(foot_text.apply, Kind::Primary)
                .label(foot_text.apply_label)
                .disabled(!enabled)
                .build(t)
                .when(enabled, |b| b.on_click(on_apply)),
        )
}

pub fn summary(t: &Theme, count: impl IntoElement) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_baseline()
        .gap(px(4.))
        .type_style(&theme::ty::SM)
        .text_color(c(t.colors.ink_2))
        .child(
            div()
                .flex_none()
                .font_weight(FontWeight(600.))
                .text_color(c(t.colors.ink))
                .child(count),
        )
}

/// One text, so a long translation wraps under the count, not in a column beside it.
pub fn summary_with_note(t: &Theme, count: String, note: Option<String>) -> Div {
    let Some(note) = note else {
        return summary(t, count);
    };
    let bold = 0..count.len();
    let line = gpui::StyledText::new(ryn_text::join_sentences([count.as_str(), note.as_str()]))
        .with_highlights([(
            bold,
            gpui::HighlightStyle {
                font_weight: Some(FontWeight(600.)),
                color: Some(c(t.colors.ink)),
                ..Default::default()
            },
        )]);
    div()
        .flex_1()
        .min_w_0()
        .type_style(&theme::ty::SM)
        .text_color(c(t.colors.ink_2))
        .child(line)
}

pub fn review_body(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .pt(px(4.))
        .px(px(24.))
        .pb(px(8.))
        .flex()
        .flex_col()
}

pub fn columns_body(
    id: &'static str,
    scroll: &ScrollHandle,
    side: impl IntoElement,
    form: impl IntoElement,
) -> Stateful<Div> {
    div()
        .id(id)
        .track_scroll(scroll)
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .pt(px(20.))
        .px(px(24.))
        .pb(px(20.))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(28.))
                .child(side)
                .child(form),
        )
}

pub fn panel(
    t: &Theme,
    id: impl Into<ElementId>,
    selector: impl FnOnce() -> String,
    width: f32,
) -> Stateful<Div> {
    waiting_panel(t, id, selector, width).tab_trap()
}

/// For a sheet that waits for a reply before its first focus. A tab trap gives the focus to the
/// first field in the first frame, and Orca would say the dialog before the reply.
pub fn waiting_panel(
    t: &Theme,
    id: impl Into<ElementId>,
    selector: impl FnOnce() -> String,
    width: f32,
) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(selector)
        .a11y(gpui::A11y::new(gpui::Role::Dialog).modal())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .w(px(width))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(14.))
        .bg(c(t.colors.panel))
        .shadow(theme::shadows(t.shadow.sheet))
        .text_color(c(t.colors.ink))
}

pub fn backdrop(t: &Theme, id: impl Into<ElementId>, top: f32) -> Stateful<Div> {
    ui::scrim(t, id).items_start().pt(px(top))
}

pub fn group(t: &Theme, rule: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .pt(px(12.))
        .pb(px(6.))
        .when(rule, |d| d.border_t_1().border_color(c(t.colors.line)))
}

pub fn kept_group(t: &Theme, column: f32, rows: impl IntoIterator<Item = (String, String)>) -> Div {
    let colors = &t.colors;
    let mut kept = group(t, true).child(
        ui::sm(t).py(px(4.)).child(
            div()
                .font_weight(FontWeight(600.))
                .text_color(c(colors.ink))
                .child(ryn_text::text!("ui-sheet-kept")),
        ),
    );
    for (title, reason) in rows {
        kept = kept.child(
            div()
                .flex()
                .gap(px(10.))
                .py(px(6.))
                .child(
                    div()
                        .w(px(column))
                        .flex_none()
                        .min_w_0()
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .font_weight(FontWeight(600.))
                        .text_color(c(colors.ink_2))
                        .child(crate::fit::fit_text(title, 1)),
                )
                .child(ui::sm(t).flex_1().min_w_0().child(reason)),
        );
    }
    kept
}

pub fn blank_thumb(t: &Theme, width: f32) -> Div {
    div()
        .w(px(width))
        .h(px(width * 1.5))
        .flex_none()
        .rounded(px(2.))
        .bg(c(t.colors.cover_blank))
        .border_1()
        .border_color(c(t.colors.line))
}

pub struct AlertText<'a> {
    pub scrim: &'static str,
    pub id: &'static str,
    pub title: &'a str,
    pub text: &'a str,
    pub buttons: Vec<AnyElement>,
}

pub fn alert(t: &Theme, alert: AlertText) -> Stateful<Div> {
    let id = alert.id;
    ui::scrim(t, alert.scrim).items_center().child(
        ui::alert(t, id, alert.title, alert.text, alert.buttons).debug_selector(move || id.into()),
    )
}

/// A dialog, not an alert: Orca says the name and the description of a dialog when the focus goes
/// into it, and of an alert nothing.
pub fn focused_alert(t: &Theme, text: AlertText, focus: &FocusHandle) -> Stateful<Div> {
    focused_alert_of_width(t, text, focus, ui::ALERT_WIDTH)
}

pub fn focused_alert_of_width(
    t: &Theme,
    text: AlertText,
    focus: &FocusHandle,
    width: f32,
) -> Stateful<Div> {
    let id = text.id;
    let a11y = gpui::A11y::labeled(gpui::Role::Dialog, text.title.to_owned())
        .description(text.text.to_owned())
        .modal();
    ui::scrim(t, text.scrim)
        .items_center()
        .child(
            ui::alert_of_width(t, id, (text.title, text.text), text.buttons, width)
                .a11y(a11y)
                .debug_selector(move || id.into()),
        )
        .key_context(ALERT_CONTEXT)
        .track_focus(focus)
}

pub fn alert_button(
    t: &Theme,
    id: &'static str,
    kind: Kind,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    ui::button(id, kind)
        .label(label)
        .full_width()
        .build(t)
        .when(kind == Kind::Danger, |b| b.font_weight(FontWeight(600.)))
        .debug_selector(move || id.into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncFirstAnswer {
    SyncFirst,
    Now,
    Cancel,
}

pub struct SyncFirstAlert<'a> {
    pub scrim: &'static str,
    pub id: &'static str,
    pub title: &'a str,
    pub text: &'a str,
    pub sync_first: Option<(&'static str, &'static str)>,
    pub now: (&'static str, Kind, &'static str),
    pub cancel: (&'static str, &'static str),
}

pub fn sync_first_alert<V: 'static>(
    t: &Theme,
    alert: SyncFirstAlert,
    focus: &FocusHandle,
    window: &Window,
    cx: &mut Context<V>,
    answer: fn(&mut V, SyncFirstAnswer, &mut Window, &mut Context<V>),
) -> Stateful<Div> {
    let mut labels = vec![alert.now.2, alert.cancel.1];
    labels.extend(alert.sync_first.map(|(_, label)| label));
    let width = ui::alert_width(window, t, &labels);
    let button =
        |id, kind, label, chosen: SyncFirstAnswer| {
            alert_button(t, id, kind, label)
                .on_click(cx.listener(move |view, _: &ClickEvent, window, cx| {
                    answer(view, chosen, window, cx)
                }))
                .into_any_element()
        };
    let mut buttons = Vec::new();
    if let Some((id, label)) = alert.sync_first {
        buttons.push(
            div()
                .flex()
                .justify_center()
                .child(ui::experimental_tag(t))
                .into_any_element(),
        );
        buttons.push(button(id, Kind::Primary, label, SyncFirstAnswer::SyncFirst));
    }
    let (id, kind, label) = alert.now;
    buttons.push(button(id, kind, label, SyncFirstAnswer::Now));
    let (id, label) = alert.cancel;
    buttons.push(button(id, Kind::Normal, label, SyncFirstAnswer::Cancel));
    focused_alert_of_width(
        t,
        AlertText {
            scrim: alert.scrim,
            id: alert.id,
            title: alert.title,
            text: alert.text,
            buttons,
        },
        focus,
        width,
    )
    .on_action(cx.listener(move |view, _: &CloseDialog, window, cx| {
        answer(view, SyncFirstAnswer::Cancel, window, cx)
    }))
}

pub fn alert_over_sheet(t: &Theme, text: AlertText, focus: &FocusHandle) -> Stateful<Div> {
    focused_alert(t, text, focus)
        .bg(gpui::transparent_black())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

pub fn pair(a: Div, b: Div) -> Div {
    div()
        .flex()
        .gap(px(16.))
        .child(a.flex_1().min_w_0())
        .child(b.flex_1().min_w_0())
}

pub fn input_box(
    t: &Theme,
    input: &Entity<TextInput>,
    changed: bool,
    window: &Window,
    cx: &App,
) -> Div {
    let focus = input.focus_handle(cx);
    let focused = focus.is_focused(window);
    ui::inp(t, changed, focused)
        .cursor_text()
        .on_mouse_down(MouseButton::Left, move |_, window, _| window.focus(&focus))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .child(input.clone()),
        )
}

/// The id of the button that removes the name at `index`: the name, not its place, so no other name
/// takes the id after the removal. A book can hold a name twice.
pub fn name_remove_id(field: &str, names: &[String], index: usize) -> String {
    let name = &names[index];
    let same = |names: &[String]| names.iter().filter(|n| *n == name).count();
    let (nth, of) = (same(&names[..index]), same(names));
    format!("remove-{field}-{nth}-{of}-{name}")
}

pub fn name_remove(t: &Theme, id: impl Into<SharedString>, tip: Option<String>) -> Stateful<Div> {
    let hover = t.colors.hover;
    div()
        .id(id.into())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(16.))
        .rounded(px(4.))
        .cursor_pointer()
        .hover(move |s| s.bg(c(hover)))
        .child(icon(Icon::Close, 10., c(t.colors.icon)))
        .when_some(tip, |d, tip| {
            let text: SharedString = tip.into();
            d.a11y(gpui::A11y::labeled(gpui::Role::Button, text.clone()))
                .tooltip(move |_, cx| {
                    gpui::AppContext::new(cx, |_| ui::Tooltip(text.clone())).into()
                })
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

pub const NAME_INPUT_LEAST: f32 = 70.;

pub fn name_input_size(empty: bool) -> f32 {
    if empty { 13.5 } else { 12.5 }
}

pub fn name_input(input: impl IntoElement, empty: bool) -> Div {
    let (line, height) = if empty { (20., 20.) } else { (17., 22.) };
    div()
        .flex_1()
        .min_w(px(NAME_INPUT_LEAST))
        .h(px(height))
        .overflow_hidden()
        .flex()
        .items_center()
        .text_size(px(name_input_size(empty)))
        .line_height(px(line))
        .child(input)
}

pub fn is_tab_or_shift_tab(event: &gpui::KeyDownEvent) -> bool {
    let keys = &event.keystroke;
    keys.key == "tab"
        && !keys.modifiers.secondary()
        && !keys.modifiers.control
        && !keys.modifiers.alt
}

pub fn option_shell(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_start()
        .gap(px(10.))
        .py(px(7.))
        .cursor_pointer()
}
