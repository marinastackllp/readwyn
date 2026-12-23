//! The accessibility choices of the app: Larger text, Stronger contrast, Less motion, and
//! Shapes, not only colours. Each choice that the user did not set follows the matching
//! setting of the system.

use gpui::{App, Window};
use ryn_api::{Accessibility, LargerText, PageTheme, ReaderSettings, SystemAccessibility};

/// The choices that the user stored.
pub fn choices(cx: &App) -> Accessibility {
    crate::theme::appearance(cx).accessibility
}

/// The settings of the system now.
pub fn system() -> SystemAccessibility {
    SystemAccessibility {
        increase_contrast: platform::increase_contrast(),
        reduce_motion: crate::motion::reduce_motion(),
        differentiate_without_colour: platform::differentiate_without_colour(),
    }
}

/// The size of Larger text.
pub fn larger_text(cx: &App) -> LargerText {
    choices(cx).larger_text
}

pub fn less_motion(cx: &App) -> bool {
    choices(cx).less_motion(system())
}

pub fn stronger_contrast(cx: &App) -> bool {
    choices(cx).stronger_contrast(system())
}

/// The page colour of the reader with `settings`.
pub fn page_colour(settings: &ReaderSettings, cx: &App) -> PageTheme {
    settings.page_colour(stronger_contrast(cx))
}

pub fn shapes(cx: &App) -> bool {
    choices(cx).shapes(system())
}

/// The zoom of each window: the zoom of the size of Larger text (`LargerText::zoom`). The
/// content of a window is laid out in a viewport smaller by the zoom and drawn larger by the
/// zoom (`Window::set_zoom`). The content of a
/// 1280 × 800 window is laid out at 1024 × 640 at 125 % and at 640 × 400 at 200 %
/// (`design/quire/LibraryLarger.dc.html`, `LibraryLarger200.dc.html`).
pub fn zoom(cx: &App) -> f32 {
    larger_text(cx).zoom()
}

#[cfg(target_os = "macos")]
mod platform {
    use objc::runtime::{BOOL, NO, Object};
    use objc::{class, msg_send, sel, sel_impl};

    fn workspace_flag(read: impl FnOnce(*mut Object) -> BOOL) -> bool {
        // SAFETY: `sharedWorkspace` returns the shared NSWorkspace or nil, and the getters
        // of its accessibility display options take no argument.
        unsafe {
            let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
            if workspace.is_null() {
                return false;
            }
            read(workspace) != NO
        }
    }

    pub fn increase_contrast() -> bool {
        // SAFETY: see `workspace_flag`.
        workspace_flag(|w| unsafe { msg_send![w, accessibilityDisplayShouldIncreaseContrast] })
    }

    pub fn differentiate_without_colour() -> bool {
        // SAFETY: see `workspace_flag`.
        workspace_flag(|w| unsafe {
            msg_send![w, accessibilityDisplayShouldDifferentiateWithoutColor]
        })
    }
}

#[cfg(not(target_os = "macos"))]
mod platform {
    /// The contrast of the settings portal (`org.freedesktop.appearance` `contrast`):
    /// GNOME sets it with High Contrast.
    pub fn increase_contrast() -> bool {
        crate::motion::high_contrast()
    }

    /// Linux desktops have no such setting.
    pub fn differentiate_without_colour() -> bool {
        false
    }
}

/// Gives `window` the zoom of Larger text. A window of `base` size grows by the zoom, and
/// its least size `min` too, so that its layout keeps the room of its design, inside the
/// display (95 % of its width and 90 % of its height). Each window calls it when it draws;
/// it changes nothing while the zoom stays.
pub fn apply_zoom_to(
    window: &mut Window,
    cx: &mut App,
    base: Option<gpui::Size<gpui::Pixels>>,
    min: gpui::Size<gpui::Pixels>,
) {
    let zoom = zoom(cx);
    let before = window.zoom();
    if (before - zoom).abs() < f32::EPSILON {
        return;
    }
    window.set_zoom(zoom, cx);
    // The least size stays inside the display.
    let most = window
        .display(cx)
        .map(|d| d.bounds().size)
        .unwrap_or(gpui::size(gpui::px(f32::MAX), gpui::px(f32::MAX)));
    let scaled = |s: gpui::Size<gpui::Pixels>| {
        gpui::size(
            (s.width * zoom).min(most.width * 0.95),
            (s.height * zoom).min(most.height * 0.9),
        )
    };
    window.set_min_size(scaled(min));
    if let Some(base) = base {
        window.resize(scaled(base));
    }
}

/// Makes `choices` the accessibility choices of the app: every window shows them at once,
/// and the backend stores them with the appearance.
pub fn set_choices(choices: Accessibility, cx: &mut App) {
    let mut appearance = crate::theme::appearance(cx);
    if appearance.accessibility == choices {
        return;
    }
    appearance.accessibility = choices;
    crate::theme::apply(appearance, cx);
    crate::shared::publish(crate::shared::Change::Appearance(appearance), cx);
    if let Some(backend) = crate::shared::backend(cx) {
        crate::background::send(&backend, cx, move |backend| {
            ryn_view::settings::actions::set_appearance(backend, appearance)
        });
    }
}

/// Changes one choice with `change`.
pub fn change(cx: &mut App, change: impl FnOnce(&mut Accessibility)) {
    let mut choices = choices(cx);
    change(&mut choices);
    set_choices(choices, cx);
}
