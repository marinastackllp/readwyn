//! The log of the errors of the background server: `server.log` in the app folder. The
//! background server has no terminal: its standard error goes to this file, so a failed
//! start and each error that it prints stay readable. The plist of the agent has no
//! `StandardErrorPath`: launchd does not expand `~`, and the folder of the app is in the
//! container in the App Sandbox.
// Not UI text: the log is for developers.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The largest log. A log over it moves to `server.log.1` at the next start, and the start
/// begins a new log: the folder keeps at most two logs.
pub const LIMIT: u64 = 1 << 20;

pub fn file(app_support: &Path) -> PathBuf {
    app_support.join("server.log")
}

/// Opens the log at `path` to append to it. A log over [`LIMIT`] moves to `<path>.1` first,
/// in place of an older one.
pub fn open(path: &Path) -> io::Result<File> {
    if fs::metadata(path).is_ok_and(|meta| meta.len() > LIMIT) {
        let mut old = path.as_os_str().to_owned();
        old.push(".1");
        fs::rename(path, PathBuf::from(old))?;
    }
    OpenOptions::new().create(true).append(true).open(path)
}

/// Sends the standard error of this process to the log of the app folder `app_support`,
/// after a line that tells the start, the time, and the build. If the log does not open,
/// the standard error stays as it is.
pub fn redirect_stderr(app_support: &Path) {
    let Ok(mut log) = open(&file(app_support)) else {
        return;
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let _ = writeln!(
        log,
        // Not UI text: a line of the log for developers.
        "readwyn --server: start at {now} (seconds since 1970), build {}",
        ryn_core::updates::build()
    );
    #[cfg(unix)]
    {
        use std::os::fd::AsRawFd;
        // SAFETY: both descriptors are open; dup2 replaces descriptor 2 with a copy of the
        // descriptor of the log, which stays open after `log` closes.
        unsafe {
            libc::dup2(log.as_raw_fd(), libc::STDERR_FILENO);
        }
    }
}

#[cfg(test)]
#[path = "server_log_tests.rs"]
mod tests;
