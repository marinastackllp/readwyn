//! The checks of this crate (`docs/fuzzing.md`, "Hardening tests"): the entry point of the Quick
//! Look extension takes any file from outside. One binary for the crate. The read runs on
//! every system; only the C entry point is for macOS.

mod preview_bad_files;
mod preview_colours_of_the_tokens;
#[cfg(target_os = "macos")]
mod preview_ffi;
