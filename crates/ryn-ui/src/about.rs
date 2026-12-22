use std::sync::Arc;

use gpui::{
    App, AppContext, Bounds, Context, FocusHandle, Focusable, FontWeight, Global, Image,
    ImageFormat, KeyBinding, TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions,
    actions, div, img, point, prelude::*, px, size,
};
use ryn_text::text;
use ryn_view::settings::state::version_line;

use crate::theme;
use crate::ui::{self, Kind, Size, TextStyled, c};

actions!(readwyn_about, [CloseAbout]);

pub const ABOUT_CONTEXT: &str = "AboutWindow";

pub const WIDTH: f32 = 380.0;
const HEIGHT: f32 = 408.0;
/// The width of the tile of the app icon (`.appicon`).
const ICON_TILE: f32 = 112.0;
/// The width of the whole picture of the icon. The PNG has the margin and the shadow of a
/// macOS icon: its tile is 206 px of its 256 px.
const ICON: f32 = ICON_TILE * 256.0 / 206.0;
/// The line under the name: "for the Mac", "for Windows", or "for Linux"
/// (`LinuxAbout.dc.html`). `system` is the value of `$system`: "mac", "windows", or "linux".
pub fn tagline(system: &str) -> String {
    text!("about-tagline", system = system)
}

const HOME: &str = "https://readwyn.com";
const ACKNOWLEDGEMENTS: &str = "https://readwyn.com/acknowledgements/";

pub fn bindings() -> Vec<KeyBinding> {
    vec![
        crate::keys::binding("cmd-w", CloseAbout, Some(ABOUT_CONTEXT)),
        crate::keys::binding("escape", CloseAbout, Some(ABOUT_CONTEXT)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
}

struct AboutHandle(WindowHandle<AboutWindow>);

impl Global for AboutHandle {}

pub fn open(cx: &mut App) -> Option<WindowHandle<AboutWindow>> {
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
            title: Some(text!("about-window-title").into()),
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
            cx.new(|cx| AboutWindow::new(window, cx))
        })
        .ok()?;
    cx.set_global(AboutHandle(handle));
    cx.activate(true);
    Some(handle)
}

pub fn window(cx: &App) -> Option<WindowHandle<AboutWindow>> {
    let handle = cx.try_global::<AboutHandle>()?.0;
    cx.windows()
        .iter()
        .any(|w| w.window_id() == handle.window_id())
        .then_some(handle)
}

pub struct AboutWindow {
    focus: FocusHandle,
    version: String,
}

impl Focusable for AboutWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl AboutWindow {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> AboutWindow {
        let focus = cx.focus_handle();
        window.focus(&focus);
        let (short, build) = bundle_version();
        let short = short.unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned());
        AboutWindow {
            focus,
            version: version_line(&short, build.as_deref()),
        }
    }
}

impl Render for AboutWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let base = size(px(WIDTH), px(HEIGHT));
        crate::a11y::apply_zoom_to(window, cx, Some(base), base);
        let t = theme::active(cx);
        let chrome = crate::chrome::Chrome::of(window, cx);
        let accent = theme::appearance(cx).accent;
        // The 256 px icon: GPUI keeps each decoded image for the life of the app.
        let icon = Arc::new(Image::from_bytes(
            ImageFormat::Png,
            crate::app_icon::png_256(accent).to_vec(),
        ));
        div()
            .key_context(ABOUT_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &CloseAbout, window, _| window.remove_window()))
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .bg(c(t.colors.win))
            .text_color(c(t.colors.ink))
            .font_family(t.text.body.family)
            .text_size(px(13.5))
            .line_height(px(20.))
            .text_center()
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
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(10.))
                    .pt(px(4.))
                    .px(px(32.))
                    .pb(px(28.))
                    // The margin of the picture takes no room.
                    .child(img(icon).size(px(ICON)).my(px((ICON_TILE - ICON) / 2.)))
                    .child(
                        div()
                            .mt(px(8.))
                            .text_size(px(24.))
                            .line_height(px(30.))
                            .font_weight(FontWeight(600.))
                            .child(theme::tracked(text!("about-name"), -0.02)),
                    )
                    .child(
                        ui::sm(t)
                            .font_family(t.text.number.family)
                            .debug_selector(|| "about-version".into())
                            .child(self.version.clone()),
                    )
                    .child(div().max_w(px(280.)).child(tagline(ryn_api::system::NAME)))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .mt(px(8.))
                            .child(
                                ui::button("about-home", Kind::Normal)
                                    .size(Size::Small)
                                    .label(text!("about-home"))
                                    .build(t)
                                    .on_click(|_, _, cx| cx.open_url(HOME)),
                            )
                            .child(
                                ui::button("about-acknowledgements", Kind::Normal)
                                    .size(Size::Small)
                                    .label(text!("about-acknowledgements"))
                                    .build(t)
                                    .on_click(|_, _, cx| cx.open_url(ACKNOWLEDGEMENTS)),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(10.))
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(c(t.colors.ink_2))
                            .face(t.text.body.family, 11.5, t.text.body.weight)
                            .child(text!("about-credit")),
                    ),
            )
            .children(crate::chrome::edges(t, chrome, false))
    }
}

/// The version and the build of the app: `CFBundleShortVersionString` and `CFBundleVersion`
/// of the bundle of macOS, `None` outside a bundle. Linux and Windows have no bundle: the
/// tools of their packages give the build as `READWYN_BUILD` (`<year>.<month>`) at the
/// compilation, and a build without it has none.
pub fn bundle_version() -> (Option<String>, Option<String>) {
    #[cfg(target_os = "macos")]
    {
        (
            mac::info("CFBundleShortVersionString"),
            mac::info("CFBundleVersion"),
        )
    }
    #[cfg(not(target_os = "macos"))]
    {
        (None, option_env!("READWYN_BUILD").map(str::to_owned))
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{CStr, CString};

    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};

    pub fn info(key: &str) -> Option<String> {
        let key = CString::new(key).ok()?;
        unsafe {
            let key: *mut Object = msg_send![class!(NSString), stringWithUTF8String: key.as_ptr()];
            let bundle: *mut Object = msg_send![class!(NSBundle), mainBundle];
            let value: *mut Object = msg_send![bundle, objectForInfoDictionaryKey: key];
            if value.is_null() {
                return None;
            }
            let is_string: bool = msg_send![value, isKindOfClass: class!(NSString)];
            if !is_string {
                return None;
            }
            let utf8: *const std::ffi::c_char = msg_send![value, UTF8String];
            (!utf8.is_null()).then(|| CStr::from_ptr(utf8).to_string_lossy().into_owned())
        }
    }
}

#[cfg(test)]
#[path = "about_tests.rs"]
mod tests;
