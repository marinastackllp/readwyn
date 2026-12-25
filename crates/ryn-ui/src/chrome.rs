//! The window has no transparent margin (client inset): the layout of the screens takes its sizes
//! from the size of the window.

use std::cell::Cell;

use gpui::{
    AnyElement, App, AppContext, BorderStyle, Bounds, CursorStyle, DispatchPhase, Div, Global,
    HitboxBehavior, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    Pixels, ResizeEdge, Size, Stateful, StatefulInteractiveElement, Styled, Tiling, Window,
    WindowDecorations, canvas, div, point, px,
};

use crate::assets::{Icon, icon};
use crate::theme::Theme;
use crate::ui::{self, c};

pub const CONTROL_SIZE: f32 = 24.0;
pub const CONTROL_GAP: f32 = 8.0;
pub const CONTROL_ICON: f32 = 12.0;
pub const CONTROLS_MARGIN: f32 = 8.0;
pub const EDGE: f32 = 5.0;
pub const CORNER: f32 = 16.0;
/// A press can come with a small move (a tablet, a touchpad). A move of the window at once takes
/// the second press of a double click.
pub const MOVE_THRESHOLD: f32 = 4.0;
pub const CAPTION_WIDTH: f32 = 46.0;
pub const CAPTION_HEIGHT: f32 = 32.0;
pub const CAPTION_ICON: f32 = 10.0;
pub const CAPTION_CLOSE_HOVER: u32 = 0xc42b1c;
/// The right padding of `ui::toolbar`: the caption buttons of Windows go into it.
pub const TOOLBAR_RIGHT: f32 = 24.0;

pub fn decorations() -> Option<WindowDecorations> {
    if cfg!(target_os = "linux") {
        Some(WindowDecorations::Client)
    } else {
        None
    }
}

/// The desktop matches the windows to the menu entry by this name (`StartupWMClass` of
/// `linux/app/com.readwyn.Readwyn.desktop`).
pub fn app_id() -> Option<String> {
    cfg!(target_os = "linux").then(|| APP_ID.to_owned())
}

pub const APP_ID: &str = "com.readwyn.Readwyn";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Minimize,
    Maximize,
    Close,
}

impl Control {
    pub fn id(self) -> &'static str {
        match self {
            Control::Minimize => "window-minimize",
            Control::Maximize => "window-maximize",
            Control::Close => "window-close",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Control::Minimize => ryn_text::text!("ui-window-minimize"),
            Control::Maximize => ryn_text::text!("ui-window-maximize"),
            Control::Close => ryn_text::text!("ui-window-close"),
        }
    }

    fn icon(self) -> Icon {
        match self {
            Control::Minimize => Icon::WindowMinimize,
            Control::Maximize => Icon::WindowMaximize,
            Control::Close => Icon::WindowClose,
        }
    }

    fn act(self, window: &mut Window, cx: &mut App) {
        match self {
            Control::Minimize => window.minimize_window(),
            Control::Maximize => zoom(window),
            Control::Close => crate::window::quit::close_window(window, cx),
        }
    }
}

/// On Windows, a zoom in full screen leaves a small window without a frame.
pub fn zoom(window: &Window) {
    if window.is_fullscreen() {
        window.toggle_fullscreen();
    } else {
        window.zoom_window();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Set {
    All,
    CloseOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Chrome {
    pub client: bool,
    pub tiling: Tiling,
    pub minimize: bool,
    pub maximize: bool,
    pub window_menu: bool,
    pub windows: bool,
    pub zoom: f32,
}

struct Simulated {
    windows: bool,
}

impl Global for Simulated {}

pub fn simulate(cx: &mut App) {
    cx.set_global(Simulated { windows: false });
}

pub fn simulate_windows(cx: &mut App) {
    cx.set_global(Simulated { windows: true });
}

impl Chrome {
    pub fn client(tiling: Tiling) -> Chrome {
        Chrome {
            client: true,
            tiling,
            minimize: true,
            maximize: true,
            window_menu: true,
            windows: false,
            zoom: 1.0,
        }
    }

    pub fn windows(maximized: bool) -> Chrome {
        Chrome {
            client: true,
            tiling: if maximized {
                Tiling::tiled()
            } else {
                Tiling::default()
            },
            minimize: true,
            maximize: true,
            window_menu: true,
            windows: true,
            zoom: 1.0,
        }
    }

    pub fn end_width(&self) -> f32 {
        if !self.client {
            0.0
        } else if self.windows {
            3.0 * self.caption_size().0
        } else {
            3.0 * CONTROL_SIZE + 2.0 * CONTROL_GAP + CONTROLS_MARGIN
        }
    }

    pub fn caption_size(&self) -> (f32, f32) {
        let zoom = self.zoom.max(1.0);
        (CAPTION_WIDTH / zoom, CAPTION_HEIGHT / zoom)
    }

    pub fn bar_lead(&self, zoom: f32) -> f32 {
        if self.client {
            4.0
        } else {
            crate::window::bar_lead(zoom)
        }
    }

    pub fn of(window: &Window, cx: &App) -> Chrome {
        if let Some(simulated) = cx.try_global::<Simulated>() {
            let chrome = if simulated.windows {
                Chrome::windows(false)
            } else {
                Chrome::client(Tiling::default())
            };
            return Chrome {
                zoom: window.zoom(),
                ..chrome
            };
        }
        #[cfg(target_os = "linux")]
        if let gpui::Decorations::Client { tiling } = window.window_decorations() {
            let controls = window.window_controls();
            return Chrome {
                client: true,
                tiling,
                minimize: controls.minimize,
                maximize: controls.maximize,
                window_menu: controls.window_menu,
                windows: false,
                zoom: window.zoom(),
            };
        }
        #[cfg(windows)]
        {
            Chrome {
                zoom: window.zoom(),
                ..Chrome::windows(window.is_maximized())
            }
        }
        #[cfg(not(windows))]
        {
            let _ = window;
            Chrome::default()
        }
    }

    pub fn shown(self, set: Set) -> Vec<Control> {
        if !self.client {
            return Vec::new();
        }
        match set {
            Set::All => [
                (Control::Minimize, self.minimize),
                (Control::Maximize, self.maximize),
                (Control::Close, true),
            ]
            .into_iter()
            .filter_map(|(control, on)| on.then_some(control))
            .collect(),
            Set::CloseOnly => vec![Control::Close],
        }
    }
}

pub fn controls(t: &Theme, chrome: Chrome, set: Set) -> Option<Div> {
    let shown = chrome.shown(set);
    if shown.is_empty() {
        return None;
    }
    if chrome.windows {
        let maximized = chrome.tiling.is_tiled();
        return Some(
            div()
                .debug_selector(|| "window-controls".into())
                .flex()
                .flex_none()
                .children(
                    shown.into_iter().map(|control| {
                        caption_button(t, control, maximized, chrome.caption_size())
                    }),
                ),
        );
    }
    Some(
        div()
            .debug_selector(|| "window-controls".into())
            .flex()
            .flex_none()
            .items_center()
            .gap(px(CONTROL_GAP))
            .children(shown.into_iter().map(|control| button(t, control))),
    )
}

pub fn bar_controls(t: &Theme, chrome: Chrome, set: Set) -> Option<Div> {
    bar_controls_at(t, chrome, set, TOOLBAR_RIGHT)
}

pub fn bar_controls_at(t: &Theme, chrome: Chrome, set: Set, right: f32) -> Option<Div> {
    controls(t, chrome, set).map(|d| {
        let mut d = d.ml(px(CONTROLS_MARGIN));
        if chrome.windows {
            d.style().align_self = Some(gpui::AlignItems::FlexStart);
            d = d.mr(px(-right));
        }
        d
    })
}

/// The area lets Windows take the press and show the Snap Layouts. The click listener serves the
/// keyboard and a screen reader.
fn caption_button(
    t: &Theme,
    control: Control,
    maximized: bool,
    (width, height): (f32, f32),
) -> Stateful<Div> {
    let glyph_size = CAPTION_ICON * width / CAPTION_WIDTH;
    let press = t.colors.press;
    let ink = c(t.colors.ink);
    let label = control.label();
    let (glyph, area) = match control {
        Control::Minimize => (Icon::CaptionMinimize, gpui::WindowControlArea::Min),
        Control::Maximize if maximized => (Icon::CaptionRestore, gpui::WindowControlArea::Max),
        Control::Maximize => (Icon::CaptionMaximize, gpui::WindowControlArea::Max),
        Control::Close => (Icon::CaptionClose, gpui::WindowControlArea::Close),
    };
    let group = control.id();
    let close = control == Control::Close;
    div()
        .id(control.id())
        .group(group)
        .a11y(gpui::A11y::labeled(gpui::Role::Button, label))
        .debug_selector(move || control.id().into())
        .window_control_area(area)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .w(px(width))
        .h(px(height))
        .hover(move |s| {
            if close {
                s.bg(gpui::rgb(CAPTION_CLOSE_HOVER))
            } else {
                s.bg(c(press))
            }
        })
        .child(icon(glyph, glyph_size, ink).group_hover(group, move |s| {
            if close {
                s.text_color(gpui::white())
            } else {
                s
            }
        }))
        .tooltip(move |_, cx| cx.new(|_| ui::Tooltip(label.into())).into())
        .on_click(move |_, window, cx| control.act(window, cx))
}

fn button(t: &Theme, control: Control) -> Stateful<Div> {
    let press = t.colors.press;
    let label = control.label();
    claim(
        div()
            .id(control.id())
            .a11y(gpui::A11y::labeled(gpui::Role::Button, label))
            .debug_selector(move || control.id().into())
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .size(px(CONTROL_SIZE))
            .rounded_full()
            .cursor_pointer()
            .bg(c(t.colors.seg))
            .hover(move |s| s.bg(c(press)))
            .child(icon(control.icon(), CONTROL_ICON, c(t.colors.ink)))
            .tooltip(move |_, cx| cx.new(|_| ui::Tooltip(label.into())).into())
            .on_click(move |_, window, cx| control.act(window, cx)),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Nothing,
    Arm,
    Zoom,
    Menu,
}

pub fn press(chrome: Chrome, button: MouseButton, click_count: usize, taken: bool) -> Press {
    if !chrome.client || taken {
        return Press::Nothing;
    }
    match button {
        MouseButton::Left if click_count == 2 => Press::Zoom,
        MouseButton::Left => Press::Arm,
        MouseButton::Right if chrome.window_menu => Press::Menu,
        _ => Press::Nothing,
    }
}

thread_local! {
    static CLAIMED: Cell<bool> = const { Cell::new(false) };
    static ARMED: Cell<Option<gpui::Point<Pixels>>> = const { Cell::new(None) };
}

pub fn drag_area<E: InteractiveElement>(bar: E) -> E {
    drag(bar, true)
}

pub fn drag_area_of_a_fixed_window<E: InteractiveElement>(bar: E) -> E {
    drag(bar, false)
}

fn drag<E: InteractiveElement>(bar: E, zooms: bool) -> E {
    #[cfg(target_os = "linux")]
    {
        use gpui::MouseMoveEvent;
        // The capture phase runs before the items of the bar see the press, and the bubble phase
        // after them.
        bar.capture_any_mouse_down(|_, _, _| CLAIMED.set(false))
            .on_any_mouse_down(move |event: &MouseDownEvent, window, cx| {
                let taken = CLAIMED.get() || window.default_prevented();
                let chrome = Chrome::of(window, cx);
                ARMED.set(None);
                match press(chrome, event.button, event.click_count, taken) {
                    Press::Nothing => {}
                    Press::Arm => ARMED.set(Some(event.position)),
                    Press::Zoom if zooms => zoom(window),
                    Press::Zoom => {}
                    Press::Menu => window.show_window_menu(event.position),
                }
            })
            .on_mouse_move(|event: &MouseMoveEvent, window, _| {
                let Some(start) = ARMED.get() else {
                    return;
                };
                if event.pressed_button != Some(MouseButton::Left) {
                    ARMED.set(None);
                } else if moved_enough(start, event.position) {
                    ARMED.set(None);
                    window.start_window_move();
                }
            })
            .on_mouse_up(MouseButton::Left, |_, _, _| ARMED.set(None))
    }
    #[cfg(windows)]
    {
        let _ = zooms;
        bar.window_control_area(gpui::WindowControlArea::Drag)
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        let _ = zooms;
        bar
    }
}

pub fn moved_enough(start: gpui::Point<Pixels>, now: gpui::Point<Pixels>) -> bool {
    let (dx, dy) = (f32::from(now.x - start.x), f32::from(now.y - start.y));
    dx.hypot(dy) >= MOVE_THRESHOLD
}

pub fn claim<E: InteractiveElement>(item: E) -> E {
    #[cfg(windows)]
    let item = item.window_control_area(gpui::WindowControlArea::Client);
    item.on_any_mouse_down(|_, _, _| CLAIMED.set(true))
}

/// `on_press` gets true if a control of the area took the press.
pub fn on_press_in<E: InteractiveElement>(
    area: E,
    on_press: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> E {
    area.capture_any_mouse_down(|_, _, _| CLAIMED.set(false))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            on_press(&CLAIMED.get(), window, cx)
        })
}

/// The corners come last: where they overlap a band, the corner takes the press.
pub fn resize_regions(size: Size<Pixels>, tiling: Tiling) -> Vec<(ResizeEdge, Bounds<Pixels>)> {
    let (w, h) = (f32::from(size.width), f32::from(size.height));
    let rect = |x: f32, y: f32, width: f32, height: f32| {
        Bounds::new(point(px(x), px(y)), gpui::size(px(width), px(height)))
    };
    let mut regions = Vec::new();
    if !tiling.top {
        regions.push((ResizeEdge::Top, rect(0., 0., w, EDGE)));
    }
    if !tiling.bottom {
        regions.push((ResizeEdge::Bottom, rect(0., h - EDGE, w, EDGE)));
    }
    if !tiling.left {
        regions.push((ResizeEdge::Left, rect(0., 0., EDGE, h)));
    }
    if !tiling.right {
        regions.push((ResizeEdge::Right, rect(w - EDGE, 0., EDGE, h)));
    }
    let corners = [
        (ResizeEdge::TopLeft, tiling.top || tiling.left, 0., 0.),
        (ResizeEdge::TopRight, tiling.top || tiling.right, w, 0.),
        (ResizeEdge::BottomLeft, tiling.bottom || tiling.left, 0., h),
        (ResizeEdge::BottomRight, tiling.bottom || tiling.right, w, h),
    ];
    for (edge, tiled, x, y) in corners {
        if tiled {
            continue;
        }
        let left = if x == 0. { 0. } else { x - CORNER };
        let top = if y == 0. { 0. } else { y - EDGE };
        regions.push((edge, rect(left, top, CORNER, EDGE)));
        let left = if x == 0. { 0. } else { x - EDGE };
        let top = if y == 0. { 0. } else { y - CORNER };
        regions.push((edge, rect(left, top, EDGE, CORNER)));
    }
    regions
}

pub fn resize_edge_at(
    position: gpui::Point<Pixels>,
    size: Size<Pixels>,
    tiling: Tiling,
) -> Option<ResizeEdge> {
    resize_regions(size, tiling)
        .into_iter()
        .rev()
        .find(|(_, bounds)| bounds.contains(&position))
        .map(|(edge, _)| edge)
}

fn cursor(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

/// The last child of the root of the window.
pub fn edges(t: &Theme, chrome: Chrome, resizable: bool) -> Option<AnyElement> {
    if !chrome.client || chrome.windows {
        return None;
    }
    let tiling = chrome.tiling;
    let line = c(t.colors.line);
    let element = canvas(
        move |bounds, window, _| {
            if !resizable {
                return Vec::new();
            }
            resize_regions(bounds.size, tiling)
                .into_iter()
                .map(|(edge, region)| {
                    let region = Bounds::new(region.origin + bounds.origin, region.size);
                    (
                        edge,
                        window.insert_hitbox(region, HitboxBehavior::BlockMouse),
                    )
                })
                .collect::<Vec<_>>()
        },
        move |bounds, hitboxes, window, _| {
            if !tiling.is_tiled() {
                window.paint_quad(gpui::outline(bounds, line, BorderStyle::Solid));
            }
            for (edge, hitbox) in &hitboxes {
                window.set_cursor_style(cursor(*edge), hitbox);
                // A press of the screen reader never resizes the window.
                window.a11y_control_hitbox(hitbox);
            }
            if hitboxes.is_empty() {
                return;
            }
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                    return;
                }
                if let Some((edge, _)) = hitboxes.iter().rev().find(|(_, h)| h.is_hovered(window)) {
                    window.start_window_resize(*edge);
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    Some(element.into_any_element())
}

#[cfg(test)]
#[path = "chrome_tests.rs"]
mod tests;
