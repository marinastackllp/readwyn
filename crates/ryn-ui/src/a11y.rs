use gpui::{App, Window};
use ryn_api::{Accessibility, LargerText, PageTheme, ReaderSettings, SystemAccessibility};

pub fn choices(cx: &App) -> Accessibility {
    crate::theme::appearance(cx).accessibility
}

pub fn system() -> SystemAccessibility {
    SystemAccessibility {
        increase_contrast: platform::increase_contrast(),
        reduce_motion: crate::motion::reduce_motion(),
        differentiate_without_colour: platform::differentiate_without_colour(),
    }
}

pub fn larger_text(cx: &App) -> LargerText {
    choices(cx).larger_text
}

pub fn less_motion(cx: &App) -> bool {
    choices(cx).less_motion(system())
}

pub fn stronger_contrast(cx: &App) -> bool {
    choices(cx).stronger_contrast(system())
}

pub fn page_colour(settings: &ReaderSettings, cx: &App) -> PageTheme {
    settings.page_colour(stronger_contrast(cx))
}

pub fn shapes(cx: &App) -> bool {
    choices(cx).shapes(system())
}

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
    pub fn increase_contrast() -> bool {
        crate::motion::high_contrast()
    }

    pub fn differentiate_without_colour() -> bool {
        false
    }
}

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

pub fn set_choices(choices: Accessibility, cx: &mut App) {
    let mut appearance = crate::theme::appearance(cx);
    if appearance.accessibility == choices {
        return;
    }
    appearance.accessibility = choices;
    crate::theme::apply(appearance, cx);
    crate::shared::publish(crate::shared::Change::Appearance(appearance), cx);
    if let Some(backend) = crate::shared::backend(cx) {
        let turn = crate::shared::store_orders(cx).appearance.next();
        let store = crate::shared::appearance_store(cx);
        crate::background::send(&backend, cx, move |backend| {
            turn.store(|| store.set(backend, appearance))
        });
    }
}

pub fn change(cx: &mut App, change: impl FnOnce(&mut Accessibility)) {
    let mut choices = choices(cx);
    change(&mut choices);
    set_choices(choices, cx);
}
