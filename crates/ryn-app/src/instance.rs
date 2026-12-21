//! One instance of the app on Windows. The named mutex `Local\com.readwyn.Readwyn` tells whether
//! the app runs in this session. A second start sends its files and links to the app that runs, and
//! ends.

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
use windows::core::w;

/// True if another instance of the app runs. The first instance holds the mutex until it
/// ends: the handle is never closed.
pub fn another_runs() -> bool {
    // SAFETY: the name is a static wide string; the handle stays open for the life of the
    // process, on purpose.
    match unsafe { CreateMutexW(None, false, w!("Local\\com.readwyn.Readwyn")) } {
        Ok(_) => {
            // SAFETY: no preconditions; it reads the error of the call above.
            let error = unsafe { GetLastError() };
            error == ERROR_ALREADY_EXISTS
        }
        Err(_) => false,
    }
}

/// Lets the app that runs bring its window to the front: Windows gives the foreground only
/// to the process that the user started.
pub fn allow_foreground() {
    // SAFETY: no preconditions.
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}
