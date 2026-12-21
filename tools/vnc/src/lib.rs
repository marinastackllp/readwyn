//! A VNC client (RFB 3.8, RFC 6143) for the tart VMs of Readwyn: screen captures,
//! pointer and key events, one held connection, and the capture drivers of
//! `tools/readwyn-vm` and `tools/readwyn-linux` (docs/platforms/vm-macos.md, "The VNC client").
//! The client runs on the Mac only: it drives the tart VMs.
#![cfg(unix)]

pub mod actions;
pub mod auth;
pub mod capture;
pub mod framebuffer;
pub mod guest;
pub mod hold;
pub mod keys;
pub mod monkey;
pub mod read_capture;
pub mod rfb;
