//! The plist of the agent has no `StandardErrorPath`: launchd does not expand `~`, and the folder
//! of the app is in the container in the App Sandbox.
// Not UI text: the log is for developers.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const LIMIT: u64 = 1 << 20;

pub fn file(app_support: &Path) -> PathBuf {
    app_support.join("server.log")
}

pub fn open(path: &Path) -> io::Result<File> {
    if fs::metadata(path).is_ok_and(|meta| meta.len() > LIMIT) {
        let mut old = path.as_os_str().to_owned();
        old.push(".1");
        ryn_api::fs_retry::rename(path, Path::new(&old))?;
    }
    OpenOptions::new().create(true).append(true).open(path)
}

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
    #[cfg(windows)]
    {
        use std::os::windows::io::IntoRawHandle;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::Console::{STD_ERROR_HANDLE, SetStdHandle};
        // SAFETY: the handle is open, and `into_raw_handle` keeps it open for the life of the
        // process.
        let _ = unsafe { SetStdHandle(STD_ERROR_HANDLE, HANDLE(log.into_raw_handle())) };
    }
}

#[cfg(test)]
#[path = "server_log_tests.rs"]
mod tests;
