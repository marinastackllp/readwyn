//! The parts that the sheets and the alerts of the windows share: the head, the body,
//! the foot, the panel on its scrim, the "Left as they are" group of a review, and the
//! small fields of the edit sheets.
//!
//! Each part draws one element tree of the design (`.sheet`, `.scrim`). A site adds its
//! ids, its handlers, and what differs on it to the element that a part gives.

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

/// The shell of a head (`.sh-h`): the room and the line under it.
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

/// The foot of a sheet (`.sh-f`), without its children. It has the round corners of the
/// sheet itself: the sheet clips to a rectangle.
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
    pub ticked: usize,
}

pub fn tick_foot(
    t: &Theme,
    foot_text: TickFoot,
    on_cancel: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_apply: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let ticked = foot_text.ticked;
    // A long summary wraps, so the buttons keep their whole labels inside the sheet.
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
                .disabled(ticked == 0)
                .build(t)
                .when(ticked > 0, |b| b.on_click(on_apply)),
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

/// The summary of a sheet foot with a note after its count, as one text that wraps: the
/// count in `ink` and 600, then the note (`.sm.muted` with a bold count,
/// `EditDetailsFetched.dc.html`). A long translation wraps under the count, not in a
/// column of its own beside it.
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

/// The panel of a sheet (`.sheet`), `width` wide: a column that clips its children. A
/// click inside it does not reach the scrim. A site adds the height. The panel is a tab
/// trap and a modal dialog: the frame that first draws it gives the focus to a control in
/// it, and the focus goes back when it closes.
pub fn panel(
    t: &Theme,
    id: impl Into<ElementId>,
    selector: impl FnOnce() -> String,
    width: f32,
) -> Stateful<Div> {
    waiting_panel(t, id, selector, width).tab_trap()
}

/// [`panel`] without its tab trap, for a sheet that waits for a reply before it gives its
/// first focus. The trap would give the focus to the first field of the sheet in its first
/// frame, and Orca would say the dialog before the reply. The focus stays where it was until
/// the sheet uses [`panel`] and moves the focus into it in the same frame.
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

/// A group of a review (`.grp`). With `rule`, a line separates it from the group above.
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

/// An empty frame for a book without a cover (`.th.blank`), `width` wide.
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

/// An alert that takes the focus. For a screen reader it is a modal dialog with its title
/// as its name and its text as its description: Orca says the name and the description of a
/// dialog when the focus goes into it, and of an alert nothing. As an alert, "Remove book"
/// would be all that the reader hears of the question.
pub fn focused_alert(t: &Theme, text: AlertText, focus: &FocusHandle) -> Stateful<Div> {
    focused_alert_of_width(t, text, focus, ui::ALERT_WIDTH)
}

/// [`focused_alert`] `width` px wide: `ui::alert_width` widens an alert for the labels of
/// its buttons.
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

/// A button of an alert (`.alert .acts .btn`): as wide as the alert, its label in 600 on a
/// button that removes something.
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

/// The answer to a [`SyncFirstAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncFirstAnswer {
    /// The default button: the sync Device → Readwyn first, then the change.
    SyncFirst,
    /// The change without the sync.
    Now,
    /// Cancel or Escape: the device stays as it is.
    Cancel,
}

/// An alert before a change of an e-reader that can lose reading
/// (`BookSendAgain.dc.html`, `BookRemoveFromDevice.dc.html`,
/// `SettingsDevicesRestore.dc.html`): its default button syncs Device → Readwyn first, under
/// the tag "Experimental". Each button is an id and a label.
pub struct SyncFirstAlert<'a> {
    pub scrim: &'static str,
    pub id: &'static str,
    pub title: &'a str,
    pub text: &'a str,
    /// `None`: no sync can run first. The alert then has only `now` and `cancel`.
    pub sync_first: Option<(&'static str, &'static str)>,
    /// The button of the change without the sync, with its kind.
    pub now: (&'static str, Kind, &'static str),
    pub cancel: (&'static str, &'static str),
}

/// Draws `alert`, as wide as each of its buttons needs to keep its label on one line
/// (`ui::alert_width`). `answer` takes the click of a button, and Escape as Cancel.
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
        // The tag of the sync of the default button under it.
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

/// An alert over a sheet (`Alerts.dc.html`). The scrim of the sheet already dims the
/// window: this layer only centres the alert and takes the clicks.
pub fn alert_over_sheet(t: &Theme, text: AlertText, focus: &FocusHandle) -> Stateful<Div> {
    focused_alert(t, text, focus)
        .bg(gpui::transparent_black())
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// Two fields side by side (`.g2`).
pub fn pair(a: Div, b: Div) -> Div {
    div()
        .flex()
        .gap(px(16.))
        .child(a.flex_1().min_w_0())
        .child(b.flex_1().min_w_0())
}

/// A text input in a field box (`.inp`): the fill of a changed field, and the focus ring
/// while it has the keyboard focus. A click anywhere in the box focuses it.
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
            // The tip is also its name for a screen reader: "Remove George Eliot".
            d.a11y(gpui::A11y::labeled(gpui::Role::Button, text.clone()))
                .tooltip(move |_, cx| {
                    gpui::AppContext::new(cx, |_| ui::Tooltip(text.clone())).into()
                })
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// The narrowest that the field of [`name_input`] gets beside the names.
pub const NAME_INPUT_LEAST: f32 = 70.;

/// The size of the text of [`name_input`].
pub fn name_input_size(empty: bool) -> f32 {
    if empty { 13.5 } else { 12.5 }
}

/// The field that adds a name, after the names of its well. An `empty` well has the text
/// and the height of a text field (`.inp`: "Mixed values"); beside names the text is as
/// small as they are.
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

/// The shell of an option with a mark and its text (`.opt`).
pub fn option_shell(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_start()
        .gap(px(10.))
        .py(px(7.))
        .cursor_pointer()
}
