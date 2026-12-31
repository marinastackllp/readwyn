use std::ffi::OsStr;
use std::fs::File;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Exit(Option<i32>),
    TimedOut,
    Stopped,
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

pub struct Logs {
    pub dir: PathBuf,
}

impl Logs {
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{name}.log"))
    }

    pub fn create(&self, name: &str) -> Result<(PathBuf, File), String> {
        std::fs::create_dir_all(&self.dir).map_err(|e| format!("{}: {e}", self.dir.display()))?;
        let path = self.path(name);
        let file = File::create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok((path, file))
    }
}

pub fn shell(text: &str) -> Command {
    let mut command = Command::new("sh");
    command.args(["-c", text]);
    command
}

pub fn run(
    command: &mut Command,
    log: &File,
    input: Option<Stdio>,
    limit: Duration,
    stop: &AtomicBool,
) -> End {
    run_watched(command, log, input, limit, stop, None)
}

pub fn run_watched(
    command: &mut Command,
    log: &File,
    input: Option<Stdio>,
    limit: Duration,
    stop: &AtomicBool,
    watch: Option<&Watch>,
) -> End {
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
    if let Some(watch) = watch {
        watch.adopt(command);
    }
    match command.spawn() {
        Ok(child) => watch_wait(watch, child, |child| wait(child, limit, stop)),
        Err(e) => {
            use std::io::Write;
            let _ = writeln!(&*log, "{command:?} did not start: {e}");
            End::NoStart
        }
    }
}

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

/// The returned wait is the wait of the last pass (every 100 ms) that saw the command run. So a
/// command that ends in the last 100 ms of wait k ends in wait k, also if the pass that sees its
/// end comes after the border.
pub fn run_in_waits(
    command: &mut Command,
    log: &File,
    wait: Duration,
    waits: u32,
    stop: &AtomicBool,
    watch: Option<&Watch>,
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
    if let Some(watch) = watch {
        watch.adopt(command);
    }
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
    let end = watch_wait(watch, child, |child| {
        wait_ticking(
            child,
            wait.saturating_mul(waits),
            stop,
            false,
            &mut tick,
            &mut poll,
        )
    });
    (end, current)
}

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

pub fn wait_number(elapsed: Duration, wait: Duration, waits: u32) -> u32 {
    let whole = elapsed.as_millis() / wait.as_millis().max(1);
    u32::try_from(whole)
        .unwrap_or(u32::MAX)
        .saturating_add(1)
        .min(waits.max(1))
}

pub fn wait(child: Child, limit: Duration, stop: &AtomicBool) -> End {
    wait_with(child, limit, stop, false)
}

fn wait_with(child: Child, limit: Duration, stop: &AtomicBool, group: bool) -> End {
    wait_ticking(child, limit, stop, group, &mut |_| {}, &mut poll)
}

fn poll() {
    std::thread::sleep(Duration::from_millis(100));
}

fn wait_ticking(
    mut child: Child,
    limit: Duration,
    stop: &AtomicBool,
    group: bool,
    tick: &mut dyn FnMut(Duration),
    pause: &mut dyn FnMut(),
) -> End {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return End::Exit(status.code()),
            Ok(None) => {}
            Err(_) => return End::Exit(None),
        }
        let elapsed = start.elapsed();
        tick(elapsed);
        let end = if stop.load(Ordering::Relaxed) || crate::signals::signalled() {
            End::Stopped
        } else if elapsed > limit {
            End::TimedOut
        } else {
            pause();
            continue;
        };
        end_child(&mut child, group);
        return end;
    }
}

/// SIGTERM first, so that a wrapper (`dc-lease run`) can end its own command.
pub(crate) fn end_child(child: &mut Child, group: bool) {
    let Ok(pid) = i32::try_from(child.id()) else {
        let _ = child.kill();
        let _ = child.wait();
        return;
    };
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

/// The end of the input without `done` means that `ryn-land` died (SIGKILL, abort).
const WATCH: &str = "trap '' HUP INT PIPE
groups=
while read -r line; do
  case $line in
    done) exit 0 ;;
    +*) groups=\"$groups ${line#+}\" ;;
    -*) left=; for g in $groups; do [ \"$g\" = \"${line#-}\" ] || left=\"$left $g\"; done
        groups=$left ;;
  esac
done
for g in $groups; do kill -TERM -\"$g\" 2>/dev/null; done
i=0
while [ $i -lt 100 ]; do
  alive=
  for g in $groups; do kill -0 -\"$g\" 2>/dev/null && alive=1; done
  [ -z \"$alive\" ] && break
  sleep 0.1
  i=$((i + 1))
done
for g in $groups; do kill -KILL -\"$g\" 2>/dev/null; done
[ $# -eq 0 ] || exec \"$@\" >/dev/null 2>&1";

/// A SIGKILL or an abort of `ryn-land` runs no drop. Without the watch, a `dc-lease claim` would
/// wait in the queue of the pool as an orphan until its idle limit.
/// Limit: on Apple targets std makes the pipe close-on-exec in a second step. A child that another
/// thread starts between the two steps keeps the pipe open, and the watch then acts only after the
/// end of that child.
pub struct Watch {
    input: Option<std::io::PipeWriter>,
    child: Child,
}

impl Watch {
    pub fn start<S: AsRef<OsStr>>(after: &[S]) -> Result<Watch, String> {
        use std::os::unix::process::CommandExt;
        let (reader, writer) = std::io::pipe().map_err(|e| format!("the watch: {e}"))?;
        let child = Command::new("sh")
            .args(["-c", WATCH, "watch"])
            .args(after)
            .stdin(reader)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .map_err(|e| format!("the watch did not start: {e}"))?;
        Ok(Watch {
            input: Some(writer),
            child,
        })
    }

    /// The child names its process group to the watch before its `exec`, so a command that starts
    /// is always known.
    fn adopt(&self, command: &mut Command) {
        use std::os::unix::process::CommandExt;
        let Some(fd) = self.input.as_ref().map(AsRawFd::as_raw_fd) else {
            return;
        };
        command.process_group(0);
        // SAFETY: the closure runs in the child between `fork` and `exec`. It calls only
        // `getpid` and `write`, which are async-signal-safe, and writes from a buffer on
        // its stack: it allocates nothing. A line of at most 12 bytes is one atomic write.
        unsafe {
            command.pre_exec(move || {
                let mut line = [0u8; 12];
                let len = pid_line(b'+', libc::getpid(), &mut line);
                libc::write(fd, line.as_ptr().cast(), len);
                Ok(())
            });
        }
    }

    /// The group id of an ended command can name another group later.
    fn left(&self, pid: u32) {
        if let Some(mut input) = self.input.as_ref() {
            let _ = input.write_all(format!("-{pid}\n").as_bytes());
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if let Some(mut input) = self.input.take() {
            let _ = input.write_all(b"done\n");
        }
        let _ = self.child.wait();
    }
}

/// With no allocation, for the `pre_exec` of [`Watch::adopt`].
fn pid_line(mark: u8, pid: libc::pid_t, line: &mut [u8; 12]) -> usize {
    let mut digits = [0u8; 10];
    let mut n = pid.unsigned_abs();
    let mut count = 0;
    loop {
        digits[count] = b'0' + (n % 10) as u8;
        count += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    line[0] = mark;
    for i in 0..count {
        line[1 + i] = digits[count - 1 - i];
    }
    line[1 + count] = b'\n';
    count + 2
}

fn watch_wait(watch: Option<&Watch>, child: Child, wait: impl FnOnce(Child) -> End) -> End {
    let pid = child.id();
    let end = wait(child);
    if let Some(watch) = watch {
        watch.left(pid);
    }
    end
}

pub fn seconds(start: Instant) -> u64 {
    start.elapsed().as_secs()
}

const FAILED: [&str; 3] = ["panicked at", "error[", "error: "];

/// The end of the output of nextest is only its summary, so the lines of the failures come first.
pub fn report(text: &str) -> String {
    let failed: Vec<&str> = text
        .lines()
        .filter(|l| {
            ryn_test_rules::log::nextest_failed(l).is_some() || FAILED.iter().any(|w| l.contains(w))
        })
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

pub fn report_of(path: &Path) -> String {
    report(&std::fs::read_to_string(path).unwrap_or_default())
}

#[cfg(test)]
#[path = "step_tests.rs"]
mod tests;
