use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
use windows::core::w;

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

/// Windows gives the foreground only to the process that the user started.
pub fn allow_foreground() {
    // SAFETY: no preconditions.
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}
