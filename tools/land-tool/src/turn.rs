//! The hold is a shell script, not the binary of `ryn-land`: `tools/land` can delete an old binary
//! while a landing waits in the queue.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};

pub const POOL: &str = "readwyn-land";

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
