mod disk;
mod kill;
mod network;
mod reader;

pub use network::Network;

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::desktop::{Desktop, Folders};
use std::collections::BTreeMap;

use crate::journey::{ArgValue, Fault, FaultKind, MessageName, Name, Result};
use crate::text::{Pattern, resolve};
use crate::wait::{POLL, until};

pub trait Injector {
    fn prepare(&mut self, _desktop: &mut dyn Desktop) -> Result<()> {
        Ok(())
    }

    /// Returns when the fault holds. `written` is the file whose write the trigger saw.
    fn inject(&mut self, desktop: &mut dyn Desktop, written: Option<&Path>) -> Injected;

    fn heal(&mut self, _desktop: &mut dyn Desktop) -> Result<()> {
        Ok(())
    }
}

pub type Injected = std::result::Result<String, NoFault>;

#[derive(Debug, PartialEq)]
pub enum NoFault {
    Fail(String),
    /// The moment of the trigger passed before the fault could act: the run is NOT RUN, never FAIL
    /// and never PASS.
    Late(String),
}

impl From<String> for NoFault {
    fn from(reason: String) -> NoFault {
        NoFault::Fail(reason)
    }
}

impl From<&str> for NoFault {
    fn from(reason: &str) -> NoFault {
        NoFault::Fail(reason.to_owned())
    }
}

pub fn built(kind: FaultKind) -> Result<()> {
    match kind {
        FaultKind::K | FaultKind::D | FaultKind::N | FaultKind::E => Ok(()),
    }
}

pub fn injector(fault: &Fault) -> Result<Box<dyn Injector>> {
    built(fault.kind)?;
    let messages = messages(fault);
    match fault.kind {
        FaultKind::K => Ok(Box::new(kill::Kill)),
        FaultKind::D => Ok(Box::new(disk::Disk::new(messages))),
        FaultKind::N => Ok(Box::new(network::Network::new(messages))),
        FaultKind::E => Ok(Box::new(reader::Reader::new(messages))),
    }
}

/// N waits for the check of the connection of the app, each 30 s
/// (`ryn_api::server::RETRY_SECONDS`), and the 7 s of a stalled call.
pub const MESSAGE_LIMIT: Duration = Duration::from_secs(60);

const PROGRAM_LIMIT: Duration = Duration::from_secs(60);

pub fn message_patterns(ids: &[&str]) -> Result<Vec<Pattern>> {
    let mut patterns = Vec::new();
    let saved = BTreeMap::new();
    for language in ryn_text::languages() {
        let texts = ryn_text::texts_of(language);
        for id in ids {
            for system in ["mac", "other"] {
                let name = Name::Message(MessageName {
                    id: (*id).to_owned(),
                    args: BTreeMap::from([
                        ("system".to_owned(), ArgValue::Text(system.to_owned())),
                        ("name".to_owned(), ArgValue::Text("*".to_owned())),
                    ]),
                    part: true,
                });
                let pattern = resolve(texts, &name, &saved)
                    .map_err(|e| format!("the message of a fault: {language}: {e}"))?;
                if !patterns.contains(&pattern) {
                    patterns.push(pattern);
                }
            }
        }
    }
    Ok(patterns)
}

pub fn shown_message<'n>(tree: &'n ryn_ax_probe::Node, patterns: &[Pattern]) -> Option<&'n str> {
    tree.each().into_iter().find_map(|node| {
        [&node.name, &node.value, &node.description]
            .into_iter()
            .find(|text| !text.is_empty() && patterns.iter().any(|p| p.matches(text)))
            .map(String::as_str)
    })
}

pub fn kind_messages(kind: FaultKind) -> &'static [&'static str] {
    match kind {
        FaultKind::D => &disk::MESSAGES,
        FaultKind::N => &network::MESSAGES,
        FaultKind::E => &reader::MESSAGES,
        FaultKind::K => &[],
    }
}

pub fn messages(fault: &Fault) -> Vec<String> {
    match &fault.message {
        Some(messages) => messages.ids().into_iter().map(str::to_owned).collect(),
        None => kind_messages(fault.kind)
            .iter()
            .map(|id| (*id).to_owned())
            .collect(),
    }
}

pub fn validate_messages(kind: FaultKind, ids: &[&str]) -> Result<()> {
    if kind == FaultKind::K {
        return Err("the fault K shows no message: it has no message".to_owned());
    }
    if ids.is_empty() {
        return Err("the message of a fault names at least one message".to_owned());
    }
    message_patterns(ids).map(|_| ())
}

pub fn wait_for_message(
    desktop: &mut dyn Desktop,
    ids: &[String],
    limit: Duration,
) -> Result<String> {
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let patterns = message_patterns(&ids)?;
    let mut last: Option<ryn_ax_probe::Node> = None;
    let shown = until(limit, POLL, || {
        let tree = desktop.snapshot()?;
        let found = shown_message(&tree, &patterns).map(str::to_owned);
        last = Some(tree);
        found.ok_or_else(|| "no message of the fault".to_owned())
    });
    match shown {
        Ok(text) => Ok(format!("the app shows {text:?}")),
        Err(reason) => {
            let seen: Vec<String> = last
                .iter()
                .flat_map(|tree| tree.each())
                .filter(|n| n.role == "alert" || n.role == "status")
                .map(|n| format!("{} {:?}", n.role, n.name))
                .collect();
            let seen = if seen.is_empty() {
                "no alert and no status".to_owned()
            } else {
                seen.join(", ")
            };
            Err(format!(
                "the app shows no message of the fault ({}): {reason}; it shows {seen}",
                ids.join(", ")
            ))
        }
    }
}

pub fn as_root(script: &str) -> Result<String> {
    crate::vm::guard()?;
    let mut command = Command::new("sudo");
    command.args(["-n", "/bin/sh", "-c", script]);
    let what = script.lines().next().unwrap_or_default().to_owned();
    match ryn_api::child::run(&mut command, None, PROGRAM_LIMIT) {
        Ok(done) if done.status.success() => Ok(String::from_utf8_lossy(&done.stdout).into_owned()),
        Ok(done) => Err(format!(
            "sudo sh -c {what:?}: {}: {}",
            done.status,
            String::from_utf8_lossy(&done.stderr).trim()
        )),
        Err(e) => Err(format!("sudo sh -c {what:?}: {e}")),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum As {
    User,
    Root,
}

/// It has a process group of its own, so the end of the job of the guest does not end it.
pub struct Sentry;

impl Sentry {
    pub fn start(name: &str, who: As, teardown: &str) -> Result<Sentry> {
        crate::vm::guard()?;
        let log = Path::new("/tmp").join(format!("ryn-journeys-{name}.log"));
        let out = std::fs::File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
        let err = out
            .try_clone()
            .map_err(|e| format!("{}: {e}", log.display()))?;
        let script = sentry_script(std::process::id(), teardown);
        let mut command = match who {
            As::Root => {
                let mut sudo = Command::new("sudo");
                sudo.args(["-n", "/bin/sh"]);
                sudo
            }
            As::User => Command::new("/bin/sh"),
        };
        command
            .args(["-c", &script])
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(err);
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        command
            .spawn()
            .map_err(|e| format!("the sentry {name}: {e}"))?;
        Ok(Sentry)
    }
}

pub fn sentry_script(guest: u32, teardown: &str) -> String {
    format!("while kill -0 {guest} 2>/dev/null; do sleep 0.2; done\n{teardown}\n")
}

const APP_PROGRAM: &str = "readwyn";

pub struct Pause {
    pid: u32,
}

impl Pause {
    pub fn new(pid: u32) -> Result<Pause> {
        Sentry::start(
            "pause",
            As::User,
            &format!("kill -CONT {pid} 2>/dev/null; true"),
        )?;
        signal(pid, libc::SIGSTOP)?;
        Ok(Pause { pid })
    }
}

impl Drop for Pause {
    fn drop(&mut self) {
        let _ = signal(self.pid, libc::SIGCONT);
    }
}

fn signal(pid: u32, sig: libc::c_int) -> Result<()> {
    let id = libc::pid_t::try_from(pid).map_err(|e| format!("the process {pid}: {e}"))?;
    // SAFETY: `kill` takes any process ID and signal number, and only returns an error.
    if unsafe { libc::kill(id, sig) } != 0 {
        return Err(format!(
            "the signal {sig} to the process {pid}: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

pub fn output(command: &mut Command) -> Result<String> {
    let what = format!("{command:?}");
    match ryn_api::child::run(command, None, PROGRAM_LIMIT) {
        Ok(done) if done.status.success() => Ok(String::from_utf8_lossy(&done.stdout).into_owned()),
        Ok(done) => Err(format!(
            "{what}: {}: {}",
            done.status,
            String::from_utf8_lossy(&done.stderr).trim()
        )),
        Err(e) => Err(format!("{what}: {e}")),
    }
}

pub fn leftovers(folders: &Folders) -> Result<Vec<String>> {
    let mut left = disk::leftovers(folders)?;
    left.extend(network::leftovers()?);
    left.extend(reader::leftovers()?);
    left.extend(crate::server::leftovers()?);
    let mut ps = Command::new("ps");
    ps.args(["-A", "-o", "state=,comm="]);
    if stopped_app(&output(&mut ps)?) {
        left.push(format!("the app {APP_PROGRAM} is stopped (SIGSTOP)"));
    }
    Ok(left)
}

pub fn teardown_all(folders: &Folders) -> String {
    format!(
        "pkill -CONT -x {APP_PROGRAM} 2>/dev/null\n{}{}{}",
        crate::server::teardown_script(),
        reader::teardown_script(),
        fault_teardown(folders)
    )
}

/// D and N run it before they start: an earlier guest can leave its small disk or its cut.
pub fn fault_teardown(folders: &Folders) -> String {
    format!(
        "{}{}",
        network::teardown_script(),
        disk::teardown_script(folders)
    )
}

pub fn stopped_app(ps: &str) -> bool {
    ps.lines().any(|line| {
        let mut words = line.split_whitespace();
        let state = words.next().unwrap_or_default();
        let program = words.collect::<Vec<_>>().join(" ");
        state.starts_with('T')
            && Path::new(&program)
                .file_name()
                .is_some_and(|n| n == APP_PROGRAM)
    })
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
