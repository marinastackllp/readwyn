//! Fault E: the e-reader goes away.
//!
//! `inject` stops the app (`SIGSTOP`, [`super::Pause`]), pulls the connected e-reader out
//! at once, as a cable that comes loose does, and lets the app go on: so the e-reader goes
//! away in the middle of the write that the trigger saw, whatever the speed of the app.
//! Then it waits until the app shows the message of the fault. If the file whose write
//! the trigger saw is gone when the app stops, the write ended before the pause: the fault
//! pulls nothing, and the run is NOT RUN ([`late`]). `heal` plugs the e-reader
//! back, as the user connects it again, and waits for its mount. The device side is
//! `crate::device` (`pull_out`, `plug_back`):
//!
//! - Linux: the pull deletes the SCSI disk of the staged USB drive
//!   (`/sys/block/<disk>/device/delete`), and the plug scans its SCSI address again.
//! - macOS: the pull is `diskutil unmount force` and `hdiutil detach -force` of the copy of
//!   the run, and the plug attaches the copy again.
//!
//! Each part touches only the e-reader that the host staged for the run, and only in a
//! journeys VM ([`crate::vm::guard`]): a real e-reader on USB is never touched.
//!
//! While the e-reader is out, the file [`STATE`] holds the script that plugs it back. The
//! sentry of the fault runs it if the guest ends before `heal` (a failure, a signal, a
//! kill), and `ryn-journeys leftovers` names the file and runs it too.

use std::path::{Path, PathBuf};

use super::{As, Injected, Injector, MESSAGE_LIMIT, NoFault, Pause, Sentry, wait_for_message};
use crate::desktop::Desktop;
use crate::journey::Result;
use ryn_api::command_line::shell_word;

/// The messages of an e-reader that went away.
pub const MESSAGES: [&str; 1] = ["fault-device-gone"];

/// The file with the script that plugs the e-reader back, while it is out.
pub const STATE: &str = "/tmp/ryn-journeys-reader.pulled";

/// Who runs the script of [`STATE`] in the sentry: the scan of `/sys` needs root on
/// Linux, and the attach of the copy is a program of the user on macOS.
const SENTRY_AS: As = if cfg!(target_os = "macos") {
    As::User
} else {
    As::Root
};

/// The cable of the e-reader: the e-reader of the journey, or a fake in a test.
pub trait Cable {
    /// Pulls the e-reader out while the app, the process `app`, is stopped, if the write of
    /// `written` still runs then ([`late`]). The text names the disk.
    fn pull_out(&mut self, app: Option<u32>, written: Option<&Path>) -> Result<Pull>;
    /// Plugs the e-reader back and waits for its mount. The text names the mount.
    fn plug_back(&mut self) -> Result<String>;
    /// The script of the plug without its wait ([`crate::device::plug_back_script`]).
    fn plug_back_script(&self) -> Result<String>;
}

/// What a pull did.
#[derive(Debug, PartialEq)]
pub enum Pull {
    /// The e-reader is out: the text names the disk.
    Out(String),
    /// The write of the trigger ended before the pause, and the e-reader stays in: the
    /// text says why ([`late`]).
    Late(String),
}

/// Why a pull comes too late: the file `written`, whose write the trigger saw, is gone
/// while the app is stopped, so the write ended before the pause (a small book on a fast
/// disk). `None` if the file is still there, or if the trigger named no file.
pub fn late(written: Option<&Path>) -> Option<String> {
    let written = written?;
    match written.try_exists() {
        Ok(false) => Some(format!(
            "the write ended before the pause: {} is gone",
            written.display()
        )),
        _ => None,
    }
}

/// The e-reader that the host staged for the run.
pub struct Staged;

impl Cable for Staged {
    fn pull_out(&mut self, app: Option<u32>, written: Option<&Path>) -> Result<Pull> {
        crate::vm::guard()?;
        // The app waits while the cable comes out: the pull of a disk takes 0.1 s, and a
        // send of a book of a few pages ends in less.
        let pause = app.map(Pause::new).transpose()?;
        if let Some(why) = late(written) {
            return Ok(Pull::Late(why));
        }
        let pulled = crate::device::pull_out();
        drop(pause);
        pulled.map(|text| {
            Pull::Out(if app.is_some() {
                format!("paused the app, {text}, and let the app go on")
            } else {
                text
            })
        })
    }

    fn plug_back(&mut self) -> Result<String> {
        crate::vm::guard()?;
        crate::device::plug_back()
    }

    fn plug_back_script(&self) -> Result<String> {
        crate::device::plug_back_script()
    }
}

pub struct Reader<C: Cable = Staged> {
    cable: C,
    /// The marker of a journeys VM ([`crate::vm::MARKER`]).
    marker: PathBuf,
    /// The file of the plug-back script ([`STATE`]).
    state: PathBuf,
    /// The messages that show the fault.
    messages: Vec<String>,
    /// True while the e-reader is out.
    pulled: bool,
}

impl Reader {
    pub fn new(messages: Vec<String>) -> Reader {
        Reader::with(
            Staged,
            Path::new(crate::vm::MARKER),
            Path::new(STATE),
            messages,
        )
    }
}

impl<C: Cable> Reader<C> {
    /// The fault with the cable `cable`, the marker `marker`, and the state file `state`.
    pub fn with(cable: C, marker: &Path, state: &Path, messages: Vec<String>) -> Reader<C> {
        Reader {
            cable,
            marker: marker.to_path_buf(),
            state: state.to_path_buf(),
            messages,
            pulled: false,
        }
    }

    /// Plugs the e-reader back if it is out, and removes the state file.
    fn mend(&mut self) -> Result<String> {
        if !self.pulled {
            return Ok("the e-reader is connected".to_owned());
        }
        crate::vm::guard_at(&self.marker)?;
        let plugged = self.cable.plug_back()?;
        self.pulled = false;
        remove(&self.state)?;
        Ok(plugged)
    }
}

impl<C: Cable> Injector for Reader<C> {
    fn prepare(&mut self, _desktop: &mut dyn Desktop) -> Result<()> {
        crate::vm::guard_at(&self.marker)?;
        // The state of an earlier guest names an e-reader that the host took away: the
        // host stages a new copy for each run.
        remove(&self.state)?;
        Sentry::start("reader", SENTRY_AS, &teardown_script_at(&self.state))?;
        Ok(())
    }

    fn inject(&mut self, desktop: &mut dyn Desktop, written: Option<&Path>) -> Injected {
        crate::vm::guard_at(&self.marker)?;
        // The script goes first: a guest that ends during the pull leaves the plug-back.
        let script = self.cable.plug_back_script()?;
        std::fs::write(&self.state, script)
            .map_err(|e| format!("{}: {e}", self.state.display()))?;
        self.pulled = true;
        let pulled = match self.cable.pull_out(desktop.pid(), written)? {
            Pull::Out(text) => text,
            Pull::Late(why) => {
                self.pulled = false;
                remove(&self.state)?;
                return Err(NoFault::Late(why));
            }
        };
        let shown = wait_for_message(desktop, &self.messages, MESSAGE_LIMIT)?;
        Ok(format!("{pulled}; {shown}"))
    }

    fn heal(&mut self, _desktop: &mut dyn Desktop) -> Result<()> {
        self.mend().map(|_| ())
    }
}

impl<C: Cable> Drop for Reader<C> {
    /// A run that failed before its recovery plugs the e-reader back too.
    fn drop(&mut self) {
        let _ = self.mend();
    }
}

/// Removes `path` if it is there.
fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// The script that plugs the e-reader back if it is out: it runs the script of [`STATE`],
/// and removes the file only if the script ends well (on Linux: the address of the
/// e-reader has a disk again, [`crate::device::plug_back_script`]). A plug-back that
/// fails keeps the file, so the leftovers name it. It does nothing if the e-reader is in.
pub fn teardown_script() -> String {
    teardown_script_at(Path::new(STATE))
}

fn teardown_script_at(state: &Path) -> String {
    let state = shell_word(&state.display().to_string());
    format!("if [ -f {state} ]; then sh {state} && rm -f {state}; fi\n")
}

/// What a run of E can leave in the VM: an e-reader that is out.
pub fn leftovers() -> Result<Vec<String>> {
    leftovers_at(Path::new(STATE))
}

pub fn leftovers_at(state: &Path) -> Result<Vec<String>> {
    match std::fs::read_to_string(state) {
        Ok(script) => Ok(vec![format!(
            "the e-reader is out ({}: {})",
            state.display(),
            script.lines().next().unwrap_or_default()
        )]),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", state.display())),
    }
}

#[cfg(test)]
#[path = "reader_tests.rs"]
mod tests;
