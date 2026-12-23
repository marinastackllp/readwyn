//! The parts that the bars of the reader and of the comic reader share: the top bar
//! (`.rtb`), the footer (`.rfoot`), the progress track (`.track`), and the turn buttons
//! (`.turn`). A reader gives each part its ids and what it shows.

use gpui::{
    AnyElement, App, Bounds, Div, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, Stateful, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};

use super::TOOLBAR_HEIGHT;
use crate::assets::{Icon, icon};
use crate::fit::fit_text;
use crate::theme::{self, Theme};
use crate::ui::{self, TextStyled, c};

pub const FOOTER_INSET: f32 = 40.0;

pub fn title_bar_space() -> Div {
    div().flex_1().min_w_0().h_full().on_mouse_down(
        MouseButton::Left,
        |event: &MouseDownEvent, window, _| {
            let y = f32::from(event.position.y);
            if crate::window::is_title_bar_double_click(y, event.click_count) {
                window.titlebar_double_click();
            }
        },
    )
}

/// The least width of the back button: its arrow and its padding.
pub const BACK_MIN: f32 = 40.0;

/// The least room of the title of the back button. The buttons of the bar drop their
/// labels, and the middle gets narrower or drops its title, before the back title gets
/// narrower than this. A shorter title keeps its whole width.
pub const BACK_TITLE_LEAST: f32 = 160.0;

/// The least width of the back button with `title`: its arrow and its padding, the gap
/// after the arrow, and the title up to [`BACK_TITLE_LEAST`]. A translation of the labels
/// of the bar can be much wider than English: without this least, the back title got the
/// room that was left ("Midd…", "The Lan…").
pub fn back_least(t: &Theme, window: &Window, title: &str) -> f32 {
    let title = (label_width(t, window, title).ceil() + 1.0).min(BACK_TITLE_LEAST);
    BACK_MIN + 7.0 + title
}

/// How much wider a button of the top bar is with its label than without it
/// (`bars::bar_button`): its padding of 13 px on each side, its lead of 15 px, and the gap
/// of 7 px after the lead, less the 32 px of the button without its label.
pub const LABEL_ROOM: f32 = 13.0 + 15.0 + 7.0 + 13.0 - 32.0;

/// The width of `label` in a button of the top bar (13.5 px, medium).
pub fn label_width(t: &Theme, window: &Window, label: &str) -> f32 {
    ui::text_width(window, label, t.text.body.family, 13.5, 500.)
}

/// The width of a pill of the middle of the top bar ([`pill`]) with the text `text` and a
/// glyph of `glyph` px: its padding, its edge, the glyph, and the gap after the glyph.
pub fn pill_width(t: &Theme, window: &Window, text: &str, glyph: f32) -> f32 {
    ui::text_width(window, text, t.text.body.family, 12., 500.) + 2.0 * 10.0 + 2.0 + glyph + 6.0
}

pub fn back_button(
    t: &Theme,
    id: &'static str,
    title_selector: &'static str,
    title: String,
    tip: &'static str,
) -> Stateful<Div> {
    let hover = t.colors.hover;
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex()
        // The arrow stays when the title has no room (the find bar at 200 %).
        .min_w(px(BACK_MIN))
        .items_center()
        .gap(px(7.))
        .h(px(32.))
        .px(px(13.))
        .rounded(px(8.))
        .cursor_pointer()
        .face(t.text.body.family, 13.5, 500.)
        .text_color(c(t.colors.ink))
        .hover(move |s| s.bg(c(hover)))
        // The arrow is in the colour of the text: the `svg` of the `.btn` of the boards has
        // `stroke="currentColor"`, and `.btn svg` sets no colour.
        .child(icon(Icon::Back, 14., c(t.colors.ink)))
        .child(
            div()
                .debug_selector(move || title_selector.into())
                .min_w_0()
                .overflow_hidden()
                .child(fit_text(title, 1)),
        )
        .tooltip(move |_, cx| gpui::AppContext::new(cx, |_| ui::Tooltip(tip.into())).into())
}

/// The left part of the top bar: the room of the window controls (`lead`,
/// `crate::chrome::Chrome::bar_lead`), `back`, and the empty room. On macOS the window
/// controls take the start of the bar; the back button starts 16 px after them. On Linux
/// and Windows the controls are at the end of the bar, and the back button starts 20 px in
/// (`.rtb`). The back button keeps `least` px ([`BACK_MIN`], or [`back_least`]): the
/// middle gets narrower first.
pub fn bar_left(back: impl IntoElement, lead: f32, least: f32) -> Div {
    div()
        .flex_1()
        .flex_basis(px(0.))
        .min_w(px(lead + least))
        .h_full()
        .flex()
        .items_center()
        .child(div().flex_none().w(px(lead)))
        .child(back)
        .child(title_bar_space())
}

pub fn bar_center(room: f32) -> Div {
    div()
        .flex()
        .flex_shrink()
        .min_w_0()
        .max_w(px(room))
        .items_center()
        .gap(px(8.))
}

pub fn bar_title(t: &Theme, selector: &'static str, title: String) -> Div {
    div()
        .debug_selector(move || selector.into())
        .min_w_0()
        .overflow_hidden()
        .text_size(px(12.5))
        .line_height(px(17.))
        .text_color(c(t.colors.ink_2))
        .child(fit_text(title, 1))
}

pub fn bar_right() -> Div {
    div()
        .flex_1()
        .flex_basis(px(0.))
        .min_w_0()
        .h_full()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(4.))
        .child(title_bar_space())
}

/// The right part of the top bar of a file: it keeps the width of its buttons. In a narrow
/// window the middle then moves left, 8 px or more from the add button (the gaps of the
/// bar), and never goes under it. The padding keeps the 8 px also where the window controls
/// end the bar and leave no free room in this part (Windows).
pub fn bar_right_of_file() -> Div {
    bar_right().min_w(gpui::Length::Auto).pl(px(4.))
}

/// The right padding of the top bar.
pub const TOP_BAR_RIGHT: f32 = 16.0;

/// The top bar. The left and the right part share the room evenly, so the middle stays
/// in the middle of the window.
pub fn top_bar(t: &Theme, left: Div, center: Option<Div>, right: Div) -> Div {
    crate::chrome::drag_area(div())
        .h(px(TOOLBAR_HEIGHT))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(4.))
        .px(px(TOP_BAR_RIGHT))
        .text_color(c(t.colors.ink))
        .child(left)
        .children(center)
        .child(right)
}

pub struct Pill {
    pub id: &'static str,
    pub glyph: Icon,
    pub glyph_size: f32,
    pub text: &'static str,
    pub tip: &'static str,
}

/// A pill of the middle of the top bar (`.pill`).
pub fn pill(t: &Theme, pill: Pill) -> Stateful<Div> {
    let Pill {
        id,
        glyph,
        glyph_size,
        text,
        tip,
    } = pill;
    div()
        .id(id)
        .debug_selector(move || id.into())
        .flex_none()
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(24.))
        .px(px(10.))
        .rounded(px(12.))
        .bg(c(t.colors.well))
        .border_1()
        .border_color(c(t.colors.line))
        .face(t.text.body.family, 12., 500.)
        .text_color(c(t.colors.ink_2))
        .child(icon(glyph, glyph_size, c(t.colors.icon)))
        .child(text)
        .tooltip(move |_, cx| gpui::AppContext::new(cx, |_| ui::Tooltip(tip.into())).into())
}

/// The stable key of the node of the place in the footer (`gpui::A11y::key`).
const PLACE_KEY: u64 = 0x7265_6164_6572_706c;

pub struct FooterLine {
    pub line: &'static str,
    pub start: Option<AnyElement>,
    pub percent: (&'static str, String),
    /// What a screen reader says of the place: the page line and the percent in words.
    pub spoken: String,
    /// True if a screen reader hears a new `spoken` as news (a live announcement). A place
    /// whose page is not known yet is no news (`folio::SpokenPlace`).
    pub live: bool,
    pub end: (&'static str, Option<String>),
    /// True if the end is the address of a link: it ends with "…" in at most 40 % of the
    /// line. Any other end is a sentence (the time left, the place that is not saved): it
    /// takes the room that it needs, and ends with "…" only if the line has no room.
    pub end_is_address: bool,
}

/// The line of the footer (`.rfoot .ln`): the start, the percent, and the end, with a
/// `.grow` on each side of the percent. The percent stays midway between the start and
/// the end. Without an end (while the player bar shows, on the last spread), it stays in
/// the middle of the line, as the hidden copy of the page at the end of
/// `ReaderListening.dc.html` keeps it.
pub fn footer_line(t: &Theme, line: FooterLine) -> Div {
    let (percent_selector, percent) = line.percent;
    let (end_selector, end) = line.end;
    let end_is_address = line.end_is_address;
    let selector = line.line;
    let spoken = line.spoken;
    let live = if line.live {
        gpui::Live::Polite
    } else {
        gpui::Live::Off
    };
    let percent = div()
        // A screen reader speaks the new place after each page turn. The node keeps
        // its id while a turn changes the nodes before it: a new live node is spoken
        // even with the same place, and VoiceOver ends its reading for it.
        .a11y(
            gpui::A11y::new(gpui::Role::Status)
                .label(spoken)
                .live(live)
                .key(PLACE_KEY),
        )
        .debug_selector(move || percent_selector.into())
        .flex_none()
        .text_color(c(t.colors.ink))
        .font_weight(gpui::FontWeight::MEDIUM)
        // The status says the percent in its words: the text of the percent would
        // be a second node, and VoiceOver says its change while it reads on.
        .child(div().a11y_hidden().child(percent));
    let row = div()
        .debug_selector(move || selector.into())
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(12.));
    match end {
        Some(end) => row
            .children(line.start)
            .child(div().flex_1())
            .child(percent)
            .child(div().flex_1())
            .child(
                // A long address of a link ends with an ellipsis in at most 40 % of the
                // line. A sentence takes its room: a cut can drop its end, and a
                // translation's end can be its meaning ("சேமிக்கப்படாது", "is not saved").
                div()
                    .debug_selector(move || end_selector.into())
                    .flex_shrink()
                    .min_w_0()
                    .when(end_is_address, |d| d.max_w(gpui::relative(0.4)))
                    .child(fit_text(end, 1)),
            ),
        // Two sides of the same share: the start at the left of the first.
        None => row
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .children(line.start),
            )
            .child(percent)
            .child(div().flex_1().min_w_0()),
    }
}

/// The footer (`.rfoot`), `height` high: the track at the top, then the line under 18 px
/// (6 px of padding, the 4 px track, and 8 px), and 16 px of padding.
pub fn footer(t: &Theme, height: f32, track: Div, line: Div) -> Div {
    div()
        .h(px(height))
        .flex_none()
        .relative()
        .face(t.text.body.family, 12.5, 400.)
        .tnum()
        .text_color(c(t.colors.ink_2))
        .child(
            div()
                .absolute()
                .top_0()
                .left(px(FOOTER_INSET))
                .right(px(FOOTER_INSET))
                .child(track),
        )
        .child(
            div()
                .absolute()
                .top(px(FOOTER_LINE_TOP))
                .left(px(FOOTER_INSET))
                .right(px(FOOTER_INSET))
                .h(px(height - FOOTER_LINE_TOP - FOOTER_BOTTOM))
                .flex()
                .items_center()
                .child(line),
        )
}

/// The top of the line of the footer: 6 px of padding, the 4 px track, and 8 px.
pub const FOOTER_LINE_TOP: f32 = 18.0;
/// The padding under the line of the footer.
const FOOTER_BOTTOM: f32 = 16.0;

pub fn track_at(share: f32) -> gpui::DefiniteLength {
    gpui::relative(share.clamp(0., 1.))
}

/// The progress of the track, `share` wide. A site adds the side that it starts on.
pub fn track_fill(t: &Theme, share: f32) -> Div {
    div()
        .absolute()
        .top(px(6.))
        .h(px(4.))
        .w(track_at(share))
        .rounded(px(2.))
        .bg(c(t.colors.accent))
}

pub struct Track {
    pub id: &'static str,
    pub thumb_selector: &'static str,
    /// The place of the thumb, from 0 to 1.
    pub thumb: f32,
    /// What lies between the line and the thumb, in order.
    pub marks: Vec<AnyElement>,
    pub bounds: TrackBounds,
    /// The name of the slider for a screen reader, Voice Control, and Switch Control.
    pub name: gpui::SharedString,
}

/// The bounds of the track at the last paint.
pub type TrackBounds = std::rc::Rc<std::cell::Cell<Option<Bounds<Pixels>>>>;

/// The progress track (`.track`): a 4 px line, the marks of the site, and a white thumb in
/// 16 px. The press takes 24 px, 8 px above them, as each click target
/// (`docs/ui/accessibility.md`); the margin keeps the layout of the 16 px, and the press
/// stays above the footer.
pub fn track(
    t: &Theme,
    track: Track,
    on_press: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let Track {
        id,
        thumb_selector,
        thumb,
        marks,
        bounds,
        name,
    } = track;
    let drawn = div()
        .relative()
        .w_full()
        .h(px(16.))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(6.))
                .h(px(4.))
                .rounded(px(2.))
                .bg(c(t.colors.line)),
        )
        .children(marks)
        .child(
            div()
                .debug_selector(move || thumb_selector.into())
                .absolute()
                .left(track_at(thumb))
                .ml(px(-7.))
                .top(px(1.))
                .size(px(14.))
                .rounded_full()
                .bg(gpui::white())
                .shadow(theme::shadows(&[theme::Shadow::new(
                    0., 1., 3., 0., 0x00000073,
                )])),
        );
    let line = div()
        .id(id)
        .debug_selector(move || id.into())
        .w_full()
        .h(px(24.))
        .mt(px(-8.))
        .pt(px(8.))
        .cursor_pointer()
        // A slider in percent. A step of the screen reader, Voice Control, or Switch
        // Control is the arrow key of the page: it turns the page (`Window::a11y_perform`).
        .a11y(
            gpui::A11y::labeled(gpui::Role::Slider, name).number(gpui::A11yNumber {
                value: f64::from((thumb * 100.0).round()),
                min: 0.0,
                max: 100.0,
                step: Some(1.0),
            }),
        )
        .child(drawn)
        .on_mouse_down(MouseButton::Left, on_press);
    div()
        .on_children_prepainted(move |children, _, _| bounds.set(children.first().copied()))
        .child(line)
}

pub fn share_under(bounds: Bounds<Pixels>, position: Point<Pixels>) -> f32 {
    let width = f32::from(bounds.size.width).max(1.0);
    let share = (f32::from(position.x) - f32::from(bounds.origin.x)) / width;
    share.clamp(0.0, 1.0)
}

/// A turn button (`.turn`): a 40 px circle with a chevron, which points left if `flip`,
/// at `top` in the area. A site adds the side and the press.
pub fn turn_button(
    t: &Theme,
    id: &'static str,
    label: &'static str,
    flip: bool,
    top: f32,
) -> Stateful<Div> {
    let (ink, ink_2, edge) = (t.colors.ink, t.colors.ink_2, t.colors.ctrl_line);
    let mut glyph = icon(Icon::ChevronRight, 16., c(ink_2));
    if flip {
        glyph = glyph.with_transformation(gpui::Transformation::rotate(gpui::radians(
            std::f32::consts::PI,
        )));
    }
    div()
        .id(id)
        .debug_selector(move || id.into())
        .absolute()
        .top(px(top))
        .size(px(40.))
        .rounded_full()
        .border_1()
        .border_color(c(edge))
        .bg(c(t.colors.ctrl))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.border_color(c(ink_2)).text_color(c(ink)))
        .child(glyph)
        .a11y(gpui::A11y::labeled(gpui::Role::Button, label))
        .tooltip(move |_, cx| gpui::AppContext::new(cx, |_| ui::Tooltip(label.into())).into())
}
