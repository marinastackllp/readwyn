//! A step of a landing: a command whose output goes to a log file, with a time limit, and
//! a flag that stops it.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How a command ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// It exited with this status (`None`: a signal ended it).
    Exit(Option<i32>),
    /// It passed its time limit, and was stopped.
    TimedOut,
    /// The flag stopped it.
    Stopped,
    /// It did not start.
    NoStart,
}

impl End {
    pub fn passed(self) -> bool {
        self == End::Exit(Some(0))
    }

    pub fn describe(self) -> String {
        match self {
            End::Exit(Some(code)) => format!("exit status {code}"),
            End::Exit(None) => "ended by a signal".to_owned(),
            End::TimedOut => "it passed its time limit".to_owned(),
            End::Stopped => "stopped".to_owned(),
            End::NoStart => "it did not start".to_owned(),
        }
    }
}

/// The folder of the logs of the landing steps: `<git folder>/land`.
pub struct Logs {
    pub dir: PathBuf,
}

impl Logs {
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{name}.log"))
    }

    /// A new, empty log file for `name`.
    pub fn create(&self, name: &str) -> Result<(PathBuf, File), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
        let path = self.path(name);
        let file = File::create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok((path, file))
    }
}

/// A shell command: `sh -c TEXT`.
pub fn shell(text: &str) -> Command {
    let mut command = Command::new("sh");
    command.args(["-c", text]);
    command
}

/// Runs `command` with its output (standard output and error) in `log`, and its input from
/// `input` (or none). Stops it after `limit`, or when `stop` turns true.
pub fn run(
    command: &mut Command,
    log: &File,
    input: Option<Stdio>,
    limit: Duration,
    stop: &AtomicBool,
) -> End {
    // A stop that came before the step: the step does not start.
    if stop.load(Ordering::Relaxed) || crate::signals::signalled() {
        return End::Stopped;
    }
    let (Ok(out), Ok(err)) = (log.try_clone(), log.try_clone()) else {
        return End::NoStart;
    };
    command
        .stdin(input.unwrap_or_else(Stdio::null))
        .stdout(out)
        .stderr(err);
    match command.spawn() {
        Ok(child) => wait(child, limit, stop),
        Err(e) => {
            use std::io::Write;
            let _ = writeln!(&*log, "{command:?} did not start: {e}");
            End::NoStart
        }
    }
}

/// [`run`] of `command` in a process group of its own: a time limit or a stop ends the
/// whole group (SIGTERM, then SIGKILL after 10 s), so that no child of the command (a
/// build, a `dc-lease claim`, a run under a lease) goes on after the step.
pub fn run_group(command: &mut Command, log: &File, limit: Duration, stop: &AtomicBool) -> End {
    use std::os::unix::process::CommandExt;
    if stop.load(Ordering::Relaxed) || crate::signals::signalled() {
        return End::Stopped;
    }
    let (Ok(out), Ok(err)) = (log.try_clone(), log.try_clone()) else {
        return End::NoStart;
    };
    command
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .process_group(0);
    match command.spawn() {
        Ok(child) => wait_with(child, limit, stop, true),
        Err(e) => {
            use std::io::Write;
            let _ = writeln!(&*log, "{command:?} did not start: {e}");
            End::NoStart
        }
    }
}

/// [`run`] of a command that waits in a queue, in at most `waits` waits of `wait` each.
/// The command stays one process for all its waits, so that it keeps its place in the
/// queue: a new wait starts no new command. `each(n)` runs at the start of wait `n`: for
/// the first wait before the command starts. After the last wait, the command ends with
/// [`End::TimedOut`]. Returns how the command ended and the wait in which it ended (1 if it
/// did not start): the wait of the last pass (every 100 ms) that saw the command run. So a
/// command that ends in the last 100 ms of wait k ends in wait k, also if the pass that sees
/// its end comes after the border; one that ends after the border ends in wait k + 1 if a
/// pass saw it run after the border.
pub fn run_in_waits(
    command: &mut Command,
    log: &File,
    wait: Duration,
    waits: u32,
    stop: &AtomicBool,
    each: &mut dyn FnMut(u32),
) -> (End, u32) {
    if stop.load(Ordering::Relaxed) || crate::signals::signalled() {
        return (End::Stopped, 1);
    }
    let (Ok(out), Ok(err)) = (log.try_clone(), log.try_clone()) else {
        return (End::NoStart, 1);
    };
    each(1);
    command.stdin(Stdio::null()).stdout(out).stderr(err);
    let child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            use std::io::Write;
            let _ = writeln!(&*log, "{command:?} did not start: {e}");
            return (End::NoStart, 1);
        }
    };
    let mut current = 1;
    let mut tick = |elapsed: Duration| {
        let n = wait_number(elapsed, wait, waits);
        while current < n {
            current += 1;
            each(current);
        }
    };
    let end = wait_ticking(child, wait.saturating_mul(waits), stop, false, &mut tick);
    (end, current)
}

/// Waits until `deadline`, or until `stop` turns true or a signal comes: true if a stop or
/// a signal ended the pause. It checks every 100 ms.
pub fn pause_until(deadline: Instant, stop: &AtomicBool) -> bool {
    loop {
        if stop.load(Ordering::Relaxed) || crate::signals::signalled() {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        std::thread::sleep((deadline - now).min(Duration::from_millis(100)));
    }
}

/// The wait (1 to `waits`) that `elapsed` falls in, with waits of `wait` each.
pub fn wait_number(elapsed: Duration, wait: Duration, waits: u32) -> u32 {
    let whole = elapsed.as_millis() / wait.as_millis().max(1);
    u32::try_from(whole)
        .unwrap_or(u32::MAX)
        .saturating_add(1)
        .min(waits.max(1))
}

/// Waits for `child` until it ends, its time is over, or `stop` turns true.
pub fn wait(child: Child, limit: Duration, stop: &AtomicBool) -> End {
    wait_with(child, limit, stop, false)
}

/// [`wait`]; with `group`, the end of a time limit or a stop ends the process group of
/// `child`, whose leader it is.
fn wait_with(child: Child, limit: Duration, stop: &AtomicBool, group: bool) -> End {
    wait_ticking(child, limit, stop, group, &mut |_| {})
}

/// [`wait_with`] that gives `tick` the time since the start at each pass (every 100 ms) in
/// which `child` still runs: the end of `child` comes before the tick of its pass.
fn wait_ticking(
    mut child: Child,
    limit: Duration,
    stop: &AtomicBool,
    group: bool,
    tick: &mut dyn FnMut(Duration),
) -> End {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return End::Exit(status.code()),
            Ok(None) => {}
            Err(_) => return End::Exit(None),
        }
        tick(start.elapsed());
        let end = if stop.load(Ordering::Relaxed) || crate::signals::signalled() {
            End::Stopped
        } else if start.elapsed() > limit {
            End::TimedOut
        } else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        end_child(&mut child, group);
        return end;
    }
}

/// Ends `child`: SIGTERM, so that a wrapper (`dc-lease run`) can end its own command, and
/// SIGKILL after 10 s. With `group`, both signals go to the process group of `child`, whose
/// leader it is: its children end too, also after the end of `child`.
fn end_child(child: &mut Child, group: bool) {
    let Ok(pid) = i32::try_from(child.id()) else {
        let _ = child.kill();
        let _ = child.wait();
        return;
    };
    // The group of a leader that this process did not wait for yet: its id names no other
    // group.
    let target = if group { -pid } else { pid };
    // SAFETY: kill(2) with the id of a child process (or of its group) that this process
    // did not wait for yet: the id still names that child.
    unsafe {
        libc::kill(target, libc::SIGTERM);
    }
    let start = Instant::now();
    let mut ended = false;
    while start.elapsed() < Duration::from_secs(10) {
        if let Ok(Some(_)) = child.try_wait() {
            ended = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if group {
        // SAFETY: as above. The leader can have ended: a group that has other members
        // keeps its id, and a group without members gives ESRCH.
        unsafe {
            libc::kill(-pid, libc::SIGKILL);
        }
    }
    if !ended {
        let _ = child.kill();
    }
    let _ = child.wait();
}

/// The time since `start` in whole seconds, at least 0.
pub fn seconds(start: Instant) -> u64 {
    start.elapsed().as_secs()
}

/// The words of a line of a failure: a failed test, a panic, or an error of the compiler.
const FAILED: [&str; 4] = [" FAIL [", "panicked at", "error[", "error: "];

/// The report of a failed step from its log `text`: the lines of the failures (at most
/// 30), then the last 40 lines. The end of the output of nextest is only its summary.
pub fn report(text: &str) -> String {
    let failed: Vec<&str> = text
        .lines()
        .filter(|l| FAILED.iter().any(|w| l.contains(w)))
        .take(30)
        .collect();
    let lines: Vec<&str> = text.lines().collect();
    let end = lines[lines.len().saturating_sub(40)..].join("\n");
    let mut out = String::new();
    if !failed.is_empty() {
        out.push_str(&format!("The failed lines:\n{}\n", failed.join("\n")));
    }
    out.push_str(&format!("The end of its output:\n{end}"));
    out
}

/// The report of the failed step whose log is at `path` (`report`).
pub fn report_of(path: &Path) -> String {
    report(&std::fs::read_to_string(path).unwrap_or_default())
}
