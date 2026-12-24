mod dispatcher;
// Readwyn: a drag of files whose list comes late.
#[cfg(any(feature = "wayland", feature = "x11"))]
mod file_drag;
// Readwyn: the accessibility adapter.
pub(crate) mod a11y;
mod headless;
mod keyboard;
mod platform;
#[cfg(any(feature = "wayland", feature = "x11"))]
mod text_system;
#[cfg(feature = "wayland")]
mod wayland;
#[cfg(feature = "x11")]
mod x11;

#[cfg(any(feature = "wayland", feature = "x11"))]
mod xdg_desktop_portal;

pub(crate) use dispatcher::*;
pub(crate) use headless::*;
pub(crate) use keyboard::*;
pub(crate) use platform::*;
#[cfg(any(feature = "wayland", feature = "x11"))]
pub(crate) use text_system::*;
#[cfg(feature = "wayland")]
pub(crate) use wayland::*;
#[cfg(feature = "x11")]
pub(crate) use x11::*;

#[cfg(all(feature = "screen-capture", any(feature = "wayland", feature = "x11")))]
pub(crate) type PlatformScreenCaptureFrame = scap::frame::Frame;
#[cfg(not(all(feature = "screen-capture", any(feature = "wayland", feature = "x11"))))]
pub(crate) type PlatformScreenCaptureFrame = ();

/// Readwyn: the image of a clipboard item, if it holds one.
#[cfg(any(feature = "wayland", feature = "x11"))]
pub(crate) fn clipboard_image(item: &crate::ClipboardItem) -> Option<crate::Image> {
    item.entries().iter().find_map(|entry| match entry {
        crate::ClipboardEntry::Image(image) => Some(image.clone()),
        _ => None,
    })
}
