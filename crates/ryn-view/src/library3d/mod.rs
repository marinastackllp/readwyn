pub mod actions;
pub mod materials;
pub mod screen;
pub mod state;

pub use screen::{
    CardClosed, Library3dScreen, PrepareReply, PrepareRequest, PrepareStart, ReadEnd, restored_pose,
};

/// True if the app offers the 3D library on this system: on macOS and on Linux
/// (`docs/platforms/linux.md`, "The 3D library"). With false, its entry points do not show and do
/// nothing.
pub const AVAILABLE: bool = true;
