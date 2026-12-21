//! The notices (`.notice`), the alert (`.alert`), and the layer under a sheet (`.scrim`).

use gpui::{
    AnyElement, Div, ElementId, FontWeight, InteractiveElement, ParentElement, Stateful, Styled,
    div, px,
};

use super::{c, sm};
use crate::assets::{Icon, icon};
use crate::theme::{Theme, shadows};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    /// `well` with a `line` edge and an `icon` icon.
    Plain,
    /// `accent-wash` with an `accent-ink` icon.
    Info,
    /// `warn-wash` with a `warn` icon.
    Warn,
}

/// The weight of the first line of a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Title {
    /// `.notice .tx > span`: `quire.css` sets no weight (`Sync.dc.html`).
    Plain,
    /// `<b style="font-weight: 600">` (`LibraryOffline.dc.html`).
    Strong,
}

fn title_weight(title: Title) -> FontWeight {
    match title {
        Title::Plain => FontWeight(400.),
        Title::Strong => FontWeight(600.),
    }
}

/// A notice (`.notice`): a well with an icon, a first line in the regular weight, and a
/// muted second line.
pub fn notice(t: &Theme, icon_name: Icon, title: &str, text: &str) -> Div {
    notice_of(t, NoticeKind::Plain, icon_name, title, text)
}

/// A notice of a kind (`.notice.info`, `.notice.warn`).
pub fn notice_of(t: &Theme, kind: NoticeKind, icon_name: Icon, title: &str, text: &str) -> Div {
    notice_with(t, kind, icon_name, (title, Title::Plain), text)
}

/// A notice of a kind whose first line is semibold: the notice of a library that does
/// not answer (`LibraryOffline.dc.html`).
pub fn notice_strong_of(
    t: &Theme,
    kind: NoticeKind,
    icon_name: Icon,
    title: &str,
    text: &str,
) -> Div {
    notice_with(t, kind, icon_name, (title, Title::Strong), text)
}

fn notice_with(
    t: &Theme,
    kind: NoticeKind,
    icon_name: Icon,
    (title, weight): (&str, Title),
    text: &str,
) -> Div {
    let colors = &t.colors;
    let (fill, glyph) = match kind {
        NoticeKind::Plain => (colors.well, colors.icon),
        NoticeKind::Info => (colors.accent_wash, colors.accent_ink),
        NoticeKind::Warn => (colors.warn_wash, colors.warn),
    };
    let mut d = div()
        .flex()
        .items_start()
        .gap(px(12.))
        .px(px(14.))
        .py(px(12.))
        .rounded(px(12.))
        .bg(c(fill))
        .text_size(px(13.5))
        .line_height(px(20.))
        .text_color(c(colors.ink))
        .child(
            div()
                .flex_none()
                .mt(px(1.))
                .child(icon(icon_name, 16., c(glyph))),
        );
    // `.notice` has a 1 px border; `.notice.info` and `.notice.warn` only make it
    // transparent (`quire.css`), so the box keeps its height.
    let edge = if kind == NoticeKind::Plain {
        colors.line
    } else {
        fill
    };
    d = d.border_1().border_color(c(edge));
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
                .text_color(c(colors.ink_2))
                .child(text.to_owned()),
        );
    }
    d.child(tx)
}

/// The width of an alert (`.alert`).
pub const ALERT_WIDTH: f32 = 300.;
/// The widest alert: a button with a long label widens its alert up to this width.
const ALERT_MAX: f32 = 440.;

/// The width of an alert whose buttons (`full_width`, `Size::Medium`) have the labels
/// `labels`: `ALERT_WIDTH`, or wider if a label needs more room to stay on one line, up to
/// `ALERT_MAX` and the window less 24 px at each side. A translation is often longer than
/// English (Tamil "முதலில் ஒத்திசை, பிறகு அனுப்பு"): the alert grows, so that the button keeps
/// one line. A label that is still wider wraps inside its button.
pub fn alert_width(window: &gpui::Window, t: &Theme, labels: &[&str]) -> f32 {
    // The alert pads its buttons by 20 px at each side. The weight of a primary label is
    // the widest.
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

/// An alert (`.alert`). It is a modal dialog and a trap (`tab_trap()`): it takes the focus
/// when it opens and gives it back when it closes.
pub fn alert(
    t: &Theme,
    id: impl Into<ElementId>,
    title: &str,
    text: &str,
    actions: Vec<AnyElement>,
) -> Stateful<Div> {
    alert_of_width(t, id, (title, text), actions, ALERT_WIDTH)
}

/// An alert (`.alert`) `width` px wide ([`alert_width`]).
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

/// An alert (`.alert`) that a screen reader speaks at once as it shows, as an error toast:
/// nothing that the user did asked for it. It has the role Alert and an assertive live
/// setting. Its title is its name and its text its
/// description; the drawn words are hidden, so that they are not said a second time. The
/// 3D library that could not open shows it (`Library3dFailed.dc.html`).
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
        .child(words(
            div()
                .text_size(px(14.))
                .line_height(px(20.))
                .font_weight(FontWeight(600.))
                .child(title.to_owned()),
        ))
        .child(words(sm(t).child(text.to_owned())))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .w_full()
                .mt(px(10.))
                .children(actions),
        )
}

/// The tag "Experimental" (`.pill` at 20 px high and 11 px text): a sync with an e-reader is
/// experimental in the beta (`Sync.dc.html`, `SyncReview.dc.html`, `BookSendAgain.dc.html`),
/// and so is a change of a sync (`SyncKindleCollections.dc.html`).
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

/// The layer under a sheet or an alert (`.scrim`).
pub fn scrim(t: &Theme, id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        // A click on the scrim closes what is over it; it is no control of its own.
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
