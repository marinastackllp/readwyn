//! An accessibility client: it reads the tree of a running app as a screen reader reads it, presses
//! its elements, and sends keys as a keyboard does.

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod keys;
pub mod process;
pub mod tree;

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod mac;
#[cfg(any(target_os = "macos", test))]
mod mac_tree;
#[cfg(target_os = "linux")]
pub mod x11;

#[cfg(target_os = "linux")]
pub use linux::App;
#[cfg(target_os = "macos")]
pub use mac::App;
pub use tree::{Node, Rect};
