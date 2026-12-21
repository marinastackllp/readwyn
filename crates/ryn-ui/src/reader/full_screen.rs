//! Full screen of the reader and of the comic reader in a window (`docs/reading/reader.md`,
//! "Full screen", `ReaderFullScreen.dc.html`). The rules are in
//! `ryn_view::reader::full_screen`. This module holds what the two readers share in the
//! window: the state and its timer, the button of the top bar, the listener of the pointer,
//! the places of the bars, and the hidden pointer.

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

/// The room of the button of full screen in the top bar: 32 px and the gap of the bar.
pub const BUTTON_ROOM: f32 = 36.0;

/// The full screen of one reader, with its timer and its window.
#[derive(Default)]
pub struct FullScreenUi {
    pub state: FullScreen,
    /// The task that waits for the next deadline of [`FullScreen::deadline`], and that
    /// deadline.
    timer: Option<(Instant, Task<()>)>,
    /// The window of the reader at its last frame: the close of the reader gives it back its
    /// size.
    window: Option<AnyWindowHandle>,
    /// The height at the top of the window that the system covers when it shows its menu
    /// bar and title strip (macOS, `Window::full_screen_top_cover`): the top bar shows under
    /// it. Zero outside the mode and on Linux and Windows.
    top_cover: f32,
    /// The appearance that the mode gave the parts of the window that the system draws: the
    /// title strip of macOS takes the darkness of the ground of the reader. None: the
    /// appearance of the system.
    system_dark: Option<bool>,
}

/// The bars of a reader in their places ([`FullScreenUi::place_bars`]): the rooms above and
/// under the pages, and the bars over the page in full screen.
pub struct PlacedBars {
    pub top_room: Option<Div>,
    pub bottom_room: Option<Div>,
    pub top: Option<Div>,
    pub bottom: Option<Div>,
}

/// What the frame of a reader learned about full screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame {
    /// Nothing changed.
    Same,
    /// The window became full screen while the reader shows: the mode started.
    Started,
    /// The window left full screen with the system: the mode ended.
    Ended,
}

impl FullScreenUi {
    pub fn on(&self) -> bool {
        self.state.on()
    }

    /// The cover of the system at the top of the window: the top bar shows under it.
    pub fn top_cover(&self) -> f32 {
        self.top_cover
    }

    /// Where the bars of a reader go. Outside full screen they take their room above and
    /// under the pages. In full screen each bar lies over the page while it shows. If
    /// `ground` is true, the pages keep the ground of `ReaderFullScreen.dc.html` above and
    /// under them ([`GROUND_TOP`], [`GROUND_BOTTOM`]); if it is false, the pages fill the
    /// window. A hidden bar waits above or under the window: the keyboard and a screen
    /// reader still reach it, and the pointer does not.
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

    /// The frame of the reader: it follows the window, holds the bars (`held`: the top bar,
    /// the footer), and waits for the next deadline. `dark`: the ground of the reader is
    /// dark. `get` finds this state in the view.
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
        // The clock of the executor: a test moves it.
        let now = cx.background_executor().now();
        self.state.hold(held.0, held.1, now);
        self.wait(cx, get);
        frame
    }

    /// The button or the key of full screen: the mode starts or ends, and the window
    /// follows. It returns true if the mode is on now.
    pub fn toggle(&mut self, window: &mut Window) -> bool {
        if self.state.toggle(window.is_fullscreen()) == WindowChange::Toggle {
            window.toggle_fullscreen();
        }
        self.state.on()
    }

    /// Escape in full screen: the mode ends, and the window leaves the full screen that the
    /// reader made.
    pub fn leave(&mut self, window: &mut Window) {
        if self.state.leave(window.is_fullscreen()) == WindowChange::Toggle {
            window.toggle_fullscreen();
        }
    }

    /// The reader closes: the window leaves the full screen that the reader made, once the
    /// event that closes the reader ends. The next book opens with its bars.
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

    /// A move of the pointer to `y` in `window`, whose top bar and footer are `bars` high.
    /// The top bar is higher by the cover of the system. The reader draws again if a bar or
    /// the pointer shows.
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

    /// Waits for the next deadline: a bar hides, or the pointer hides. One task waits; a
    /// nearer deadline replaces it.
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

/// The listener of the pointer of a reader in full screen: each move of the pointer in the
/// window, also over a panel or a popover that stops it, reaches `on_move` with its height
/// in the window.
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

/// The hidden pointer of full screen: while it rests over the page, the window draws no
/// pointer until it moves.
pub fn hidden_pointer() -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        |_, _, window, _| window.set_window_cursor_style(CursorStyle::None),
    )
    .absolute()
    .size_0()
}

/// The room above and under the window where a hidden bar waits: no shadow of it shows.
const AWAY: f32 = 120.0;

/// The top bar over the page in full screen (`ReaderFullScreenTop.dc.html`): on the ground,
/// with a line and a shadow under it. A hidden bar (`shown` false) waits above the window.
/// `cover` is the cover of the system at the top of the window (`FullScreenUi::top_cover`):
/// the bar has that much ground above its controls, so the menu bar and the title strip of
/// macOS show over the ground and the controls show under them.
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
        .child(bar)
}

/// The footer over the page in full screen (`ReaderFullScreenBottom.dc.html`): on the
/// ground, with a line and a shadow over it. A hidden footer (`shown` false) waits under the
/// window.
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
        .child(footer)
}

/// The button of full screen in the top bar: "Full screen", or in full screen "Exit full
/// screen". `id` is its id; a reader adds the press.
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

/// The keys of full screen for a screen reader: Escape leaves it.
pub fn spoken_start() -> String {
    text!(
        "reader-full-screen-spoken",
        shortcut = crate::keys::label(text!("ui-key-escape")).as_str()
    )
}
