//! The turn: one landing at a time, on every machine. The turn is the lease of the one slot
//! of the pool `readwyn-land` of `dc-lease`, whose state all the machines share.
//!
//! `ryn-land` starts `dc-lease run readwyn-land -- sh -c HOLD DC_LEASE REPO` in its own
//! process group, with a pipe as its standard input. The hold is a shell script, not the
//! binary of `ryn-land`: `tools/land` can delete an old binary while a landing waits in the
//! queue. The hold prints `turn` when the lease is its own, and waits for the end of its
//! input. The input ends when the landing ends, or
//! when its process dies, also by SIGKILL or Ctrl-C. Then the hold releases the lease, so
//! the next landing goes on at once. If the hold dies as well, the lease ends after the
//! idle time of the pool.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};

/// The pool of the turn.
pub const POOL: &str = "readwyn-land";

/// The line of the hold that says that the turn is its own.
const READY: &str = "ryn-land: turn";

/// The hold: says that the turn came, waits for the end of its input, and releases the
/// lease of the checkout `$1` with the program `$0`. If the landing is gone already, the
/// line goes nowhere (SIGPIPE is ignored), and the release still runs.
const HOLD: &str = "trap '' PIPE; echo 'ryn-land: turn' 2>/dev/null; cat >/dev/null; \
                    exec \"$0\" release readwyn-land --repo \"$1\" >/dev/null";

/// A turn that this process holds until it drops it.
pub enum Turn {
    /// The lock of a file, for the tests (`RYN_LAND_TURN_FILE`).
    File(File),
    /// The lease of `readwyn-land`, held by the hold process.
    Lease {
        child: Child,
        input: Option<ChildStdin>,
    },
}

impl Turn {
    /// Waits for the turn. `repo` is the checkout: the holder of the lease.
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
        // A Ctrl-C of the terminal reaches only the landing: the hold sees the end of its
        // input and releases the lease.
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let mut child = command.spawn().map_err(|e| {
            format!(
                "{program} did not start ({e}). tools/land takes its turn with the lease tool \
                 dc-lease (docs/process.md, \"Landing on main\")."
            )
        })?;
        let input = child.stdin.take();
        let mut lines = BufReader::new(child.stdout.take().ok_or("no output of dc-lease")?).lines();
        loop {
            match lines.next() {
                Some(Ok(line)) if line.trim() == READY => break,
                Some(Ok(line)) => println!("{line}"),
                _ => {
                    drop(input);
                    let status = child.wait().map_err(|e| e.to_string())?;
                    if crate::lease::closed_after(status.code(), &program, POOL) {
                        return Err(format!(
                            "{}: no landing now; do not retry (dc-lease status {POOL})",
                            crate::lease::owner_closed(POOL)
                        ));
                    }
                    return Err(format!(
                        "dc-lease run {POOL} ended before the turn came ({status})"
                    ));
                }
            }
        }
        Ok(Turn::Lease { child, input })
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        if let Turn::Lease { child, input } = self {
            // The end of the input ends the hold; it releases the lease.
            drop(input.take());
            let _ = child.wait();
        }
    }
}

fn file_turn(path: &Path) -> Result<Turn, String> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if file.try_lock().is_err() {
        println!("waiting for the turn ({})", path.display());
        file.lock()
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(Turn::File(file))
}
