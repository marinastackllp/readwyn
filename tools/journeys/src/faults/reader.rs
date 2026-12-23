use std::path::{Path, PathBuf};

use super::{As, Injected, Injector, MESSAGE_LIMIT, NoFault, Pause, Sentry, wait_for_message};
use crate::desktop::Desktop;
use crate::journey::Result;
use ryn_api::command_line::shell_word;

pub const MESSAGES: [&str; 1] = ["fault-device-gone"];

pub const STATE: &str = "/tmp/ryn-journeys-reader.pulled";

/// The scan of `/sys` needs root on Linux; the attach on macOS is a program of the user.
const SENTRY_AS: As = if cfg!(target_os = "macos") {
    As::User
} else {
    As::Root
};

pub trait Cable {
    fn pull_out(&mut self, app: Option<u32>, written: Option<&Path>) -> Result<Pull>;
    fn plug_back(&mut self) -> Result<String>;
    fn plug_back_script(&self) -> Result<String>;
}

#[derive(Debug, PartialEq)]
pub enum Pull {
    Out(String),
    Late(String),
}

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

pub struct Staged;

impl Cable for Staged {
    fn pull_out(&mut self, app: Option<u32>, written: Option<&Path>) -> Result<Pull> {
        crate::vm::guard()?;
        // The pull of a disk takes 0.1 s, and a send of a book of a few pages ends in less.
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
    marker: PathBuf,
    state: PathBuf,
    messages: Vec<String>,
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
    pub fn with(cable: C, marker: &Path, state: &Path, messages: Vec<String>) -> Reader<C> {
        Reader {
            cable,
            marker: marker.to_path_buf(),
            state: state.to_path_buf(),
            messages,
            pulled: false,
        }
    }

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
        // The state of an earlier guest names an e-reader that the host took away: the host stages
        // a new copy for each run.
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
    fn drop(&mut self) {
        let _ = self.mend();
    }
}

fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

pub fn teardown_script() -> String {
    teardown_script_at(Path::new(STATE))
}

fn teardown_script_at(state: &Path) -> String {
    let state = shell_word(&state.display().to_string());
    format!("if [ -f {state} ]; then sh {state} && rm -f {state}; fi\n")
}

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
