use gpui::{
    AnyElement, Div, ElementId, FontWeight, InteractiveElement, ParentElement, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};

use super::{c, sm};
use crate::assets::{Icon, icon};
use crate::theme::{Theme, shadows};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Plain,
    Info,
    Warn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Title {
    Plain,
    Strong,
}

fn title_weight(title: Title) -> FontWeight {
    match title {
        Title::Plain => FontWeight(400.),
        Title::Strong => FontWeight(600.),
    }
}

pub fn notice(t: &Theme, icon_name: Icon, title: &str, text: &str) -> Div {
    notice_of(t, NoticeKind::Plain, icon_name, title, text)
}

pub fn notice_of(t: &Theme, kind: NoticeKind, icon_name: Icon, title: &str, text: &str) -> Div {
    notice_with(t, kind, icon_name, (title, Title::Plain), text)
}

pub fn notice_strong_of(
    t: &Theme,
    kind: NoticeKind,
    icon_name: Icon,
    title: &str,
    text: &str,
) -> Div {
    notice_with(t, kind, icon_name, (title, Title::Strong), text)
}

/// The box of a notice with its icon, for a text and buttons of its own.
pub fn notice_shell(t: &Theme, kind: NoticeKind, icon_name: Icon) -> Div {
    let colors = &t.colors;
    let (fill, glyph) = match kind {
        NoticeKind::Plain => (colors.well, colors.icon),
        NoticeKind::Info => (colors.accent_wash, colors.accent_ink),
        NoticeKind::Warn => (colors.warn_wash, colors.warn),
    };
    // The coloured kinds have an invisible border, so that the box keeps its height.
    let edge = if kind == NoticeKind::Plain {
        colors.line
    } else {
        fill
    };
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .px(px(14.))
        .py(px(12.))
        .rounded(px(12.))
        .border_1()
        .border_color(c(edge))
        .bg(c(fill))
        .text_size(px(13.5))
        .line_height(px(20.))
        .text_color(c(colors.ink))
        .child(
            div()
                .flex_none()
                .mt(px(1.))
                .child(icon(icon_name, 16., c(glyph))),
        )
}

fn notice_with(
    t: &Theme,
    kind: NoticeKind,
    icon_name: Icon,
    (title, weight): (&str, Title),
    text: &str,
) -> Div {
    let mut tx = div().flex_1().min_w_0().flex().flex_col();
    if !title.is_empty() {
        tx = tx.child(
            div()
                .font_weight(title_weight(weight))
                .child(title.to_owned()),
        );
    }
    if !text.is_empty() {
        tx = tx.child(
            div()
                .text_size(px(12.5))
                .line_height(px(17.))
                .text_color(c(t.colors.ink_2))
                .child(text.to_owned()),
        );
    }
    notice_shell(t, kind, icon_name).child(tx)
}

pub const ALERT_WIDTH: f32 = 300.;
const ALERT_MAX: f32 = 440.;

pub fn alert_width(window: &gpui::Window, t: &Theme, labels: &[&str]) -> f32 {
    // The alert pads its buttons by 20 px at each side. The weight of a primary label is the
    // widest.
    let widest = labels
        .iter()
        .map(|label| {
            super::button("alert-width", super::Kind::Primary)
                .label(label.to_string())
                .one_line_width(window, t)
        })
        .fold(0., f32::max);
    let wanted = widest + 2. * 20.;
    let room = f32::from(window.viewport_size().width) - 48.;
    wanted.min(ALERT_MAX).min(room).max(ALERT_WIDTH)
}

pub fn alert(
    t: &Theme,
    id: impl Into<ElementId>,
    title: &str,
    text: &str,
    actions: Vec<AnyElement>,
) -> Stateful<Div> {
    alert_of_width(t, id, (title, text), actions, ALERT_WIDTH)
}

pub fn alert_of_width(
    t: &Theme,
    id: impl Into<ElementId>,
    (title, text): (&str, &str),
    actions: Vec<AnyElement>,
    width: f32,
) -> Stateful<Div> {
    alert_frame(t, id, (title, text), actions, false)
        .w(px(width))
        .a11y(
            gpui::A11y::labeled(gpui::Role::AlertDialog, title.to_owned())
                .description(text.to_owned())
                .modal(),
        )
}

/// The title and the text are the name and the description: the drawn words are hidden, so that
/// they are not said a second time.
pub fn spoken_alert(
    t: &Theme,
    id: impl Into<ElementId>,
    title: &str,
    text: &str,
    actions: Vec<AnyElement>,
) -> Stateful<Div> {
    alert_frame(t, id, (title, text), actions, true).a11y(
        gpui::A11y::labeled(gpui::Role::Alert, title.to_owned())
            .description(text.to_owned())
            .live(gpui::Live::Assertive),
    )
}

fn alert_frame(
    t: &Theme,
    id: impl Into<ElementId>,
    (title, text): (&str, &str),
    actions: Vec<AnyElement>,
    hide_words: bool,
) -> Stateful<Div> {
    let colors = &t.colors;
    let words = |d: Div| if hide_words { d.a11y_hidden() } else { d };
    // The mark is 53 of its 64 units high: 34 px draws it 28 px high.
    let tile = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(52.))
        .mb(px(4.))
        .rounded(px(13.))
        .bg(c(colors.accent))
        .child(icon(Icon::Mark, 34., c(colors.on_accent)))
        .a11y_hidden();
    div()
        .id(id)
        .tab_trap()
        .occlude()
        .w(px(ALERT_WIDTH))
        .max_h(gpui::relative(0.96))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.))
        .pt(px(22.))
        .px(px(20.))
        .pb(px(16.))
        .rounded(px(14.))
        .bg(c(colors.panel))
        .shadow(shadows(t.shadow.sheet))
        .text_color(c(colors.ink))
        .text_center()
        .child(tile)
        .child(
            div()
                .id("alert-words")
                .debug_selector(|| "alert-words".into())
                .w_full()
                .min_h_0()
                .overflow_y_scroll()
                .child(words(
                    div()
                        .text_size(px(14.))
                        .line_height(px(20.))
                        .font_weight(FontWeight(600.))
                        .child(title.to_owned()),
                ))
                .child(words(sm(t).mt(px(8.)).child(text.to_owned()))),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(8.))
                .w_full()
                .mt(px(10.))
                .children(actions),
        )
}

pub fn experimental_tag(t: &Theme) -> Div {
    let colors = &t.colors;
    div()
        .flex_none()
        .h(px(20.))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(px(10.))
        .bg(c(colors.well))
        .border_1()
        .border_color(c(colors.line))
        .text_size(px(11.))
        .line_height(px(14.))
        .font_weight(FontWeight(500.))
        .text_color(c(colors.ink_2))
        .child(ryn_text::text!("sync-notice-experimental"))
        .debug_selector(|| "experimental-tag".into())
}

pub fn scrim(t: &Theme, id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .a11y(gpui::A11y::new(gpui::Role::GenericContainer))
        .no_tab()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .justify_center()
        .bg(c(t.colors.scrim))
        .occlude()
}

#[cfg(test)]
#[path = "notice_tests.rs"]
mod tests;
