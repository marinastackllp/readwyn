//! The window "Keyboard shortcuts" (`LinuxKeyboardShortcuts.dc.html`,
//! `WindowsKeyboardShortcuts.dc.html`). Linux and Windows have no menu bar of the app, so
//! no menu shows the keys there. The window lists each command of the menus
//! (`crate::menus`) that has a key, with its key in the words of the system
//! (`keys::label`). The list comes from the menus and the bindings of the keymap, so it
//! changes with them. F1, Ctrl+?, Help › Keyboard Shortcuts, and the button "Keyboard
//! shortcuts" of Settings › Appearance open it. On macOS the menu bar lists the keys, and
//! nothing opens the window. Help › Keyboard Shortcuts is the menu item of F1, so the
//! window lists its own key. While a screen reader reads the library window, the reader, or
//! the comic reader, F1 and Ctrl+? say the keys of what shows instead (`docs/ui/accessibility.md`,
//! "The keyboard").
//!
//! The window is 480 × 560 and does not resize. Its head stays, and the list scrolls under
//! it. The button "Readwyn help" at the right of the title opens the user manual in the
//! browser, because a reader who presses F1 looks for help. With Larger text the window
//! grows by the zoom inside the display, and the list scrolls. Escape and Ctrl+W close the
//! window. Tab moves through the rows, and a row with the focus scrolls into view. For a
//! screen reader, the list is a list with the name "Keyboard shortcuts", each menu is a
//! heading, and each row is a list item with its command, its key, and its place in its
//! group ("1 of 2").

use gpui::{
    A11y, Action, App, AppContext, Bounds, Context, FocusHandle, Focusable, Global, KeyBinding,
    KeyDownEvent, Menu, MenuItem, Role, ScrollHandle, TitlebarOptions, Window, WindowBounds,
    WindowHandle, WindowOptions, actions, div, point, prelude::*, px, size,
};
use ryn_text::text;

use crate::theme;
use crate::ui::{self, c};

actions!(readwyn_shortcuts, [OpenShortcuts, CloseShortcuts]);

pub const SHORTCUTS_CONTEXT: &str = "ShortcutsWindow";

pub const WIDTH: f32 = 480.0;
const HEIGHT: f32 = 560.0;
/// The white strip under the list.
const LIST_GAP: f32 = 17.0;
/// The step of ↑ and ↓ in the list: one row.
const ROW_STEP: f32 = 35.0;

/// The keys that open the window where no menu bar lists the keys: F1, the help key of
/// Linux and Windows, and Ctrl+?.
const OPEN_KEYS: [&str; 2] = ["f1", "ctrl-?"];

pub fn bindings() -> Vec<KeyBinding> {
    let mut keys = vec![
        crate::keys::binding("cmd-w", CloseShortcuts, Some(SHORTCUTS_CONTEXT)),
        crate::keys::binding("escape", CloseShortcuts, Some(SHORTCUTS_CONTEXT)),
    ];
    if !ryn_api::system::MAC {
        for key in OPEN_KEYS {
            keys.push(crate::keys::binding(key, OpenShortcuts, None));
        }
    }
    keys.into_iter().flatten().collect()
}

/// A command of a menu with its key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    /// The name of the command, after the name of its submenu: "Larger Text › Larger".
    pub command: String,
    /// The key in the form that `keys::label` reads (`keys::label_form`): "⌃⌥=".
    pub key: String,
}

impl Shortcut {
    /// The key in the words of the system: "Ctrl+Alt+=".
    pub fn label(&self) -> String {
        crate::keys::label(&self.key)
    }

    /// What a screen reader hears for the row: "Larger Text › Larger, Ctrl+Alt+=".
    pub fn spoken(&self) -> String {
        text!(
            "shortcuts-spoken",
            command = self.command.as_str(),
            key = self.label()
        )
    }
}

/// A menu and the commands of it that have a key, in the order of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub menu: String,
    pub shortcuts: Vec<Shortcut>,
}

/// The groups of the window: each menu with each command that has a key. A command without
/// a key, and a menu without such a command, are not in the list.
pub fn groups(menus: &[Menu], bindings: &[KeyBinding]) -> Vec<Group> {
    menus
        .iter()
        .filter_map(|menu| {
            let mut shortcuts = Vec::new();
            collect(&menu.items, None, bindings, &mut shortcuts);
            (!shortcuts.is_empty()).then(|| Group {
                menu: menu.name.to_string(),
                shortcuts,
            })
        })
        .collect()
}

fn collect(
    items: &[MenuItem],
    submenu: Option<&str>,
    bindings: &[KeyBinding],
    out: &mut Vec<Shortcut>,
) {
    for item in items {
        match item {
            MenuItem::Action { name, action, .. } => {
                let Some(key) = key_of(action.as_ref(), bindings) else {
                    continue;
                };
                let name = name.as_str();
                let command = match submenu {
                    Some(submenu) => {
                        text!("shortcuts-in-submenu", submenu = submenu, command = name)
                    }
                    None => name.to_owned(),
                };
                out.push(Shortcut { command, key });
            }
            MenuItem::Submenu(menu) => {
                collect(&menu.items, Some(menu.name.as_str()), bindings, out)
            }
            MenuItem::Separator | MenuItem::SystemMenu(_) => {}
        }
    }
}

/// The key of `action`, as the menu bar of macOS shows it: its first binding without a
/// context, else its first binding. A binding of more than one keystroke is not shown.
fn key_of(action: &dyn Action, bindings: &[KeyBinding]) -> Option<String> {
    let of_action = |b: &&KeyBinding| b.action().partial_eq(action);
    let binding = bindings
        .iter()
        .filter(of_action)
        .find(|b| b.predicate().is_none())
        .or_else(|| bindings.iter().find(of_action))?;
    match binding.keystrokes() {
        [stroke] => Some(crate::keys::label_form(stroke.modifiers(), stroke.key())),
        _ => None,
    }
}

/// The line under the heading, with the keys that open the window.
pub fn lead() -> String {
    let [help, open] = OPEN_KEYS.map(|key| {
        gpui::Keystroke::parse(key)
            .map(|stroke| {
                crate::keys::label(&crate::keys::label_form(&stroke.modifiers, &stroke.key))
            })
            .unwrap_or_default()
    });
    text!("shortcuts-lead", help = help, open = open)
}

struct ShortcutsHandle(WindowHandle<ShortcutsWindow>);

impl Global for ShortcutsHandle {}

/// Opens the window, or brings it to the front.
pub fn open(cx: &mut App) -> Option<WindowHandle<ShortcutsWindow>> {
    if let Some(handle) = window(cx)
        && handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        return Some(handle);
    }
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            size(px(WIDTH), px(HEIGHT)),
            cx,
        ))),
        titlebar: Some(TitlebarOptions {
            title: Some(text!("shortcuts-window-title").into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(20.), px(13.))),
        }),
        is_resizable: false,
        is_minimizable: false,
        window_decorations: crate::chrome::decorations(),
        app_id: crate::chrome::app_id(),
        ..Default::default()
    };
    let handle = cx
        .open_window(options, |window, cx| {
            cx.new(|cx| ShortcutsWindow::new(window, cx))
        })
        .ok()?;
    cx.set_global(ShortcutsHandle(handle));
    cx.activate(true);
    Some(handle)
}

pub fn window(cx: &App) -> Option<WindowHandle<ShortcutsWindow>> {
    let handle = cx.try_global::<ShortcutsHandle>()?.0;
    cx.windows()
        .iter()
        .any(|w| w.window_id() == handle.window_id())
        .then_some(handle)
}

pub struct ShortcutsWindow {
    focus: FocusHandle,
    scroll: ScrollHandle,
    groups: Vec<Group>,
}

impl Focusable for ShortcutsWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl ShortcutsWindow {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> ShortcutsWindow {
        let focus = cx.focus_handle();
        window.focus(&focus);
        let bindings: Vec<KeyBinding> = cx.key_bindings().borrow().bindings().cloned().collect();
        let groups = groups(&crate::menus::shown(cx), &bindings);
        ShortcutsWindow {
            focus,
            scroll: ScrollHandle::new(),
            groups,
        }
    }

    /// ↑, ↓, Page Up, Page Down, Home, and End scroll the list.
    fn scroll_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let m = &event.keystroke.modifiers;
        if m.control || m.alt || m.shift || m.platform || m.function {
            return;
        }
        let y = f32::from(self.scroll.offset().y);
        let most = f32::from(self.scroll.max_offset().height);
        let page = (f32::from(self.scroll.bounds().size.height) - ROW_STEP).max(ROW_STEP);
        let next = match event.keystroke.key.as_str() {
            "up" => y + ROW_STEP,
            "down" => y - ROW_STEP,
            "pageup" => y + page,
            "pagedown" => y - page,
            "home" => 0.,
            "end" => -most,
            _ => return,
        };
        self.scroll
            .set_offset(point(px(0.), px(next.clamp(-most.max(0.), 0.))));
        cx.notify();
    }
}

impl Render for ShortcutsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let base = size(px(WIDTH), px(HEIGHT));
        crate::a11y::apply_zoom_to(window, cx, Some(base), base);
        let t = theme::active(cx);
        let chrome = crate::chrome::Chrome::of(window, cx);
        // Each heading and each row is a child of the list, so that a row with the focus
        // scrolls into view (`ScrollHandle::scroll_to_item`).
        // The list ends `LIST_GAP` above the bottom of the window, as `.sc-body` of
        // `LinuxKeyboardShortcuts.dc.html` (443 px in the window of 560 px).
        let mut list = div()
            .id("shortcuts-list")
            .debug_selector(|| "shortcuts-list".into())
            .flex_1()
            .min_h_0()
            .mb(px(LIST_GAP))
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px(px(24.))
            .pb(px(24.))
            .border_t_1()
            .border_color(c(t.colors.line))
            .a11y(A11y::labeled(Role::List, text!("shortcuts-title")).plain());
        let mut child = 0;
        for (g, group) in self.groups.iter().enumerate() {
            list = list.child(
                ui::h3(t, &group.menu).pt(px(20.)).pb(px(6.)).a11y(
                    A11y::labeled(Role::Heading, group.menu.clone())
                        .level(2)
                        .plain(),
                ),
            );
            child += 1;
            let count = group.shortcuts.len();
            for (i, shortcut) in group.shortcuts.iter().enumerate() {
                let index = child;
                list = list.child(
                    div()
                        .id(("shortcut", g * 1000 + i))
                        .debug_selector(move || format!("shortcut {g} {i}"))
                        .tab_control()
                        .a11y(
                            A11y::labeled(Role::ListItem, shortcut.spoken()).position(i + 1, count),
                        )
                        .on_focus_within(cx.listener(move |this, focused: &bool, _, cx| {
                            if *focused {
                                this.scroll.scroll_to_item(index);
                                cx.notify();
                            }
                        }))
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .py(px(7.))
                        .border_t_1()
                        .border_color(c(t.colors.line))
                        .when(i + 1 == count, |row| row.border_b_1())
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .a11y_hidden()
                                .child(shortcut.command.clone()),
                        )
                        .child(ui::kbd(t, &shortcut.key).whitespace_nowrap().a11y_hidden()),
                );
                child += 1;
            }
        }
        div()
            .key_context(SHORTCUTS_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &CloseShortcuts, window, _| window.remove_window()))
            .on_key_down(
                cx.listener(|this, event: &KeyDownEvent, _, cx| this.scroll_key(event, cx)),
            )
            .size_full()
            .flex()
            .flex_col()
            .bg(c(t.colors.win))
            .text_color(c(t.colors.ink))
            .font_family(t.text.body.family)
            .text_size(px(13.5))
            .line_height(px(20.))
            .child(
                crate::chrome::drag_area(div())
                    .w_full()
                    .h(px(40.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_end()
                    .px(px(8.))
                    .children(crate::chrome::bar_controls_at(
                        t,
                        chrome,
                        crate::chrome::Set::CloseOnly,
                        8.,
                    )),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .px(px(24.))
                    .pb(px(16.))
                    .child(
                        // The title, and at its right the manual: F1 opens this window,
                        // and a reader who presses F1 looks for help.
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                ui::h2(t, text!("shortcuts-title")).a11y(
                                    A11y::labeled(Role::Heading, text!("shortcuts-title"))
                                        .level(1)
                                        .plain(),
                                ),
                            )
                            .child(div().flex_1())
                            .child(
                                ui::button("readwyn-help", ui::Kind::Normal)
                                    .size(ui::Size::Small)
                                    .label(text!("shortcuts-help").to_owned())
                                    .build(t)
                                    .debug_selector(|| "readwyn-help".into())
                                    .on_click(|_, _, cx| crate::help::open(cx)),
                            ),
                    )
                    .child(ui::sm(t).child(lead())),
            )
            .child(list)
            .children(crate::chrome::edges(t, chrome, false))
    }
}

#[cfg(test)]
#[path = "shortcuts_tests.rs"]
mod tests;
