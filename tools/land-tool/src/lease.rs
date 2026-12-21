//! What the answers of the lease tool `dc-lease` mean for each tool of Readwyn. The guide of
//! `dc-lease` is outside this repository, and its section "Close a pool" gives these answers.
//! This module builds on each system: the drivers of the build server read it too.
//!
//! The owner closes a pool with `dc-lease close POOL --now REASON`, and opens it with
//! `dc-lease open POOL` (`docs/platforms/vm-linux.md`, "The build server: the connection and
//! the leases"). The closed state of the pool is the one mark: each claim of a closed pool,
//! each `dc-lease run`, and each waiter ends at once with [`CLOSED`]. Rule: a tool that gets
//! [`CLOSED`] makes no other claim of that pool and does not wait, and says
//! [`owner_closed`] for each part that did not run. A release after it is no claim: the
//! holder can still hold the lease of an earlier command.
//!
//! `dc-lease run` passes the exit status of its command through, so a command that ends
//! with 69 looks like a closed pool. Rule: a tool reads a 69 only through [`closed_after`],
//! which asks `dc-lease status POOL`: if the pool is open, the 69 is an ordinary failure of
//! the command.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The exit status of `dc-lease claim` and `dc-lease run` when the owner closed the pool
/// (`EX_UNAVAILABLE`). `dc-lease run` gives it also when a close with `--now` ended the
/// lease of its command.
pub const CLOSED: i32 = 69;

/// The exit status of `dc-lease claim --no-wait` when no slot is free.
pub const NO_FREE_SLOT: i32 = 75;

/// The pool of the macOS VM.
pub const MACOS_POOL: &str = "readwyn-macos";

/// The note of a check or a run that did not run because the owner closed the pool of the
/// macOS VM: the record of a landing says `macos not-checked 0 s (the owner closed the macOS
/// VM)`.
pub const OWNER_CLOSED: &str = "the owner closed the macOS VM";

/// The note of a part that did not run because the owner closed `pool`: [`OWNER_CLOSED`]
/// for the macOS VM.
pub fn owner_closed(pool: &str) -> String {
    if pool == MACOS_POOL {
        OWNER_CLOSED.to_owned()
    } else {
        format!("the owner closed the pool {pool}")
    }
}

/// The time limit of `dc-lease status`.
pub const STATUS_LIMIT: Duration = Duration::from_secs(30);

/// True if a command of `dc-lease` `program` for `pool` (or a wrapper that passes its status
/// through) ended with `code` because the owner closed `pool`: `code` is [`CLOSED`], and
/// [`status_line`] does not say that the pool is open. If the status call fails, the 69
/// stays a close: a tool that cannot ask makes no other claim.
pub fn closed_after(code: Option<i32>, program: &str, pool: &str) -> bool {
    code == Some(CLOSED) && !matches!(status_line(program, pool), Ok(None))
}

/// The line of the close of `pool` in the output of `program status POOL`
/// ([`closed_in_status`]): `Ok(None)` if the pool is open, and an error if the call fails,
/// ends with a status other than 0, or passes [`STATUS_LIMIT`].
pub fn status_line(program: &str, pool: &str) -> Result<Option<String>, String> {
    status(program, pool).map(|text| closed_in_status(&text))
}

/// The output of `program status POOL`: an error if the call fails, ends with a status
/// other than 0, or passes [`STATUS_LIMIT`].
pub fn status(program: &str, pool: &str) -> Result<String, String> {
    let what = format!("{program} status {pool}");
    let mut child = Command::new(program)
        .args(["status", pool])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("{what}: {e}"))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| format!("{what}: no output"))?;
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stdout.read_to_string(&mut text);
        text
    });
    let deadline = Instant::now() + STATUS_LIMIT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "{what}: no end within {} s",
                    STATUS_LIMIT.as_secs()
                ));
            }
            Err(e) => return Err(format!("{what}: {e}")),
        }
    };
    let text = reader.join().unwrap_or_default();
    if !status.success() {
        return Err(format!("{what}: {status}"));
    }
    Ok(text)
}

/// The line of the close in the output `status` of `dc-lease status POOL`, without its
/// indent (`closed since DATE UTC (N min) by USER@MACHINE: REASON`), or `None` if the pool
/// is open. The status of one pool has at most one such line.
pub fn closed_in_status(status: &str) -> Option<String> {
    status
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("closed since "))
        .map(str::to_owned)
}

/// The holder of a slot line of `dc-lease status` without its indent (`SLOT  HOLDER  held
/// N min, idle N s`), or `None` for a free slot (`SLOT  free`) and for each other line: the
/// one parse of a slot line of the tools.
pub fn slot_holder(line: &str) -> Option<&str> {
    let fields: Vec<&str> = line.split("  ").collect();
    match fields.as_slice() {
        [_, holder, held, ..] if held.starts_with("held ") => Some(holder),
        _ => None,
    }
}

/// The holders of the slots in the output `status` of `dc-lease status POOL`, without the
/// waiters ([`slot_holder`]).
pub fn slot_holders(status: &str) -> Vec<String> {
    status
        .lines()
        .filter(|l| l.starts_with("  "))
        .filter_map(|l| slot_holder(l.trim()))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
#[path = "lease_tests.rs"]
mod tests;
