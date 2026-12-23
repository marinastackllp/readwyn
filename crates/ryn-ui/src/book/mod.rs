//! The GPUI code of the book screen and its highlights. The state and the actions are in
//! `ryn_view::book`.

pub(crate) mod accessibility;
pub(crate) mod actions;
// Each system names the default app of a book file through `default_app::name`. The XDG
// part of the module serves only Linux and the tests.
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
pub(crate) mod default_app;
mod details;
pub(crate) mod held;
pub(crate) mod highlights;
mod loading;
mod more_items;
pub(crate) mod remove_device;
mod review;
pub(crate) mod review_image;
pub(crate) mod screen;
mod send_again;
pub(crate) mod share;
pub(crate) mod submenus;
mod typed_notes;
