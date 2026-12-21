//! An accessibility client: it reads the tree of a running app as a screen reader reads it,
//! presses its elements, and sends keys as a keyboard does. macOS uses the AX API of
//! ApplicationServices (`mac`), and Linux uses AT-SPI on the accessibility bus of D-Bus
//! (`linux`). The program `ryn-ax-probe` (`src/main.rs`) and the journeys of
//! `tools/journeys` use it (`docs/journeys.md`).
//!
//! [`App`] has the same calls on both systems: `connect(pid)`, `snapshot()` (a [`Node`]
//! tree in one vocabulary of roles), `press(id)`, `focus(id)`, `key(spec)`, and
//! `type_text(text)`.

pub mod tree;

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "macos")]
pub mod mac;
#[cfg(target_os = "linux")]
pub mod x11;

#[cfg(target_os = "linux")]
pub use linux::App;
#[cfg(target_os = "macos")]
pub use mac::App;
pub use tree::{Node, Rect};
