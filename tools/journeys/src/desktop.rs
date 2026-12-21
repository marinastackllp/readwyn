//! The desktop of the guest: the installed app, its tree, the input, the screen, and
//! `readwyn-cli`. The guest runs the steps against [`Desktop`], so the tests of the step
//! runner use a fake desktop, and each system has one implementation.
//!
//! An error of [`Desktop::clear`], of [`Desktop::start`], or of [`Desktop::cli`] says that
//! the machine is wrong: the journey ends as "not run". An error of the other methods is a
//! reason of a step, and the step fails at its deadline.

use std::path::{Path, PathBuf};
use std::time::Duration;

use ryn_ax_probe::Node;

use crate::journey::Result;

#[cfg(target_os = "linux")]
#[path = "desktop/linux.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "desktop/mac.rs"]
mod system;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use system::System;
#[cfg(target_os = "linux")]
pub use system::session_draws;

/// The folders of the user that a journey uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    /// The app folder: `libraries.json`, `settings.json`, the libraries, `cli-host.log`.
    pub app: PathBuf,
    /// The cache folder of the app.
    pub cache: PathBuf,
    /// The Downloads folder: the books of the journey. The sandbox of macOS lets the app and
    /// `readwyn-cli` read it.
    pub downloads: PathBuf,
}

/// The answer of `readwyn-cli`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliAnswer {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
    /// The program did not end by its deadline and was killed: the app hangs.
    pub timed_out: bool,
}

/// The desktop of one system.
pub trait Desktop {
    fn folders(&self) -> &Folders;

    /// The modifier of the shortcuts of the system: `ctrl` on Linux, `cmd` on macOS.
    fn primary(&self) -> &'static str;

    /// Ends every process of the app of this user, stops the command host, removes the app
    /// folder and the cache folder, and sets the language of the system: the empty home of
    /// a journey. An error: the machine is wrong.
    fn clear(&mut self) -> Result<()>;

    /// Gives the system back as the journey found it: for example the language of the
    /// system. The runner calls it at the end of each journey.
    fn finish(&mut self) {}

    /// Starts the installed app as the user does. Its log (`READWYN_LOG=debug`) goes to
    /// `log`. It returns at once: the step waits for the window. An error: the machine is
    /// wrong.
    fn start(&mut self, log: &Path) -> Result<()>;

    /// True while the process of the app runs.
    fn running(&mut self) -> bool;

    /// The process ID of the app that `start` started, if it was started.
    fn pid(&self) -> Option<u32>;

    /// Kills the app with `SIGKILL`, as a crash or a power loss does.
    fn kill(&mut self) -> Result<()>;

    /// The tree of the app: an error while the app serves no tree, and when a read of the
    /// tree fails.
    fn snapshot(&mut self) -> Result<Node>;

    /// Presses the node `id` of the last snapshot.
    fn press(&mut self, id: usize) -> Result<()>;

    /// Clicks the middle of the node `id` of the last snapshot with the pointer.
    fn click(&mut self, id: usize) -> Result<()>;

    /// Gives the keyboard focus to the node `id` of the last snapshot.
    fn focus(&mut self, id: usize) -> Result<()>;

    /// The selected text of the node `id` of the last snapshot.
    fn selected_text(&mut self, id: usize) -> Result<String>;

    /// Presses a key with its modifiers, for example `cmd-q`, in the window of the app.
    fn key(&mut self, spec: &str) -> Result<()>;

    /// Types text into the control that has the focus.
    fn type_text(&mut self, text: &str) -> Result<()>;

    /// Chooses the file `path` in the open dialog of the system that the app shows, and
    /// waits until the dialog is gone, for at most `limit`.
    fn open_file(&mut self, path: &Path, limit: Duration) -> Result<()>;

    /// Writes a PNG of the screen.
    fn screenshot(&mut self, path: &Path) -> Result<()>;

    /// Runs `readwyn-cli` of the installed app with `args`, for at most `limit`. An error:
    /// the program did not start, and the machine is wrong.
    fn cli(&mut self, args: &[String], limit: Duration) -> Result<CliAnswer>;
}

/// Runs `command` for at most `limit` with `ryn_api::child::run`: a program that does not
/// end by then is killed, and the answer says `timed_out`.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn run_cli(mut command: std::process::Command, limit: Duration) -> Result<CliAnswer> {
    use ryn_api::child::{ChildError, run};
    let program = command.get_program().to_string_lossy().into_owned();
    match run(&mut command, None, limit) {
        Ok(done) => Ok(CliAnswer {
            status: done.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&done.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&done.stderr).into_owned(),
            timed_out: false,
        }),
        Err(ChildError::TimedOut(_)) => Ok(CliAnswer {
            status: -1,
            timed_out: true,
            ..CliAnswer::default()
        }),
        Err(e) => Err(format!("{program}: {e}")),
    }
}

/// The locale of the environment of Linux for a language of `locales/`: the variable `LANG`
/// that the session of a user of that language has.
#[cfg(target_os = "linux")]
pub fn linux_locale(language: &str) -> Result<&'static str> {
    Ok(match language {
        "en" => "en_US.UTF-8",
        "de" => "de_DE.UTF-8",
        "es" => "es_ES.UTF-8",
        "fr" => "fr_FR.UTF-8",
        "it" => "it_IT.UTF-8",
        "ja" => "ja_JP.UTF-8",
        "ko" => "ko_KR.UTF-8",
        "nl" => "nl_NL.UTF-8",
        "pl" => "pl_PL.UTF-8",
        "pt-BR" => "pt_BR.UTF-8",
        "ta" => "ta_IN.UTF-8",
        "zh-Hans" => "zh_CN.UTF-8",
        "zh-Hant" => "zh_TW.UTF-8",
        other => return Err(format!("no locale for the language {other:?}")),
    })
}

/// Ok if the screen of `width` × `height` pixels with the bytes `rgb` draws something: a
/// session of GNOME can show only black and the pointer after the start of its VM
/// (`docs/platforms/vm-linux.md`, "Black captures of the desktop VM"). The app then draws
/// no frame, and its tree does not change: the machine is wrong, not the app.
#[cfg(target_os = "linux")]
pub fn screen_draws(width: u32, height: u32, rgb: Vec<u8>) -> Result<()> {
    let image = image::RgbImage::from_raw(width, height, rgb)
        .ok_or_else(|| format!("the screen of {width} × {height} has the wrong size"))?;
    if ryn_vnc::framebuffer::shows_no_window(&image) {
        return Err(format!(
            "{}: the session draws nothing",
            ryn_land::journey::BLACK_SCREEN
        ));
    }
    Ok(())
}

/// True if a control of the open dialog of the system has the keyboard focus: the dialog
/// takes keys.
#[cfg(any(target_os = "linux", test))]
pub fn dialog_takes_keys(tree: &Node) -> bool {
    tree.focused().is_some()
}

/// True if a text field of a file dialog of the system has the keyboard focus: the location
/// field that Ctrl+L opens on Linux takes the path, and the field "Save As" of the save
/// panel of macOS takes the name.
#[cfg(any(target_os = "linux", target_os = "macos", test))]
pub fn location_has_focus(tree: &Node) -> bool {
    tree.focused().is_some_and(|n| n.role == "textfield")
}

/// True if `tree`, the tree of the process of the file dialogs on Linux, has a dialog or a
/// window with a control that has the keyboard focus. The process keeps the windows of its
/// earlier dialogs: only the dialog that shows has the focus. GTK 4 gives no window the
/// state active (2026-12-18).
#[cfg(any(target_os = "linux", test))]
pub fn shown_dialog(tree: &Node) -> bool {
    tree.each()
        .iter()
        .any(|n| (n.role == "dialog" || n.role == "window") && n.focused().is_some())
}

/// The number of file panels of the system in the tree of the app on macOS: the open
/// panel and the save panel. A panel is a dialog, or a window of the app with a split group
/// (`AXSplitGroup`): the panels of a sandboxed app are windows "Open" and "Save" of their
/// own, not dialogs, and AccessKit gives no split group, so a window of GPUI (Settings)
/// has none.
#[cfg(any(target_os = "macos", test))]
pub fn mac_file_panels(tree: &Node) -> usize {
    tree.each()
        .iter()
        .filter(|n| {
            n.role == "dialog"
                || (n.role == "window" && n.each().iter().any(|c| c.native_role == "AXSplitGroup"))
        })
        .count()
}

/// True if a text field of `tree` holds `text`: the field Go to the folder of a file panel
/// of macOS after the path. The column view of the panel also gives each file name as a
/// text field, so a count of the fields does not say that the field went.
#[cfg(any(target_os = "macos", test))]
pub fn field_holds(tree: &Node, text: &str) -> bool {
    tree.each()
        .iter()
        .any(|n| n.role == "textfield" && n.value.contains(text))
}

#[cfg(test)]
#[path = "desktop_tests.rs"]
mod tests;
