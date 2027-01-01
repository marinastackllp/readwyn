use futures::StreamExt;
use gpui::{App, Window, WindowHandle};
use ryn_api::{
    Accessibility, ApiResult, LargerText, PageTheme, ReaderSettings, SystemAccessibility,
};
use ryn_view::open_stores::Touched;
use ryn_view::reader::place::setting_not_saved;
use ryn_view::settings::notices::OpenTry;

use crate::settings::{SettingsWindow, appearance_try};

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

pub fn watch(cx: &mut App) {
    let mut changes = crate::motion::changes();
    cx.spawn(async move |cx| {
        while changes.next().await.is_some() {
            // Not `follow_system`: the switches show the other settings of the system too.
            let applied = cx.update(|cx| crate::theme::apply(crate::theme::appearance(cx), cx));
            if applied.is_err() {
                break;
            }
        }
    })
    .detach();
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
    let not_stored = crate::shared::store_orders(cx)
        .appearance
        .last_store_failed();
    if appearance.accessibility == choices && !not_stored {
        return;
    }
    let before = appearance;
    appearance.accessibility = choices;
    crate::theme::apply(appearance, cx);
    crate::shared::publish(crate::shared::Change::Appearance(appearance), cx);
    if let Some(backend) = crate::shared::backend(cx) {
        let turn = crate::shared::store_orders(cx).appearance.next();
        let appearances = crate::shared::appearance_store(cx);
        let order = turn.clone();
        let store =
            crate::shared::open_stores(cx).begin_change(Touched::default(), move |backend| {
                order
                    .store(|| appearances.set(backend, appearance))
                    .map_err(setting_not_saved)
            });
        let settings = cx
            .active_window()
            .and_then(|window| window.downcast::<SettingsWindow>());
        if let Some(settings) = settings {
            cx.defer(move |cx| {
                let _ = settings.update(cx, |view, _, cx| view.choice_sent(cx));
            });
        }
        let tried = appearance_try(&before, &appearance);
        let library = crate::library_window(cx).filter(|_| settings.is_none());
        if let Some(library) = library {
            // The choice can come from an update of this window.
            cx.defer(move |cx| {
                let _ =
                    library.update(cx, |view, _, cx| view.store_setting(tried, turn, cx, store));
            });
            return;
        }
        let tried = crate::shared::settings_notices(cx).begin(tried);
        crate::background::run_app(
            &backend,
            cx,
            move |backend| store.run(backend),
            move |stored, cx| {
                let Some(stored) = stored.filter(|_| turn.is_newest()) else {
                    return tried.replaced();
                };
                show_stored(settings, &tried, stored, cx);
            },
        );
    }
}

fn show_stored(
    settings: Option<WindowHandle<SettingsWindow>>,
    tried: &OpenTry,
    stored: ApiResult<()>,
    cx: &mut App,
) {
    if let Some(settings) = settings {
        let stored = stored.clone();
        let shown = settings.update(cx, |view, _, cx| view.choice_stored(tried, stored, cx));
        if shown.is_ok() {
            return;
        }
    }
    match stored {
        Ok(()) => tried.saved(),
        Err(error) => {
            tried.replaced();
            if let Some(library) = crate::library_window(cx) {
                let _ = library.update(cx, |view, _, cx| view.error(error.message, cx));
            }
        }
    }
}

pub fn change(cx: &mut App, change: impl FnOnce(&mut Accessibility)) {
    let mut choices = choices(cx);
    change(&mut choices);
    set_choices(choices, cx);
}

#[cfg(all(test, target_os = "linux"))]
#[path = "a11y_system_contrast_tests.rs"]
mod system_contrast_tests;
