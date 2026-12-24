use std::time::Instant;

use gpui::{
    AnyWindowHandle, App, Context, CursorStyle, Div, InteractiveElement, IntoElement,
    MouseMoveEvent, ParentElement, Stateful, Styled, Task, Window, div, prelude::FluentBuilder, px,
};
use ryn_text::text;
use ryn_view::reader::full_screen::{FullScreen, WindowChange};

use crate::assets::{Icon, icon};
use crate::theme::{self, Theme};
use crate::ui::c;

pub use ryn_view::reader::full_screen::{GROUND_BOTTOM, GROUND_TOP};

/// The button of 32 px and the gap of the bar.
pub const BUTTON_ROOM: f32 = 36.0;

#[derive(Default)]
pub struct FullScreenUi {
    pub state: FullScreen,
    timer: Option<(Instant, Task<()>)>,
    window: Option<AnyWindowHandle>,
    /// macOS covers this height at the top of the window when it shows its menu bar and title
    /// strip: the top bar shows under it.
    top_cover: f32,
    system_dark: Option<bool>,
}

pub struct PlacedBars {
    pub top_room: Option<Div>,
    pub bottom_room: Option<Div>,
    pub top: Option<Div>,
    pub bottom: Option<Div>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    Same,
    Started,
    Ended,
}

impl FullScreenUi {
    pub fn on(&self) -> bool {
        self.state.on()
    }

    pub fn top_cover(&self) -> f32 {
        self.top_cover
    }

    /// A hidden bar waits above or under the window, so that the keyboard and a screen reader still
    /// reach it.
    pub fn place_bars(&self, t: &Theme, top: Div, bottom: Div, ground: bool) -> PlacedBars {
        if !self.on() {
            return PlacedBars {
                top_room: Some(top),
                bottom_room: Some(bottom),
                top: None,
                bottom: None,
            };
        }
        let room = |height: f32| ground.then(|| div().flex_none().h(px(height)));
        PlacedBars {
            top_room: room(GROUND_TOP),
            bottom_room: room(GROUND_BOTTOM),
            top: Some(over_top(t, top, self.state.shows_top(), self.top_cover)),
            bottom: Some(over_bottom(t, bottom, self.state.shows_bottom())),
        }
    }

    pub fn frame<V: 'static>(
        &mut self,
        window: &Window,
        held: (bool, bool),
        dark: bool,
        cx: &mut Context<V>,
        get: fn(&mut V) -> &mut FullScreenUi,
    ) -> Frame {
        self.window = Some(window.window_handle());
        let was_on = self.state.on();
        self.state.follow_window(window.is_fullscreen());
        let frame = match (was_on, self.state.on()) {
            (false, true) => Frame::Started,
            (true, false) => Frame::Ended,
            _ => Frame::Same,
        };
        let on = self.state.on();
        self.top_cover = if on {
            f32::from(window.full_screen_top_cover())
        } else {
            0.
        };
        let system_dark = on.then_some(dark);
        if system_dark != self.system_dark {
            window.set_system_parts_dark(system_dark);
            self.system_dark = system_dark;
        }
        let now = cx.background_executor().now();
        self.state.hold(held.0, held.1, now);
        self.wait(cx, get);
        frame
    }

    pub fn toggle(&mut self, window: &mut Window) -> bool {
        if self.state.toggle(window.is_fullscreen()) == WindowChange::Toggle {
            window.toggle_fullscreen();
        }
        self.state.on()
    }

    pub fn leave(&mut self, window: &mut Window) {
        if self.state.leave(window.is_fullscreen()) == WindowChange::Toggle {
            window.toggle_fullscreen();
        }
    }

    /// The window leaves full screen once the event that closes the reader ends.
    pub fn close(&mut self, cx: &mut App) {
        if !self.state.on() {
            return;
        }
        self.top_cover = 0.;
        let system_dark = self.system_dark.take();
        let Some(handle) = self.window else {
            self.state = FullScreen::default();
            return;
        };
        let mut state = std::mem::take(&mut self.state);
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, _| {
                if system_dark.is_some() {
                    window.set_system_parts_dark(None);
                }
                if state.leave(window.is_fullscreen()) == WindowChange::Toggle {
                    window.toggle_fullscreen();
                }
            });
        });
    }

    pub fn pointer<V: 'static>(
        &mut self,
        y: f32,
        window: &Window,
        bars: (f32, f32),
        cx: &mut Context<V>,
        get: fn(&mut V) -> &mut FullScreenUi,
    ) {
        if !self.state.on() {
            return;
        }
        let height = f32::from(window.viewport_size().height);
        let bars = (bars.0 + self.top_cover, bars.1);
        if self
            .state
            .pointer(y, height, bars, cx.background_executor().now())
        {
            cx.notify();
        }
        self.wait(cx, get);
    }

    fn wait<V: 'static>(&mut self, cx: &mut Context<V>, get: fn(&mut V) -> &mut FullScreenUi) {
        let Some(at) = self.state.deadline() else {
            self.timer = None;
            return;
        };
        if self.timer.as_ref().is_some_and(|(waits, _)| *waits <= at) {
            return;
        }
        let task = cx.spawn(async move |this, cx| {
            let mut at = at;
            loop {
                let now = cx.background_executor().now();
                if at > now {
                    cx.background_executor().timer(at - now).await;
                }
                let next = this.update(cx, |view, cx| {
                    let full = get(view);
                    if full.state.tick(cx.background_executor().now()) {
                        cx.notify();
                    }
                    let next = full.state.deadline();
                    match (next, full.timer.as_mut()) {
                        (Some(next), Some((waits, _))) => *waits = next,
                        _ => full.timer = None,
                    }
                    next
                });
                match next {
                    Ok(Some(next)) => at = next,
                    _ => break,
                }
            }
        });
        self.timer = Some((at, task));
    }
}

/// In the capture phase, so that a move over a panel or a popover that stops it arrives too.
pub fn pointer_listener(
    on_move: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> gpui::Canvas<()> {
    let on_move = std::rc::Rc::new(on_move);
    gpui::canvas(
        |_, _, _| (),
        move |_, _, window, _| {
            let on_move = on_move.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Capture {
                    on_move(f32::from(event.position.y), window, cx);
                }
            });
        },
    )
}

pub fn hidden_pointer() -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        |_, _, window, _| window.set_window_cursor_style(CursorStyle::None),
    )
    .absolute()
    .size_0()
}

/// So far that no shadow of a hidden bar shows.
const AWAY: f32 = 120.0;

pub fn over_top(t: &Theme, bar: Div, shown: bool, cover: f32) -> Div {
    div()
        .absolute()
        .pt(px(cover))
        .when(shown, |d| d.top_0())
        .when(!shown, |d| d.bottom(gpui::relative(1.)).mb(px(AWAY)))
        .left_0()
        .right_0()
        .flex()
        .flex_col()
        .bg(c(t.colors.reader_ground))
        .border_b_1()
        .border_color(c(t.colors.line))
        .shadow(theme::shadows(&[theme::Shadow::new(
            0., 16., 32., -20., 0x00000080,
        )]))
        .block_mouse_except_scroll()
        .child(bar)
}

pub fn over_bottom(t: &Theme, footer: Div, shown: bool) -> Div {
    div()
        .absolute()
        .when(shown, |d| d.bottom_0())
        .when(!shown, |d| d.top(gpui::relative(1.)).mt(px(AWAY)))
        .left_0()
        .right_0()
        .flex()
        .flex_col()
        .bg(c(t.colors.reader_ground))
        .border_t_1()
        .border_color(c(t.colors.line))
        .shadow(theme::shadows(&[theme::Shadow::new(
            0., -16., 32., -20., 0x00000080,
        )]))
        .block_mouse_except_scroll()
        .child(footer)
}

pub fn button(t: &Theme, id: &'static str, on: bool) -> Stateful<Div> {
    let (glyph, label, tip) = if on {
        (
            Icon::FullScreenExit,
            text!("reader-full-screen-exit"),
            text!(
                "reader-full-screen-exit-tip",
                shortcut = crate::keys::label(text!("ui-key-escape")).as_str()
            ),
        )
    } else {
        (
            Icon::FullScreen,
            text!("reader-full-screen"),
            text!(
                "reader-full-screen-tip",
                shortcut = crate::keys::label(crate::menus::FULL_SCREEN_LABEL).as_str()
            ),
        )
    };
    super::bars::bar_button(
        t,
        id,
        icon(glyph, 15., c(t.colors.ink)).into_any_element(),
        None,
        Some(tip),
        false,
    )
    .a11y(gpui::A11y::labeled(gpui::Role::Button, label))
}

pub fn spoken_start() -> String {
    text!(
        "reader-full-screen-spoken",
        shortcut = crate::keys::label(text!("ui-key-escape")).as_str()
    )
}
