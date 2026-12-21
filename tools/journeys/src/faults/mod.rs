//! The kinds of fault (`docs/journeys.md`, "Faults"). The runner (`crate::guest`) owns the shared
//! parts of every fault run: the trigger (`after` a step, or `during` a step when a
//! condition holds), the recovery (start, the main window, the steps of `recover`), and the
//! checks. A kind gives only its [`Injector`].
//!
//! - K: the app is killed (`kill.rs`). Built.
//! - D: the disk is full (`disk.rs`). Built.
//! - N: the network ends (`network.rs`). Built.
//! - E: the e-reader goes away (`reader.rs`). Built.
//!
//! D, N, and E act on the system around the app, never inside it: a small disk at the app
//! folder, a route or a packet filter of the system, the USB disk of the e-reader. Each such fault ends on every exit
//! path of the guest ([`Sentry`]): `heal` gives the system back during the run, the drop of
//! the injector gives it back after a failure, and the sentry gives it back when the guest
//! process ends, also after a signal or a kill.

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

/// One kind of fault in the guest.
pub trait Injector {
    /// Before the first step of the journey: for example, D puts the app folder on a small
    /// disk.
    fn prepare(&mut self, _desktop: &mut dyn Desktop) -> Result<()> {
        Ok(())
    }

    /// The fault, at its trigger. It returns when the fault holds: for K, when the process
    /// ended; for D, N, and E, when the app shows the message of the fault
    /// ([`wait_for_message`]). `written` is the file whose write the trigger saw (a
    /// condition `write` or `device_write`), else `None`.
    fn inject(&mut self, desktop: &mut dyn Desktop, written: Option<&Path>) -> Injected;

    /// After the fault, before the recovery: for example, D gives the disk room again and
    /// N lets the network through again. The app can still run.
    fn heal(&mut self, _desktop: &mut dyn Desktop) -> Result<()> {
        Ok(())
    }
}

/// The result of [`Injector::inject`]: the text of the fault, or why no fault holds.
pub type Injected = std::result::Result<String, NoFault>;

/// Why [`Injector::inject`] gave no fault.
#[derive(Debug, PartialEq)]
pub enum NoFault {
    /// The app or the system is wrong: the run fails.
    Fail(String),
    /// The moment of the trigger passed before the fault could act, for example a write
    /// that ended before the pause of E: the run is NOT RUN, never FAIL and never PASS.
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

/// Whether the kind is built. A journey file with a kind that is not built does not
/// validate. Each kind is built.
pub fn built(kind: FaultKind) -> Result<()> {
    match kind {
        FaultKind::K | FaultKind::D | FaultKind::N | FaultKind::E => Ok(()),
    }
}

/// The injector of `fault`.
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

/// The time that the app has to show the message of a fault after the fault holds. N
/// waits for the check of the connection of the app, which runs each 30 s
/// (`ryn_api::server::RETRY_SECONDS`), and the 7 s of a stalled call.
pub const MESSAGE_LIMIT: Duration = Duration::from_secs(60);

/// The deadline of one program of the system that a fault runs (`sudo`, `mount`, `ip`,
/// `pfctl`, `hdiutil`).
const PROGRAM_LIMIT: Duration = Duration::from_secs(60);

/// The patterns of the messages `ids` of `locales/`, in each language, as the app shows
/// them in a text of its tree (`text::resolve`): with each form of `$system` (`mac` and
/// `other`), with any text for `$name` (the name of the other computer), and with any
/// text before and after.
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

/// The first text of `node` and its children that matches one of `patterns`: its name,
/// its value, or its description.
pub fn shown_message<'n>(tree: &'n ryn_ax_probe::Node, patterns: &[Pattern]) -> Option<&'n str> {
    tree.each().into_iter().find_map(|node| {
        [&node.name, &node.value, &node.description]
            .into_iter()
            .find(|text| !text.is_empty() && patterns.iter().any(|p| p.matches(text)))
            .map(String::as_str)
    })
}

/// The messages of a fault of `kind` without a `message`.
pub fn kind_messages(kind: FaultKind) -> &'static [&'static str] {
    match kind {
        FaultKind::D => &disk::MESSAGES,
        FaultKind::N => &network::MESSAGES,
        FaultKind::E => &reader::MESSAGES,
        FaultKind::K => &[],
    }
}

/// The messages that show `fault`: its `message`, or the messages of its kind.
pub fn messages(fault: &Fault) -> Vec<String> {
    match &fault.message {
        Some(messages) => messages.ids().into_iter().map(str::to_owned).collect(),
        None => kind_messages(fault.kind)
            .iter()
            .map(|id| (*id).to_owned())
            .collect(),
    }
}

/// Checks the `message` of a fault of `kind` when the journey file is read: K shows no
/// message, and each ID is a message of `locales/` with its arguments.
pub fn validate_messages(kind: FaultKind, ids: &[&str]) -> Result<()> {
    if kind == FaultKind::K {
        return Err("the fault K shows no message: it has no message".to_owned());
    }
    if ids.is_empty() {
        return Err("the message of a fault names at least one message".to_owned());
    }
    message_patterns(ids).map(|_| ())
}

/// Waits until the app shows one of the messages `ids` of `locales/en/fault.ftl`, in any
/// language, for at most `limit`: the proof that the user knows (`docs/storage.md`,
/// "Faults of the computer", promise 3). The error names the alerts and the status lines
/// that the app showed instead.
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

/// Runs `script` with `sh` as root (`sudo -n`), for at most [`PROGRAM_LIMIT`]. Its
/// standard output, or the error with its standard error.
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

/// Who runs the script of a [`Sentry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum As {
    /// The user of the guest: for a process of the guest, such as the other computer.
    User,
    /// Root (`sudo -n`): for a mount, a route, or a packet filter.
    Root,
}

/// A process that gives the system back when the guest process ends, whatever ends it:
/// the end of the run, a failure, a signal, or `SIGKILL` from the host. It runs `teardown`
/// with `sh` after the end of the guest, and then ends. It is in a process group of its
/// own, so the end of the job of the guest does not end it.
pub struct Sentry;

impl Sentry {
    /// Starts the sentry `name` with its `teardown` script. Its output goes to
    /// `/tmp/ryn-journeys-<name>.log`.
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

/// The script of a sentry: wait while the process `guest` runs, then `teardown`.
pub fn sentry_script(guest: u32, teardown: &str) -> String {
    format!("while kill -0 {guest} 2>/dev/null; do sleep 0.2; done\n{teardown}\n")
}

/// The name of the program of the app on Linux (`/usr/bin/readwyn`) and on macOS
/// (`Readwyn.app/Contents/MacOS/readwyn`).
const APP_PROGRAM: &str = "readwyn";

/// The app, stopped with `SIGSTOP` until the end of the pause. A fault that takes time to
/// build (a fill of the disk) builds it while the app waits, so the app does not finish
/// its work before the fault is in place. The pause acts on the process from the system,
/// as a busy system does, not inside the app. The app goes on (`SIGCONT`) at the drop of
/// the pause, and a sentry sends `SIGCONT` too if the guest ends during the pause.
///
/// What a pause at a trigger does not cover: one `write` call that ends short, and
/// `ENOSPC` at `fsync` or `rename` while another thread of the app is between two writes:
/// the pause stops each thread at once.
pub struct Pause {
    pid: u32,
}

impl Pause {
    /// Stops the app, the process `pid` (`Desktop::pid`).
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

/// Sends `sig` to the process `pid`.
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

/// The standard output of `command`, run for at most [`PROGRAM_LIMIT`]: an error if it
/// fails.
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

/// What the runs of the faults and of the other computer can leave in the VM: the small
/// disk of D, the cut of N, the e-reader that E pulled out, the other computer, and an app
/// that a pause stopped. Each
/// entry names one thing. It changes nothing.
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

/// The script of root that removes each thing of [`leftovers`]: the app goes on, the other
/// computer stops, the e-reader comes back, the cut ends, and the small disk goes.
pub fn teardown_all(folders: &Folders) -> String {
    format!(
        "pkill -CONT -x {APP_PROGRAM} 2>/dev/null\n{}{}{}",
        crate::server::teardown_script(),
        reader::teardown_script(),
        fault_teardown(folders)
    )
}

/// The script of root that removes the small disk of D and the cut of N that an earlier
/// guest left. `prepare` of each kind runs it: a fault does not start on the state of
/// another kind.
pub fn fault_teardown(folders: &Folders) -> String {
    format!(
        "{}{}",
        network::teardown_script(),
        disk::teardown_script(folders)
    )
}

/// True if the output of `ps -A -o state=,comm=` has the app in the state `T` (stopped).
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
