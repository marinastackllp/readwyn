//! `dc-lease run` passes the exit status of its command through, so a command that ends with 69
//! looks like a closed pool: read a 69 only through [`closed_after`].
//! A tool that gets [`CLOSED`] makes no other claim of that pool and does not wait. A release is no
//! claim: the holder can still hold the lease of an earlier command.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const CLOSED: i32 = 69;

pub const NO_FREE_SLOT: i32 = 75;

pub const MACOS_POOL: &str = "readwyn-macos";

pub const OWNER_CLOSED: &str = "the owner closed the macOS VM";

pub fn owner_closed(pool: &str) -> String {
    if pool == MACOS_POOL {
        OWNER_CLOSED.to_owned()
    } else {
        format!("the owner closed the pool {pool}")
    }
}

pub const STATUS_LIMIT: Duration = Duration::from_secs(30);

/// If the status call fails, the 69 stays a close: a tool that cannot ask makes no other claim.
pub fn closed_after(code: Option<i32>, program: &str, pool: &str) -> bool {
    code == Some(CLOSED) && !matches!(status_line(program, pool), Ok(None))
}

pub fn status_line(program: &str, pool: &str) -> Result<Option<String>, String> {
    status(program, pool).map(|text| closed_in_status(&text))
}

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

pub fn closed_in_status(status: &str) -> Option<String> {
    status
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("closed since "))
        .map(str::to_owned)
}

pub fn slot_holder(line: &str) -> Option<&str> {
    let fields: Vec<&str> = line.split("  ").collect();
    match fields.as_slice() {
        [_, holder, held, ..] if held.starts_with("held ") => Some(holder),
        _ => None,
    }
}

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
