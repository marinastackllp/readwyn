#![cfg_attr(not(test), warn(clippy::unwrap_used))]
//! The developer knobs: the environment variables that only a debug build or a check build reads,
//! and the gate that keeps a shipping build from reading them.

use std::ffi::OsString;

pub const ON: bool = cfg!(any(debug_assertions, feature = "on"));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Knob(&'static str);

impl Knob {
    pub const fn name(self) -> &'static str {
        self.0
    }

    pub fn var_os(self) -> Option<OsString> {
        read(ON, self, |name| std::env::var_os(name))
    }

    pub fn var(self) -> Option<String> {
        self.var_os().and_then(|value| value.into_string().ok())
    }
}

fn read(on: bool, knob: Knob, env: impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    if on { env(knob.0) } else { None }
}

/// The time of a page turn in milliseconds, for a capture of the animation.
pub const PAGE_TURN_MS: Knob = Knob("RYN_PAGE_TURN_MS");

/// A folder of `locales/` that wins over the choice and the system.
pub const LANGUAGE: Knob = Knob("RYN_LANGUAGE");

/// Another address of the update document. Only this one and [`BOOK_LIST`] may be plain `http`, and
/// only its document may name a download page on another host.
pub const UPDATE_URL: Knob = Knob("READWYN_UPDATE_URL");

/// Another address of the book list of Readwyn Classics. The books and the covers then come from
/// `/books/<sha256>` of the same origin.
pub const BOOK_LIST: Knob = Knob("READWYN_BOOK_LIST");

/// The idle time of the command host in seconds.
pub const HOST_IDLE: Knob = Knob("READWYN_HOST_IDLE");

/// If set, each job of the command host waits before its first step until the command host stops.
pub const HOST_HOLD_JOBS: Knob = Knob("READWYN_HOST_HOLD_JOBS");

/// The folder of the pronunciation data of listening without a pack.
pub const TTS_PRONUNCIATION: Knob = Knob("RYN_TTS_PRONUNCIATION");

/// The ONNX Runtime library on Linux and Windows, for a build that runs outside a package.
pub const ONNXRUNTIME: Knob = Knob("READWYN_ONNXRUNTIME");

/// The program espeak-ng to use before the one of the package and the one in `PATH`.
pub const ESPEAK: Knob = Knob("READWYN_ESPEAK");

/// The folder that holds `espeak-ng-data` for [`ESPEAK`].
pub const ESPEAK_DATA: Knob = Knob("READWYN_ESPEAK_DATA");

/// The folder of the assets of the 3D library.
pub const LIBRARY3D_ASSETS: Knob = Knob("READWYN_LIBRARY3D_ASSETS");

/// A folder for a PNG file of each page of the open book of the 3D library.
pub const PAGES_OUT_3D: Knob = Knob("READWYN_3D_PAGES_OUT");

/// The file of a recorded run of the 3D library that the app plays.
pub const RUN_3D: Knob = Knob("READWYN_3D_RUN");

/// The name of the library of a run of [`RUN_3D`].
pub const RUN_3D_LIBRARY: Knob = Knob("READWYN_3D_LIBRARY");

/// The file of the result of a run of [`RUN_3D`].
pub const RUN_3D_OUT: Knob = Knob("READWYN_3D_RUN_OUT");

/// The minutes that [`RUN_3D`] plays again and again.
pub const RUN_3D_MINUTES: Knob = Knob("READWYN_3D_RUN_MINUTES");

/// If set, the app stays open after a run of [`RUN_3D`].
pub const RUN_3D_STAY: Knob = Knob("READWYN_3D_RUN_STAY");

/// If set, a run of [`RUN_3D`] leaves the 3D library at its end.
pub const RUN_3D_LEAVE: Knob = Knob("READWYN_3D_RUN_LEAVE");

/// Above 0.5, the fine detail of the 3D library is on.
pub const RENDER_FINE_DETAIL: Knob = Knob("RENDER_FINE_DETAIL");

/// The share of the metering of the picture itself.
pub const RENDER_VIEW_METERING: Knob = Knob("RENDER_VIEW_METERING");

/// The key of the metering of the picture.
pub const RENDER_VIEW_KEY: Knob = Knob("RENDER_VIEW_KEY");

/// The saturation of the shadows of the grade.
pub const RENDER_SHADOW_SATURATION: Knob = Knob("RENDER_SHADOW_SATURATION");

/// The bloom of the lens.
pub const RENDER_BLOOM: Knob = Knob("RENDER_BLOOM");

/// The chromatic aberration of the lens.
pub const RENDER_CA: Knob = Knob("RENDER_CA");

/// The distortion of the lens.
pub const RENDER_DISTORTION: Knob = Knob("RENDER_DISTORTION");

/// The softness of the lens.
pub const RENDER_SOFTNESS: Knob = Knob("RENDER_SOFTNESS");

pub const ALL: [Knob; 26] = [
    PAGE_TURN_MS,
    LANGUAGE,
    UPDATE_URL,
    BOOK_LIST,
    HOST_IDLE,
    HOST_HOLD_JOBS,
    TTS_PRONUNCIATION,
    ONNXRUNTIME,
    ESPEAK,
    ESPEAK_DATA,
    LIBRARY3D_ASSETS,
    PAGES_OUT_3D,
    RUN_3D,
    RUN_3D_LIBRARY,
    RUN_3D_OUT,
    RUN_3D_MINUTES,
    RUN_3D_STAY,
    RUN_3D_LEAVE,
    RENDER_FINE_DETAIL,
    RENDER_VIEW_METERING,
    RENDER_VIEW_KEY,
    RENDER_SHADOW_SATURATION,
    RENDER_BLOOM,
    RENDER_CA,
    RENDER_DISTORTION,
    RENDER_SOFTNESS,
];

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
