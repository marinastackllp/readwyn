pub(crate) mod accessibility;
pub(crate) mod actions;
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
pub(crate) mod default_app;
mod details;
pub(crate) mod held;
pub(crate) mod highlights;
pub(crate) mod loading;
mod more_items;
pub(crate) mod remove_device;
mod review;
pub(crate) mod review_image;
pub(crate) mod screen;
mod send_again;
pub(crate) mod share;
pub(crate) mod submenus;
mod typed_notes;
