use std::path::{Path, PathBuf};
use std::process::ExitStatus;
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    pub app: PathBuf,
    pub cache: PathBuf,
    /// The sandbox of macOS lets the app and `readwyn-cli` read this folder.
    pub downloads: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliAnswer {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

pub trait Desktop {
    fn folders(&self) -> &Folders;

    fn primary(&self) -> &'static str;

    fn clear(&mut self) -> Result<()>;

    fn finish(&mut self) {}

    /// For each later start of the app.
    fn set_variable(&mut self, name: &'static str, value: String);

    fn start(&mut self, log: &Path) -> Result<()>;

    fn running(&mut self) -> bool;

    /// `None` while the app runs and before its first start.
    fn exit_status(&mut self) -> Option<ExitStatus>;

    fn pid(&self) -> Option<u32>;

    fn kill(&mut self) -> Result<()>;

    fn snapshot(&mut self) -> Result<Node>;

    fn press(&mut self, id: usize) -> Result<()>;

    fn click(&mut self, id: usize) -> Result<()>;

    fn focus(&mut self, id: usize) -> Result<()>;

    fn selected_text(&mut self, id: usize) -> Result<String>;

    fn key(&mut self, spec: &str) -> Result<()>;

    fn type_text(&mut self, text: &str) -> Result<()>;

    fn open_file(&mut self, path: &Path, limit: Duration) -> Result<()>;

    fn screenshot(&mut self, path: &Path) -> Result<()>;

    fn cli(&mut self, args: &[String], limit: Duration) -> Result<CliAnswer>;
}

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

#[cfg(any(target_os = "linux", test))]
pub fn dialog_takes_keys(tree: &Node) -> bool {
    tree.focused().is_some()
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
pub fn location_has_focus(tree: &Node) -> bool {
    tree.focused().is_some_and(|n| n.role == "textfield")
}

/// The process of the file dialogs keeps the windows of its earlier dialogs, and GTK 4 gives no
/// window the state active. Only the shown dialog has the focus.
#[cfg(any(target_os = "linux", test))]
pub fn shown_dialog(tree: &Node) -> bool {
    tree.each()
        .iter()
        .any(|n| (n.role == "dialog" || n.role == "window") && n.focused().is_some())
}

/// The file panels of a sandboxed app are windows, not dialogs. AccessKit gives no `AXSplitGroup`,
/// so a window of GPUI has none.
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

/// The column view of a file panel of macOS also gives each file name as a text field, so a count
/// of the fields does not say that the field Go to the folder went.
#[cfg(any(target_os = "macos", test))]
pub fn field_holds(tree: &Node, text: &str) -> bool {
    tree.each()
        .iter()
        .any(|n| n.role == "textfield" && n.value.contains(text))
}

#[cfg(test)]
#[path = "desktop_tests.rs"]
mod tests;
