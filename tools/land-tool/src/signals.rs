//! SIGINT, SIGTERM, and SIGHUP stop a landing in order: the running step ends, the turn
//! and the leases go back, and `main` stays as it was. `tools/repair detect` stops on them
//! in order too (`ryn_repair::detect`): this module is the one home of the signals of the
//! tools.

use std::sync::atomic::{AtomicBool, Ordering};

static SIGNALLED: AtomicBool = AtomicBool::new(false);

extern "C" fn note(_: libc::c_int) {
    // An atomic store is safe in a signal handler.
    SIGNALLED.store(true, Ordering::Relaxed);
}

/// Turns the three signals into the flag of `signalled`.
pub fn install() {
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: `note` only stores to an atomic, which is safe in a signal handler.
        unsafe {
            libc::signal(
                signal,
                note as extern "C" fn(libc::c_int) as libc::sighandler_t,
            );
        }
    }
}

/// True after one of the signals came.
pub fn signalled() -> bool {
    SIGNALLED.load(Ordering::Relaxed)
}
