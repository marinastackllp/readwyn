use std::fs::{File, TryLockError};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const STOPPED: &str = "stopped by a signal";

pub const POLL: Duration = Duration::from_millis(100);

static SIGNALLED: AtomicBool = AtomicBool::new(false);

extern "C" fn note(_: libc::c_int) {
    SIGNALLED.store(true, Ordering::Relaxed);
}

const SIGNALS: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];

pub fn install() {
    for signal in SIGNALS {
        // SAFETY: `note` only stores to an atomic, which is safe in a signal handler.
        unsafe {
            libc::signal(
                signal,
                note as extern "C" fn(libc::c_int) as libc::sighandler_t,
            );
        }
    }
}

pub fn uninstall() {
    for signal in SIGNALS {
        // SAFETY: the default action has no handler.
        unsafe {
            libc::signal(signal, libc::SIG_DFL);
        }
    }
}

pub fn signalled() -> bool {
    SIGNALLED.load(Ordering::Relaxed)
}

/// A blocking `File::lock` starts again after a signal, so it would hold the process until the lock
/// is free.
pub fn lock(file: &File, path: &Path, what: &str) -> Result<(), String> {
    let mut told = false;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::Error(e)) => return Err(format!("{}: {e}", path.display())),
            Err(TryLockError::WouldBlock) => {}
        }
        if !told {
            println!("waiting for {what} ({})", path.display());
            told = true;
        }
        if signalled() {
            return Err(STOPPED.to_owned());
        }
        std::thread::sleep(POLL);
    }
}
