//! The hold is a shell script, not the binary of `ryn-land`: `tools/land` can delete an old binary
//! while a landing waits in the queue.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use crate::signals;

pub const POOL: &str = "readwyn-land";

const RELEASE_LIMIT: Duration = Duration::from_secs(10);

const READY: &str = "ryn-land: turn";

/// If the landing is gone already, the line goes nowhere (SIGPIPE is ignored), and the release
/// still runs.
const HOLD: &str = "trap '' PIPE; echo 'ryn-land: turn' 2>/dev/null; cat >/dev/null; \
                    exec \"$0\" release readwyn-land --repo \"$1\" >/dev/null";

pub enum Turn {
    File(File),
    Lease {
        child: Child,
        input: Option<ChildStdin>,
    },
}

impl Turn {
    pub fn take(repo: &Path) -> Result<Turn, String> {
        if let Ok(path) = std::env::var(crate::TURN_FILE_VARIABLE) {
            return file_turn(Path::new(&path));
        }
        let program = crate::dc_lease_program();
        let repo_text = repo.to_string_lossy().into_owned();
        let mut command = Command::new(&program);
        command
            .args(["run", POOL, "--repo", &repo_text, "--"])
            .args(["sh", "-c", HOLD, &program, &repo_text])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        // A Ctrl-C of the terminal reaches only the landing: the hold sees the end of its input and
        // releases the lease.
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let mut child = command.spawn().map_err(|e| {
            format!(
                "{program} did not start ({e}). tools/land takes its turn with the lease tool \
                 dc-lease."
            )
        })?;
        let input = child.stdin.take();
        let output = BufReader::new(child.stdout.take().ok_or("no output of dc-lease")?);
        let (sender, lines) = channel();
        std::thread::spawn(move || {
            for line in output.lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        loop {
            if signals::signalled() {
                drop(input);
                crate::step::end_child(&mut child, true);
                release(&program, repo);
                return Err(signals::STOPPED.to_owned());
            }
            match lines.recv_timeout(signals::POLL) {
                Ok(line) if line.trim() == READY => break,
                Ok(line) => println!("{line}"),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    drop(input);
                    let status = child.wait().map_err(|e| e.to_string())?;
                    return Err(closed(status, &program).unwrap_or_else(|| {
                        format!("dc-lease run {POOL} ended before the turn came ({status})")
                    }));
                }
            }
        }
        Ok(Turn::Lease { child, input })
    }

    /// `dc-lease` ends its command if the owner closes the pool or frees the slot.
    pub fn held(&mut self) -> Result<(), String> {
        let Turn::Lease { child, .. } = self else {
            return Ok(());
        };
        match child.try_wait() {
            Ok(None) => Ok(()),
            Ok(Some(status)) => Err(closed(status, &crate::dc_lease_program())
                .unwrap_or_else(|| format!("the lease of the turn ended ({status}): no landing"))),
            Err(e) => Err(format!("the lease of the turn: {e}")),
        }
    }

    pub fn during<T>(&mut self, stop: &AtomicBool, work: impl FnOnce() -> T) -> Result<T, String> {
        let done = std::thread::scope(|scope| {
            let (working, end) = channel::<()>();
            let turn = &mut *self;
            scope.spawn(move || {
                while end.recv_timeout(signals::POLL) == Err(RecvTimeoutError::Timeout) {
                    if !turn.runs() {
                        stop.store(true, Ordering::Relaxed);
                        break;
                    }
                }
            });
            let done = work();
            drop(working);
            done
        });
        self.held().map(|()| done)
    }

    fn runs(&mut self) -> bool {
        match self {
            Turn::File(_) => true,
            Turn::Lease { child, .. } => matches!(child.try_wait(), Ok(None)),
        }
    }
}

fn closed(status: ExitStatus, program: &str) -> Option<String> {
    crate::lease::closed_after(status.code(), program, POOL).then(|| {
        format!(
            "{}: no landing now; do not retry (dc-lease status {POOL})",
            crate::lease::owner_closed(POOL)
        )
    })
}

impl Drop for Turn {
    fn drop(&mut self) {
        if let Turn::Lease { child, input } = self {
            drop(input.take());
            let _ = child.wait();
        }
    }
}

/// The turn can come just before the signal, and the ended hold then releases nothing.
fn release(program: &str, repo: &Path) {
    let mut command = Command::new(program);
    command.args(["release", POOL, "--repo"]).arg(repo);
    let _ = ryn_api::child::run(&mut command, None, RELEASE_LIMIT);
}

fn file_turn(path: &Path) -> Result<Turn, String> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    signals::lock(&file, path, "the turn")?;
    Ok(Turn::File(file))
}
