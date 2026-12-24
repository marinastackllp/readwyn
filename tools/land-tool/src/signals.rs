use std::sync::atomic::{AtomicBool, Ordering};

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
