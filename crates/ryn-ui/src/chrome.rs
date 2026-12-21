//! The window chrome of Linux (`docs/platforms/linux.md`, "Windows") and Windows (`docs/platforms/windows.md`,
//! "Windows"). On macOS the windows hide the title bar, and macOS draws the window
//! controls. On Linux the system draws no
//! title bar when it leaves the decorations to the app (`Decorations::Client`, GNOME on
//! Wayland). The app then draws the controls (minimize, maximize, close) at the right
//! end of the top bar of each window, moves the window from the empty parts of its top
//! bars, and resizes it from its edges.
//!
//! On Windows the windows hide the title bar too. The app draws the caption buttons of
//! Windows 11 (46 × 32 px, `.wcap`) in the top-right corner of each window and tags them and
//! the top bars with a `WindowControlArea`: Windows then gives the move, the double click,
//! Aero Snap, the Snap Layouts over Maximize, and the resize of the edges. The caption
//! buttons are the areas `Min`, `Max`, and `Close`. An empty part of a top bar is `Drag`:
//! Windows moves the window, maximizes it with a double click, and opens the window menu
//! with a right click. An item of a top bar that takes its presses is a `Client` area
//! ([`claim`]). A press on an empty part of a
//! top bar goes on to Windows after the app saw it, and the Maximize button of a maximized
//! window restores it (`zoom_window` toggles). Windows (DWM) draws the border, the shadow,
//! and the round corners, and resizes the window at its edges: the app draws no resize
//! bands and no border. The caption buttons stand at the right end of the top bar of each
//! screen, with no gap to the right edge and the top edge. Settings, About Readwyn, and
//! Keyboard shortcuts have close only. The 3D library has its caption buttons in a panel of
//! its own at the top right, as on Linux.
//!
//! On macOS, and on Linux with server decorations (an X11 window manager that draws
//! its own frames), every function of this module draws nothing and does nothing. The
//! layout tests draw the controls on any system with [`simulate`].
//!
//! The top bar of a window of Linux is the toolbar of each screen of the library window
//! (`.tb`), the top bar of the reader and of the comic reader (`.rtb`), the strip of the
//! welcome screen, and the title row of Settings. The sidebar keeps its empty 52 px strip
//! at the top, and a drag there moves the window too. About Readwyn and Keyboard shortcuts
//! have close only. Sheets and the year in review have no controls. Closing the library
//! window quits the app, as on macOS: the app quits when its last library window closes. In
//! the 3D library, the free part of the top bar (the name of the room and its count of
//! books) moves the window as an empty part of a top bar does, and "‹ Library", the search,
//! and "?" keep their presses. A tiled edge does not resize, and Settings, About, and
//! Keyboard shortcuts do not resize.
//! The window has no transparent margin (client inset), because the layout of the screens
//! takes its sizes from the size of the window.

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

/// The diameter of a control (`.wctl button`).
pub const CONTROL_SIZE: f32 = 24.0;
/// The space between two controls (`.wctl`, `gap`).
pub const CONTROL_GAP: f32 = 8.0;
pub const CONTROL_ICON: f32 = 12.0;
/// The space between the last item of a top bar and the controls (`.wctl`,
/// `margin-left`). The gap of the bar comes on top of it.
pub const CONTROLS_MARGIN: f32 = 8.0;
pub const EDGE: f32 = 5.0;
pub const CORNER: f32 = 16.0;
/// How far the pointer moves, with the button down, before the window moves. A press
/// can come with a small move (a tablet, a touchpad); a move of the window at once
/// would take the second press of a double click.
pub const MOVE_THRESHOLD: f32 = 4.0;
/// A caption button of Windows 11 (`.wcap button`).
pub const CAPTION_WIDTH: f32 = 46.0;
pub const CAPTION_HEIGHT: f32 = 32.0;
pub const CAPTION_ICON: f32 = 10.0;
/// The red of Close under the pointer.
pub const CAPTION_CLOSE_HOVER: u32 = 0xc42b1c;
/// The right padding of a toolbar (`.tb`, `ui::toolbar`): the caption buttons of Windows
/// go into it, to the edge of the window.
pub const TOOLBAR_RIGHT: f32 = 24.0;

/// The decorations that the app asks for: on Linux, client-side decorations. A system
/// that draws its own decorations (an X11 window manager without a compositor, a
/// Wayland compositor that prefers server decorations) can still draw them, and
/// [`Chrome::of`] then says so. Other systems keep the default.
pub fn decorations() -> Option<WindowDecorations> {
    if cfg!(target_os = "linux") {
        Some(WindowDecorations::Client)
    } else {
        None
    }
}

/// The application id of the windows on Linux: the name of the menu entry
/// (`linux/app/com.readwyn.Readwyn.desktop`, `StartupWMClass`), so the desktop matches
/// the windows to the entry and shows its icon. Other systems keep the default.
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
            Control::Maximize => window.zoom_window(),
            // The library window asks first while an import runs in the app.
            Control::Close => crate::window::quit::close_window(window, cx),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Set {
    All,
    CloseOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Chrome {
    /// The app draws the decorations: the controls, the move strip, and the edges.
    pub client: bool,
    /// The edges of the window that touch the edges of the screen or of another
    /// window. A maximized window is tiled on every side.
    pub tiling: Tiling,
    pub minimize: bool,
    pub maximize: bool,
    pub window_menu: bool,
    /// The controls are the caption buttons of Windows 11.
    pub windows: bool,
    /// The zoom of Larger text in the window (`Window::zoom`): the caption buttons of
    /// Windows keep their size on the screen under it ([`Chrome::caption_size`]). A zoom
    /// under 1 counts as 1.
    pub zoom: f32,
}

/// The chrome that the layout tests draw on any system: Linux with client decorations, or
/// Windows.
struct Simulated {
    windows: bool,
}

impl Global for Simulated {}

/// Draws the chrome of Linux with client decorations in the windows of `cx`, on any
/// system. Only the layout tests call it.
pub fn simulate(cx: &mut App) {
    cx.set_global(Simulated { windows: false });
}

/// Draws the chrome of Windows (the caption buttons) in the windows of `cx`, on any
/// system. Only the layout tests call it.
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

    /// The chrome of a window of Windows. A maximized window is tiled on every side: it
    /// has no border.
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

    /// The width that the window controls take at the end of a top bar: none without
    /// client decorations (macOS has its controls at the start of the bar), the three
    /// caption buttons of Windows, the three round controls of Linux with their gaps and
    /// their margin. A toolbar holds the controls beside its items: the search fields of the
    /// library and of the notebook shrink when the room is short
    /// (`with_the_caption_buttons_of_windows_no_control_is_outside_the_window_at_each_size`).
    pub fn end_width(&self) -> f32 {
        if !self.client {
            0.0
        } else if self.windows {
            3.0 * self.caption_size().0
        } else {
            3.0 * CONTROL_SIZE + 2.0 * CONTROL_GAP + CONTROLS_MARGIN
        }
    }

    /// The size of a caption button of Windows in the units of the layout: 46 × 32 px on
    /// the screen at every size of Larger text, as Windows draws the caption buttons of
    /// its own windows. At 200 % the three buttons take 69 px of the layout.
    pub fn caption_size(&self) -> (f32, f32) {
        let zoom = self.zoom.max(1.0);
        (CAPTION_WIDTH / zoom, CAPTION_HEIGHT / zoom)
    }

    /// The room at the start of the top bar of the reader and of the comic reader: 4 px
    /// when the app draws the window controls at the end of the bar, else the room of the
    /// system (`crate::window::bar_lead`).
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

/// The window controls (`.wctl`), or the caption buttons of Windows (`.wcap`).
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

/// The controls at the end of a toolbar (`ui::toolbar`).
pub fn bar_controls(t: &Theme, chrome: Chrome, set: Set) -> Option<Div> {
    bar_controls_at(t, chrome, set, TOOLBAR_RIGHT)
}

/// The controls at the end of a top bar whose right padding is `right`. On Windows, the
/// caption buttons sit at the top of the bar and reach the edge of the window.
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

/// A caption button of Windows 11 (`.wcap button`): 46 × 32 px on the screen (`width`,
/// `height` in the units of the layout, [`Chrome::caption_size`]), a 10 px glyph in `ink`,
/// `press` under the pointer, and red with a white glyph for Close. Its area of the window
/// tells Windows what the button is, so Windows shows the Snap Layouts over Maximize and
/// takes the press; the click listener serves the keyboard and a screen reader.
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
    /// The window moves if the pointer moves before the button comes up.
    Arm,
    Zoom,
    Menu,
}

/// What a press of `button` with `click_count` does in a top bar. `taken` is true if
/// the press is on an item of the bar (a button, a field): the item has it. A press on
/// an empty part moves the window, a double click maximizes or restores it, and a
/// right click opens the window menu.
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
    /// An item of a top bar has the current press ([`claim`]).
    static CLAIMED: Cell<bool> = const { Cell::new(false) };
    /// A press on an empty part of a top bar waits for the pointer to move: where it
    /// was.
    static ARMED: Cell<Option<gpui::Point<Pixels>>> = const { Cell::new(None) };
}

/// Makes `bar` a top bar that moves the window: a press on an empty part of it and a
/// move of the pointer move the window ([`press`]). A press that an item of the bar
/// takes ([`claim`], or a text field that takes the focus) stays with the item.
pub fn drag_area<E: InteractiveElement>(bar: E) -> E {
    #[cfg(target_os = "linux")]
    {
        use gpui::MouseMoveEvent;
        // The capture phase runs before the items of the bar see the press, and the
        // bubble phase after them.
        bar.capture_any_mouse_down(|_, _, _| CLAIMED.set(false))
            .on_any_mouse_down(|event: &MouseDownEvent, window, cx| {
                let taken = CLAIMED.get() || window.default_prevented();
                let chrome = Chrome::of(window, cx);
                ARMED.set(None);
                match press(chrome, event.button, event.click_count, taken) {
                    Press::Nothing => {}
                    Press::Arm => ARMED.set(Some(event.position)),
                    Press::Zoom => window.zoom_window(),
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
    // Windows moves the window from a drag area, and gives the double click, the menu of
    // the window, and Aero Snap.
    #[cfg(windows)]
    {
        bar.window_control_area(gpui::WindowControlArea::Drag)
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    bar
}

pub fn moved_enough(start: gpui::Point<Pixels>, now: gpui::Point<Pixels>) -> bool {
    let (dx, dy) = (f32::from(now.x - start.x), f32::from(now.y - start.y));
    dx.hypot(dy) >= MOVE_THRESHOLD
}

/// Marks `item` of a top bar as an item that takes its presses: a press on it does not
/// move the window, and a double click on it does not maximize the window.
pub fn claim<E: InteractiveElement>(item: E) -> E {
    #[cfg(target_os = "linux")]
    {
        item.on_any_mouse_down(|_, _, _| CLAIMED.set(true))
    }
    // On Windows, the item is an area of the app inside the drag area of the bar.
    #[cfg(windows)]
    {
        item.window_control_area(gpui::WindowControlArea::Client)
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    item
}

/// The bands along the edges of a window of `size` that resize it, and the edge that
/// each one resizes. A tiled edge does not resize. The corners come last: where they
/// overlap a band, the corner takes the press.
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

/// The edges of a window with client decorations, over its content: a 1 px `line`
/// border while the window is not tiled, and, if the window is `resizable`, the bands
/// of [`resize_regions`], which show the resize pointer and resize the window. The
/// element is the last child of the root of the window. None if the system draws the
/// decorations. On Windows, the system draws the border and resizes the window from
/// its edges: none either.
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
