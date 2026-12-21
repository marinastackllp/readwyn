#![cfg_attr(not(test), warn(clippy::unwrap_used))]
//! The developer knobs: the environment variables that only a debug build or a check build
//! reads, and the gate that keeps a shipping build from reading them (`docs/build-and-test.md`,
//! "The developer knobs").
//!
//! This crate is the one home of the name of each knob. A tool or a test that sets a knob takes
//! its name from here ([`Knob::name`]), for example `ryn_knobs::LANGUAGE.name()`. A shell
//! script writes the name.
//!
//! A debug build reads the knobs (`cfg(debug_assertions)`). A release build reads them only
//! with the feature `on`, which the feature `knobs` of `ryn-app` and of `ryn-ui` turns on.
//! The builds with the knobs are `tools/make-app --knobs` (the profile `dist-knobs`), the 3D
//! runs of `tools/readwyn-linux` (`zigbuild --release --features knobs`), `box build
//! --release` (the app and the capture binary), and `PACKAGE_KNOBS=1
//! tools/make-linux-packages` (into `target/linux-packages-knobs/`). The tests and the
//! examples of `ryn-scene3d` read the knobs in every profile (a dev-dependency with the
//! feature), so a workspace test build reads them too. A build that ships reads no knob:
//! `tools/make-app` without `--knobs` (`--store` refuses `--knobs`),
//! `tools/make-linux-packages` without `PACKAGE_KNOBS`, and the Windows packages.
//! `only_a_check_build_turns_on_the_knobs` of `tools/repo-rules/tests/manifests.rs` checks
//! the manifests and `tools/make-app`, and `cargo test --release -p ryn-knobs` checks the gate
//! of a release build.
//!
//! A production read of the environment outside this crate is a need of the platform
//! (`HOME`, the XDG folders, the languages of the system, `APP_SANDBOX_CONTAINER_ID`,
//! `PATH`), a log to standard error, or a feature that a user reads about.
//! `a_shipping_build_reads_only_the_listed_environment_variables` of
//! `tools/repo-rules/tests/sources.rs` lists each file with its count and its reason. A new
//! variable for a check is a knob.

use std::ffi::OsString;

/// True if this build reads the knobs: a debug build, or a build with the feature `on`. A build
/// that ships (`tools/make-app`, `tools/make-linux-packages`, the Windows packages) has neither,
/// so it ignores every knob.
pub const ON: bool = cfg!(any(debug_assertions, feature = "on"));

/// An environment variable that only a build with [`ON`] reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Knob(&'static str);

impl Knob {
    /// The name of the environment variable.
    pub const fn name(self) -> &'static str {
        self.0
    }

    /// The value of the knob: `None` if the variable is not set or if this build reads no knob.
    pub fn var_os(self) -> Option<OsString> {
        read(ON, self, |name| std::env::var_os(name))
    }

    /// The value of the knob as text: `None` if it is not set, is not Unicode, or if this
    /// build reads no knob.
    pub fn var(self) -> Option<String> {
        self.var_os().and_then(|value| value.into_string().ok())
    }
}

/// The value of `knob` from `env`, only if `on`.
fn read(on: bool, knob: Knob, env: impl Fn(&str) -> Option<OsString>) -> Option<OsString> {
    if on { env(knob.0) } else { None }
}

/// The time of a page turn in milliseconds, for a capture of the animation
/// (`ryn_view::reader::turn_duration`; `tools/readwyn-vm run RYN_PAGE_TURN_MS=8000`).
pub const PAGE_TURN_MS: Knob = Knob("RYN_PAGE_TURN_MS");

/// A folder of `locales/` that wins over the choice and the system: for a translator, and for
/// the captures in each language (`docs/ui/text.md`, "The language of the app").
pub const LANGUAGE: Knob = Knob("RYN_LANGUAGE");

/// Another address of the update document, for the check of the update notice with a test copy
/// of the document (`docs/platforms/linux.md`, "Updates"). Only this address may be plain
/// `http`, and only its document may name a download page on another host.
pub const UPDATE_URL: Knob = Knob("READWYN_UPDATE_URL");

/// The idle time of the command host in seconds, for the tests of `readwyn-cli`
/// (`docs/engine/cli.md`, "The command host").
pub const HOST_IDLE: Knob = Knob("READWYN_HOST_IDLE");

/// If set, each job of the command host waits before its first step until the command host
/// stops (`Core::hold_jobs`): the test of the hand-over to the app needs a job that cannot end
/// before the hand-over (`docs/engine/cli.md`, "The command host").
pub const HOST_HOLD_JOBS: Knob = Knob("READWYN_HOST_HOLD_JOBS");

/// The folder of the pronunciation data of listening without a pack, for the tests and the
/// tools (`ryn_tts::phonemes::pronunciation_folder`).
pub const TTS_PRONUNCIATION: Knob = Knob("RYN_TTS_PRONUNCIATION");

/// The ONNX Runtime library of listening on Linux and Windows, for a build that runs outside
/// a package (`docs/platforms/linux.md`, "The platform services").
pub const ONNXRUNTIME: Knob = Knob("READWYN_ONNXRUNTIME");

/// The program espeak-ng of listening, for the tests in a work container
/// (`ryn_tts::espeak::find`).
pub const ESPEAK: Knob = Knob("READWYN_ESPEAK");

/// The folder that holds `espeak-ng-data` for [`ESPEAK`].
pub const ESPEAK_DATA: Knob = Knob("READWYN_ESPEAK_DATA");

/// The folder of the assets of the 3D library, for the runs and the measurements
/// (`docs/library/3d.md`, "Assets").
pub const LIBRARY3D_ASSETS: Knob = Knob("READWYN_LIBRARY3D_ASSETS");

/// A folder for the print of each page of the open book of the 3D library as a PNG file
/// (`docs/library/3d.md`, "The pages of the reader").
pub const PAGES_OUT_3D: Knob = Knob("READWYN_3D_PAGES_OUT");

/// The file of a recorded run of the 3D library that the app plays (`docs/library/3d.md`,
/// "Recorded runs").
pub const RUN_3D: Knob = Knob("READWYN_3D_RUN");

/// The name of the library of a run of [`RUN_3D`].
pub const RUN_3D_LIBRARY: Knob = Knob("READWYN_3D_LIBRARY");

/// The file of the result of a run of [`RUN_3D`].
pub const RUN_3D_OUT: Knob = Knob("READWYN_3D_RUN_OUT");

/// The minutes of a long session of [`RUN_3D`]: the run plays again and again.
pub const RUN_3D_MINUTES: Knob = Knob("READWYN_3D_RUN_MINUTES");

/// If set, the app stays open after a run of [`RUN_3D`].
pub const RUN_3D_STAY: Knob = Knob("READWYN_3D_RUN_STAY");

/// If set, a run of [`RUN_3D`] leaves the 3D library at its end.
pub const RUN_3D_LEAVE: Knob = Knob("READWYN_3D_RUN_LEAVE");

/// The look of the 3D library, for the experiments of the realism checks
/// (`ryn_scene3d::settings`): above 0.5, the fine detail is on.
pub const RENDER_FINE_DETAIL: Knob = Knob("RENDER_FINE_DETAIL");

/// The share of the metering of the picture itself (`ryn_scene3d::VIEW_METERING`).
pub const RENDER_VIEW_METERING: Knob = Knob("RENDER_VIEW_METERING");

/// The key of the metering of the picture (`ryn_scene3d::VIEW_KEY_DAY`, `VIEW_KEY_DUSK`).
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

/// Every knob, for the documents and the checks.
pub const ALL: [Knob; 25] = [
    PAGE_TURN_MS,
    LANGUAGE,
    UPDATE_URL,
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
