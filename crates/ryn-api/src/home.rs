//! The home folder of the user of this process from the system, not from a variable:
//! `ryn-platform` finds the real home folder in the App Sandbox with it.

#[cfg(unix)]
use std::ffi::OsString;

/// The home folder of the user of this process in the passwd database (`getpwuid_r` of
/// `geteuid`), or `None` if the lookup fails. A variable cannot move it.
#[cfg(unix)]
pub fn passwd_home() -> Option<OsString> {
    use std::os::unix::ffi::OsStrExt;
    let mut buffer = vec![0 as libc::c_char; 4096];
    loop {
        // SAFETY: an all-zero `passwd` is a valid value of the C struct.
        let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
        let mut found: *mut libc::passwd = std::ptr::null_mut();
        // SAFETY: each pointer names memory of this frame that lives for the call, and
        // `buffer.len()` is the size of `buffer`.
        let code = unsafe {
            libc::getpwuid_r(
                libc::geteuid(),
                &mut entry,
                buffer.as_mut_ptr(),
                buffer.len(),
                &mut found,
            )
        };
        if code == libc::ERANGE && buffer.len() < 1 << 20 {
            buffer.resize(buffer.len() * 2, 0);
            continue;
        }
        if code != 0 || found.is_null() || entry.pw_dir.is_null() {
            return None;
        }
        // SAFETY: `pw_dir` points to a C string in `buffer`, which is still alive.
        let dir = unsafe { std::ffi::CStr::from_ptr(entry.pw_dir) };
        return Some(std::ffi::OsStr::from_bytes(dir.to_bytes()).to_owned());
    }
}

#[cfg(all(test, unix))]
#[path = "home_tests.rs"]
mod tests;
